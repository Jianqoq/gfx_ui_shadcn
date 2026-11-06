//! Native ownership/layout regressions for the caller-composed parts.
use super::geometry::{BlockPadding, Layout, Row};
use super::*;
use gfx_ui::{
    build::Widget,
    elements::{Rect, Text},
    layout::StyleExt,
    prelude::*,
    semantics::SemanticRole,
    testing::{settled_semantic_snapshot, with_build_context},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[test]
fn unchanged_item_configuration_does_not_steal_a_duplicate_id_from_a_later_registration() {
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let provider =
            MessageScrollerProvider::new(ctx, owner.as_ref(), Options::default()).unwrap();
        let mut first = MessageScrollerItem::build(ctx).unwrap();
        let mut second = MessageScrollerItem::build(ctx).unwrap();
        let props = MessageScrollerItemProps {
            message_id: Some("same".into()),
            scroll_anchor: false,
        };
        first.apply(ctx, &provider, props.clone()).unwrap();
        second.apply(ctx, &provider, props.clone()).unwrap();
        first.apply(ctx, &provider, props).unwrap();
        let observed = Cell::new(None);
        provider
            .0
            .model
            .borrow_mut()
            .scroll_to_message("same", ScrollOptions::default(), |key| {
                observed.set(Some(*key));
                None
            })
            .unwrap();
        assert_eq!(observed.get(), Some(second.id()));
        ctx.remove(first.id()).unwrap();
        observed.set(None);
        provider
            .0
            .model
            .borrow_mut()
            .scroll_to_message("same", ScrollOptions::default(), |key| {
                observed.set(Some(*key));
                None
            })
            .unwrap();
        assert_eq!(
            observed.get(),
            Some(second.id()),
            "stale cleanup must retain the newer item"
        );
    });
}
#[test]
fn provider_publication_allows_a_subscriber_to_reconfigure_without_a_refcell_panic() {
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let provider =
            MessageScrollerProvider::new(ctx, owner.as_ref(), Options::default()).unwrap();
        let reentrant = provider.clone();
        let changes = Rc::new(Cell::new(0));
        let seen = changes.clone();
        let _watch = provider.0.edges.watch(move |_| {
            seen.set(seen.get() + 1);
            reentrant
                .configure(Options {
                    scroll_margin: 5.,
                    ..Default::default()
                })
                .unwrap();
        });
        provider
            .0
            .model
            .borrow_mut()
            .reconcile(
                Layout {
                    viewport_height: 100.,
                    scroll_height: 400.,
                    scroll_top: 0.,
                    padding: BlockPadding::default(),
                    spacer_mounted: true,
                    row_gap: 0.,
                    rows: vec![Row {
                        key: owner.id(),
                        message_id: Some("first".into()),
                        scroll_anchor: false,
                        top: 0.,
                        height: 400.,
                    }],
                },
                Change::Content,
                true,
                |_| None,
            )
            .unwrap();
        provider.publish();
        assert_eq!(changes.get(), 1);
        assert_eq!(provider.options().unwrap().scroll_margin, 5.);
    });
}
#[test]
fn generated_tail_stays_after_caller_rows_and_the_native_content_is_a_log() {
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let provider =
            MessageScrollerProvider::new(ctx, owner.as_ref(), Options::default()).unwrap();
        let mut content = MessageScrollerContent::build(ctx).unwrap();
        content.apply(ctx, &provider).unwrap();
        content
            .root
            .width(px(300.))
            .gap(px(8.))
            .pad_left(px(12.))
            .pad_right(px(12.))
            .pad_top(px(12.))
            .pad_bottom(px(12.));
        let ids = Rc::new(RefCell::new(Vec::new()));
        for id in ["first", "second"] {
            let source = provider.clone();
            let created = ids.clone();
            content
                .root
                .handle()
                .push_with::<MessageScrollerItem, _>(move |item, ctx| {
                    created.borrow_mut().push(item.id());
                    item.apply(
                        ctx,
                        &source,
                        MessageScrollerItemProps {
                            message_id: Some(id.into()),
                            scroll_anchor: id == "first",
                        },
                    )?;
                    item.root.height(px(64.));
                    item.root
                        .handle()
                        .push_with::<Text, _>(move |text, _| {
                            text.text(id.to_owned());
                            Ok(())
                        })
                        .map_err(|error| anyhow::anyhow!(error))?;
                    Ok(())
                })
                .unwrap();
        }
        content
            .spacer
            .display(gfx_ui::lib::taffy::Display::Flex)
            .height(px(100.))
            .margin_top(px(-8.));
        let snapshot = settled_semantic_snapshot(content.as_mut(), ctx, (300., 400.)).unwrap();
        assert!(
            snapshot
                .nodes
                .iter()
                .any(|node| node.role == SemanticRole::Log)
        );
        let first = ctx.tree.layout(ids.borrow()[0]).unwrap();
        let second = ctx.tree.layout(ids.borrow()[1]).unwrap();
        let spacer = ctx.tree.layout(content.spacer.id()).unwrap();
        assert_eq!(second.location.y - first.location.y, 72.);
        assert_eq!(spacer.location.y, second.location.y + second.size.height);
        assert_eq!(spacer.size.height, 100.);
    });
}
#[test]
fn provider_and_part_handles_reject_foreign_windows_and_actual_owner_retirement() {
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let provider =
            MessageScrollerProvider::new(ctx, owner.as_ref(), Options::default()).unwrap();
        let mut part = MessageScrollerItem::build(ctx).unwrap();
        part.apply(ctx, &provider, MessageScrollerItemProps::default())
            .unwrap();
        with_build_context(|foreign| {
            assert!(
                part.apply(foreign, &provider, MessageScrollerItemProps::default())
                    .is_err()
            );
        });
        let reading = provider.visibility().unwrap();
        ctx.remove(owner.id()).unwrap();
        assert!(provider.options().is_err());
        assert!(provider.scroll_to_end(Behavior::Instant).is_err());
        assert!(reading.snapshot().is_err());
        assert!(
            part.apply(ctx, &provider, MessageScrollerItemProps::default())
                .is_err()
        );
    });
}

