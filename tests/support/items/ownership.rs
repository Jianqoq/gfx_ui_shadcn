use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        layout::StyleExt,
        prelude::*,
        testing::{semantic_snapshot, with_build_context},
    },
    item::*,
    theme::Theme,
};

#[test]
fn reconfiguring_the_item_keeps_authored_root_and_child_callbacks_and_motion() {
    use gfx_ui_shadcn::gfx_ui::{elements::Rect, motion::binding::property::Keyframe};
    use std::{cell::Cell, rc::Rc, time::Duration};

    fn track(ctx: &mut gfx_ui_shadcn::gfx_ui::build::BuildContext, owner: &impl Widget) {
        ctx.motion_manager
            .binding(owner.id(), Duration::from_secs(1))
            .property(
                [
                    Keyframe {
                        time: 0.0,
                        value: 0.0.into(),
                    },
                    Keyframe {
                        time: 1.0,
                        value: 1.0.into(),
                    },
                ],
                |_| {},
            )
            .build();
    }

    with_build_context(|ctx| {
        let mut item = Item::build(ctx).unwrap();
        let theme = Theme::default();
        item.root.on_hovered(ctx, |_| Ok(()));
        let root_scope = ctx.hovered_scope(item.id());
        track(ctx, item.root.as_ref());
        let child = Rc::new(Cell::new(None));
        let child_id = child.clone();
        item.root
            .handle()
            .push_with::<Rect, _>(move |child, ctx| {
                child.on_hovered(ctx, |_| Ok(()));
                track(ctx, child.as_ref());
                child_id.set(Some(child.id()));
                Ok(())
            })
            .unwrap();
        semantic_snapshot(item.as_mut(), ctx, (240., 92.)).unwrap();
        let child = child.get().unwrap();
        let child_scope = ctx.hovered_scope(child);
        let initial = ctx.motion_manager.get_component_animations(&child);
        assert_eq!(initial.len(), 1);
        assert!(root_scope.is_alive() && child_scope.is_alive());

        item.configure(ctx, &theme, ItemProps::default(), ItemEvents::default())
            .unwrap();
        let parent = ctx.motion_manager.get_component_animations(&item.id());
        assert_eq!(
            parent.len(),
            3,
            "two colors and the authored root animation"
        );
        for variant in [
            ItemVariant::Outline,
            ItemVariant::Muted,
            ItemVariant::Default,
        ] {
            item.configure(
                ctx,
                &theme,
                ItemProps {
                    variant,
                    ..Default::default()
                },
                ItemEvents::default(),
            )
            .unwrap();
            assert!(root_scope.is_alive() && child_scope.is_alive());
            assert_eq!(
                ctx.motion_manager.get_component_animations(&item.id()),
                parent
            );
            assert_eq!(ctx.motion_manager.get_component_animations(&child), initial);
        }
    });
}

#[test]
fn an_item_link_uses_live_content_for_its_name_and_respects_an_explicit_label() {
    use gfx_ui_shadcn::gfx_ui::{elements::Text, semantics::SemanticRole};
    use std::rc::Rc;

    with_build_context(|ctx| {
        let mut item = Item::build(ctx).unwrap();
        let theme = Theme::default();
        item.automation_id("item");
        item.root
            .handle()
            .push_with::<Text, _>(|text, _| {
                text.text("Release notes".to_owned());
                Ok(())
            })
            .unwrap();
        for name in [None, Some("Open release notes"), None] {
            item.configure(
                ctx,
                &theme,
                ItemProps {
                    render: ItemRender::Anchor {
                        href: Some("#notes"),
                    },
                    accessible_name: name,
                    ..Default::default()
                },
                ItemEvents {
                    on_navigate: Some(Rc::new(|_, _| Ok(()))),
                },
            )
            .unwrap();
            let snapshot = semantic_snapshot(item.as_mut(), ctx, (240., 90.)).unwrap();
            let link = snapshot.unique_node_by_automation_id("item").unwrap();
            assert_eq!(link.role, SemanticRole::Link);
            assert_eq!(link.name.as_deref(), name);
            assert_eq!(
                snapshot.nodes.iter().any(|node| {
                    node.parent == Some(link.id) && node.name.as_deref() == Some("Release notes")
                }),
                name.is_none(),
                "a default name must follow the authored text, while an explicit label wins",
            );
        }
        item.configure(ctx, &theme, ItemProps::default(), ItemEvents::default())
            .unwrap();
        let snapshot = semantic_snapshot(item.as_mut(), ctx, (240., 90.)).unwrap();
        let root = snapshot.unique_node_by_automation_id("item").unwrap();
        assert_eq!(root.role, SemanticRole::Generic);
        assert!(!root.focusable && !root.invokable);
        assert!(
            snapshot
                .nodes
                .iter()
                .all(|node| node.name.as_deref() != Some("Release notes"))
        );
    });
}

#[test]
fn rejected_item_configuration_keeps_committed_sources_and_rejects_retired_owners() {
    use gfx_ui_shadcn::gfx_ui::{
        elements::{DynChildren, Rect},
        var::StateCell,
    };
    use std::{cell::RefCell, rc::Rc};
    with_build_context(|ctx| {
        let item = Rc::new(RefCell::new(Item::build(ctx).unwrap()));
        let theme = Theme::default();
        let size = StateCell::new(ItemSize::Default);
        item.borrow_mut()
            .configure(
                ctx,
                &theme,
                ItemProps {
                    size_source: Some(&size),
                    ..Default::default()
                },
                ItemEvents::default(),
            )
            .unwrap();
        item.borrow_mut().automation_id("item").width(px(100.));
        with_build_context(|foreign| {
            assert!(
                item.borrow_mut()
                    .configure(foreign, &theme, ItemProps::default(), ItemEvents::default())
                    .is_err()
            );
        });
        assert!(
            item.borrow_mut()
                .configure(
                    ctx,
                    &theme,
                    ItemProps {
                        render: ItemRender::Anchor {
                            href: Some("#item")
                        },
                        ..Default::default()
                    },
                    ItemEvents::default()
                )
                .is_err()
        );
        let owner = item.clone();
        let palette = theme.clone();
        let mut candidate = DynChildren::build(ctx).unwrap();
        candidate
            .handle()
            .push_with::<Rect, _>(move |_, ctx| {
                owner.borrow_mut().configure(
                    ctx,
                    &palette,
                    ItemProps::default(),
                    ItemEvents::default(),
                )?;
                Ok(())
            })
            .unwrap();
        assert!(semantic_snapshot(candidate.as_mut(), ctx, (100., 100.)).is_err());
        size.set(ItemSize::Xs);
        let snapshot = semantic_snapshot(item.borrow_mut().as_mut(), ctx, (100., 100.)).unwrap();
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("item")
                .unwrap()
                .bounds
                .height,
            18.
        );
        let id = item.borrow().id();
        ctx.remove(id).unwrap();
        assert!(
            item.borrow_mut()
                .configure(ctx, &theme, ItemProps::default(), ItemEvents::default())
                .is_err()
        );
    });
}