#[test]
fn a_failed_dynamic_candidate_does_not_erase_an_already_committed_message_registration() {
    use gfx_ui::{elements::DynChildren, testing::semantic_snapshot};
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let provider =
            MessageScrollerProvider::new(ctx, owner.as_ref(), Options::default()).unwrap();
        let mut stable = MessageScrollerItem::build(ctx).unwrap();
        stable
            .apply(
                ctx,
                &provider,
                MessageScrollerItemProps {
                    message_id: Some("same".into()),
                    scroll_anchor: false,
                },
            )
            .unwrap();
        let source = provider.clone();
        let mut host = DynChildren::build(ctx).unwrap();
        host.handle()
            .push_with::<MessageScrollerItem, _>(move |item, ctx| {
                item.apply(
                    ctx,
                    &source,
                    MessageScrollerItemProps {
                        message_id: Some("same".into()),
                        scroll_anchor: false,
                    },
                )?;
                Err(anyhow::anyhow!("reject this candidate after configuring the item").into())
            })
            .unwrap();
        assert!(semantic_snapshot(host.as_mut(), ctx, (300., 200.)).is_err());
        let observed = Cell::new(None);
        provider
            .0
            .model
            .borrow_mut()
            .scroll_to_message("same", ScrollOptions::default(), |key| {
                observed.set(Some(*key));
                None
            })
            .unwrap();
        assert_eq!(observed.get(), Some(stable.id()));
    });
}

#[test]
fn a_failed_content_candidate_does_not_replace_the_committed_content_reference() {
    use gfx_ui::{elements::DynChildren, testing::semantic_snapshot};
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let provider =
            MessageScrollerProvider::new(ctx, owner.as_ref(), Options::default()).unwrap();
        let mut stable = MessageScrollerContent::build(ctx).unwrap();
        stable.apply(ctx, &provider).unwrap();
        let source = provider.clone();
        let mut host = DynChildren::build(ctx).unwrap();
        host.handle()
            .push_with::<MessageScrollerContent, _>(move |content, ctx| {
                content.apply(ctx, &source)?;
                Err(anyhow::anyhow!("reject candidate content").into())
            })
            .unwrap();
        assert!(semantic_snapshot(host.as_mut(), ctx, (300., 200.)).is_err());
        assert_eq!(provider.0.content.get(), Some(stable.id()));
        assert_eq!(provider.0.spacer.get(), Some(stable.spacer.id()));
    });
}

#[test]
fn adopted_dynamic_content_and_items_commit_their_refs_on_eligible_native_frames() {
    use gfx_ui::elements::DynChildren;
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let provider =
            MessageScrollerProvider::new(ctx, owner.as_ref(), Options::default()).unwrap();
        let content_id = Rc::new(Cell::new(None));
        let item_id = Rc::new(Cell::new(None));
        let observed_content = content_id.clone();
        let observed_item = item_id.clone();
        let source = provider.clone();
        let mut host = DynChildren::build(ctx).unwrap();
        host.handle()
            .push_with::<MessageScrollerContent, _>(move |content, ctx| {
                observed_content.set(Some(content.id()));
                content.apply(ctx, &source)?;
                let provider = source.clone();
                content
                    .root
                    .handle()
                    .push_with::<MessageScrollerItem, _>(move |item, ctx| {
                        observed_item.set(Some(item.id()));
                        item.apply(
                            ctx,
                            &provider,
                            MessageScrollerItemProps {
                                message_id: Some("mounted".into()),
                                scroll_anchor: true,
                            },
                        )?;
                        item.root.height(px(64.));
                        Ok(())
                    })
                    .map_err(|error| anyhow::anyhow!(error))?;
                Ok(())
            })
            .unwrap();
        settled_semantic_snapshot(host.as_mut(), ctx, (300., 200.)).unwrap();
        assert!(item_id.get().is_none());
        assert!(
            ctx.has_pending_widget_mutations(),
            "nested setup waits for the next eligible safe phase"
        );
        settled_semantic_snapshot(host.as_mut(), ctx, (300., 200.)).unwrap();
        assert!(!ctx.has_pending_widget_mutations());
        assert_eq!(provider.0.content.get(), content_id.get());
        assert!(content_id.get().is_some());
        let observed = Cell::new(None);
        provider
            .0
            .model
            .borrow_mut()
            .scroll_to_message("mounted", ScrollOptions::default(), |key| {
                observed.set(Some(*key));
                None
            })
            .unwrap();
        assert_eq!(observed.get(), item_id.get());
        assert!(item_id.get().is_some());
    });
}
#[test]
fn reapplying_or_unmounting_an_old_content_part_keeps_the_newer_content_reference() {
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let provider =
            MessageScrollerProvider::new(ctx, owner.as_ref(), Options::default()).unwrap();
        let mut old = MessageScrollerContent::build(ctx).unwrap();
        let mut current = MessageScrollerContent::build(ctx).unwrap();
        old.apply(ctx, &provider).unwrap();
        current.apply(ctx, &provider).unwrap();
        old.apply(ctx, &provider).unwrap();
        ctx.remove(old.id()).unwrap();
        assert_eq!(provider.0.content.get(), Some(current.id()));
        assert_eq!(provider.0.spacer.get(), Some(current.spacer.id()));
        ctx.remove(current.id()).unwrap();
        assert_eq!(provider.0.content.get(), None);
        assert_eq!(provider.0.spacer.get(), None);
    });
}
#[test]
fn a_nested_newer_publication_keeps_its_visibility_snapshot_and_last_unsubscribe_clears_it() {
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let other = Rect::build(ctx).unwrap();
        let provider =
            MessageScrollerProvider::new(ctx, owner.as_ref(), Options::default()).unwrap();
        let visibility = provider.visibility().unwrap();
        let source = provider.clone();
        let _watch = provider.0.edges.watch(move |_| {
            source
                .configure(Options {
                    scroll_margin: 40.,
                    ..Default::default()
                })
                .unwrap();
        });
        provider
            .0
            .model
            .borrow_mut()
            .reconcile(
                Layout {
                    viewport_height: 100.,
                    scroll_height: 180.,
                    scroll_top: 0.,
                    padding: BlockPadding::default(),
                    spacer_mounted: true,
                    row_gap: 0.,
                    rows: vec![
                        Row {
                            key: owner.id(),
                            message_id: Some("a".into()),
                            scroll_anchor: true,
                            top: 0.,
                            height: 70.,
                        },
                        Row {
                            key: other.id(),
                            message_id: Some("b".into()),
                            scroll_anchor: true,
                            top: 80.,
                            height: 100.,
                        },
                    ],
                },
                Change::Content,
                true,
                |_| None,
            )
            .unwrap();
        provider.publish();
        assert_eq!(
            visibility.snapshot().unwrap(),
            geometry::Visibility {
                current_anchor_id: Some("b".into()),
                visible_message_ids: vec!["b".into()]
            }
        );
        drop(visibility);
        assert_eq!(provider.0.visibility_readers.get(), 0);
        assert_eq!(
            *provider.0.visibility.get().borrow(),
            geometry::Visibility::default()
        );
    });
}

#[test]
fn a_later_failed_content_batch_keeps_an_earlier_adopted_content_reference() {
    use gfx_ui::{elements::DynChildren, testing::semantic_snapshot};
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let provider =
            MessageScrollerProvider::new(ctx, owner.as_ref(), Options::default()).unwrap();
        let mut old = MessageScrollerContent::build(ctx).unwrap();
        old.apply(ctx, &provider).unwrap();
        let created = Rc::new(Cell::new(None));
        let capture = created.clone();
        let source = provider.clone();
        let mut host = DynChildren::build(ctx).unwrap();
        host.handle()
            .push_with::<MessageScrollerContent, _>(move |content, ctx| {
                capture.set(Some(content.id()));
                content.apply(ctx, &source)?;
                Ok(())
            })
            .unwrap();
        let source = provider.clone();
        host.handle()
            .push_with::<MessageScrollerContent, _>(move |content, ctx| {
                content.apply(ctx, &source)?;
                Err(anyhow::anyhow!("reject only this later batch").into())
            })
            .unwrap();
        assert!(semantic_snapshot(host.as_mut(), ctx, (300., 200.)).is_err());
        assert!(
            ctx.tree.has_node(created.get().unwrap()),
            "earlier separate batch was adopted"
        );
        settled_semantic_snapshot(host.as_mut(), ctx, (300., 200.)).unwrap();
        assert_eq!(provider.0.content.get(), created.get());
    });
}

#[test]
fn root_pending_attribute_tracks_the_same_initial_scroll_state_as_the_viewport() {
    with_build_context(|ctx| {
        let mut root = MessageScroller::build(ctx).unwrap();
        let provider =
            MessageScrollerProvider::new(ctx, root.as_ref(), Options::default()).unwrap();
        root.apply(ctx, &provider).unwrap();
        let reading =
            crate::data::Reading::new(ctx, Rc::downgrade(&root.get_base().get_redraw_signal()));
        assert!(reading.matches(ctx, root.id(), "pending-scroll", ""));
        provider
            .0
            .model
            .borrow_mut()
            .reconcile(
                Layout {
                    viewport_height: 100.,
                    scroll_height: 100.,
                    scroll_top: 0.,
                    padding: BlockPadding::default(),
                    spacer_mounted: true,
                    row_gap: 0.,
                    rows: vec![],
                },
                Change::Content,
                true,
                |_| None,
            )
            .unwrap();
        provider.publish();
        assert!(reading.matches(ctx, root.id(), "pending-scroll", ""));
        provider.publish_viewport(None);
        assert!(!reading.matches(ctx, root.id(), "pending-scroll", ""));
    });
}
