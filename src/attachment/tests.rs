use super::*;
use crate::{
    data::{Attributes, Reading},
    theme::{FONT_INTER, Theme},
};
use gfx_ui::{
    build::Widget,
    elements::{Rect, Text},
    layout::StyleExt,
    macros::component,
    prelude::*,
    testing::{settled_semantic_snapshot, with_build_context},
    var::State,
};
#[component(hierarchy:root {attachment {media content {title {name} description {details}} actions {action} trigger}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    attachment: Attachment,
    #[child]
    media: AttachmentMedia,
    #[child]
    content: AttachmentContent,
    #[child]
    title: AttachmentTitle,
    #[child]
    name: Text,
    #[child]
    description: AttachmentDescription,
    #[child]
    details: Text,
    #[child]
    actions: AttachmentActions,
    #[child]
    action: AttachmentAction,
    #[child]
    trigger: AttachmentTrigger,
}
const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor"><path d="M12 3v18M3 12h18"/></svg>"#;
fn setup(s: &mut Scene, c: &mut BuildContext, p: AttachmentProps<'_>) {
    c.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
    let theme = Theme::default();
    s.root
        .width(px(400.))
        .height(px(350.))
        .align_items(align_start());
    theme.provide_text_style(c, s.root.id()).unwrap();
    s.attachment.configure(c, &theme, p).unwrap();
    s.media
        .configure(
            c,
            &theme,
            AttachmentMediaProps {
                icon: Some(ICON),
                ..Default::default()
            },
        )
        .unwrap();
    s.content.configure(c, &theme).unwrap();
    s.title.configure(c, &theme).unwrap();
    s.description.configure(c, &theme).unwrap();
    s.actions.configure(c, &theme).unwrap();
    s.name.text("Report.pdf".to_owned());
    s.details.text("2.4 MB".to_owned());
    s.action
        .configure(
            c,
            &theme,
            AttachmentActionProps {
                label: "Remove",
                ..Default::default()
            },
            crate::button::ButtonEvents::default(),
        )
        .unwrap();
    s.trigger
        .configure(
            c,
            AttachmentTriggerProps {
                accessible_name: "Open report",
                ..Default::default()
            },
            crate::button::ButtonEvents::default(),
        )
        .unwrap();
}
#[test]
fn changing_size_orientation_and_state_keeps_native_part_identity_and_metadata() {
    with_build_context(|c| {
        let mut s = Scene::build(c).unwrap();
        let size = StateCell::new(AttachmentSize::Default);
        let orientation = StateCell::new(AttachmentOrientation::Horizontal);
        let state = StateCell::new(AttachmentState::Done);
        setup(
            &mut s,
            c,
            AttachmentProps {
                size_source: Some(&size),
                orientation_source: Some(&orientation),
                state_source: Some(&state),
                ..Default::default()
            },
        );
        let ids = (s.attachment.id(), s.media.id(), s.title.id());
        let r = Reading::new(
            c,
            std::rc::Rc::downgrade(&s.root.get_base().get_redraw_signal()),
        );
        for (z, o, st, w) in [
            (
                AttachmentSize::Default,
                AttachmentOrientation::Horizontal,
                AttachmentState::Done,
                40.,
            ),
            (
                AttachmentSize::Xs,
                AttachmentOrientation::Horizontal,
                AttachmentState::Error,
                28.,
            ),
            (
                AttachmentSize::Sm,
                AttachmentOrientation::Vertical,
                AttachmentState::Processing,
                0.,
            ),
            (
                AttachmentSize::Xs,
                AttachmentOrientation::Vertical,
                AttachmentState::Done,
                28.,
            ),
        ] {
            size.set(z);
            orientation.set(o);
            state.set(st);
            let snapshot = settled_semantic_snapshot(s.as_mut(), c, (400., 350.)).unwrap();
            assert_eq!(ids, (s.attachment.id(), s.media.id(), s.title.id()));
            assert!(r.matches(c, s.attachment.id(), "state", st.as_str()));
            if w > 0. {
                assert_eq!(s.media.get_base().get_size().0, w);
            } else {
                assert_eq!(s.attachment.get_base().get_size().0, 120.);
            }
            if z == AttachmentSize::Xs {
                // Source's extra-small SVG rule wins over the vertical 24px group rule.
                assert_eq!(s.media.glyph.get_base().get_size(), (14., 14.));
            }
            let trigger = snapshot
                .nodes
                .iter()
                .find(|n| n.name.as_deref() == Some("Open report"))
                .unwrap();
            assert!(trigger.focusable && trigger.invokable);
            assert!(
                snapshot
                    .nodes
                    .iter()
                    .any(|n| n.name.as_deref() == Some("Remove"))
            );
        }
    });
}
#[test]
fn author_data_overrides_change_named_group_rules_without_replacing_the_root_recipe() {
    with_build_context(|c| {
        let mut s = Scene::build(c).unwrap();
        setup(&mut s, c, AttachmentProps::default());
        let attrs = State::new(
            Attributes::default()
                .with("size", "xs")
                .with("state", "error"),
        );
        let alias = data::Provider::new(c, s.attachment.as_ref()).unwrap();
        alias.bind(c, &attrs).unwrap();
        settled_semantic_snapshot(s.as_mut(), c, (400., 350.)).unwrap();
        assert_eq!(s.media.get_base().get_size().0, 28.);
        let f = s.media.part.as_ref().unwrap().facts().get_val();
        assert!(f.xs && f.error);
        assert!(
            s.attachment
                .part
                .as_ref()
                .unwrap()
                .facts()
                .get_val()
                .content
        );
        attrs.set(Attributes::default());
        settled_semantic_snapshot(s.as_mut(), c, (400., 350.)).unwrap();
        assert_eq!(s.media.get_base().get_size().0, 40.);
    });
}
#[test]
fn root_reconfiguration_retires_old_size_sources_without_remounting_media() {
    with_build_context(|c| {
        let mut s = Scene::build(c).unwrap();
        let old = StateCell::new(AttachmentSize::Xs);
        setup(
            &mut s,
            c,
            AttachmentProps {
                size_source: Some(&old),
                ..Default::default()
            },
        );
        s.attachment
            .configure(c, &Theme::default(), AttachmentProps::default())
            .unwrap();
        old.set(AttachmentSize::Sm);
        settled_semantic_snapshot(s.as_mut(), c, (400., 350.)).unwrap();
        assert_eq!(s.media.get_base().get_size().0, 40.);
        assert!(s.media.part.as_ref().unwrap().facts().get_val().opaque);
    });
}

#[test]
fn a_higher_actions_layer_receives_hits_without_changing_static_part_order() {
    use gfx_ui::hit_test::result::BoxHitTestResult;
    with_build_context(|c| {
        let mut s = Scene::build(c).unwrap();
        setup(&mut s, c, AttachmentProps::default());
        settled_semantic_snapshot(s.as_mut(), c, (400., 350.)).unwrap();
        let order: Vec<_> = c
            .tree
            .node(s.attachment.id())
            .unwrap()
            .child_ids()
            .collect();
        let b = s.action.get_base().world_bounds();
        let mut hit = BoxHitTestResult::default();
        assert!(
            s.hit_test(
                &mut hit,
                ((b.x0 + b.x1) as f32 / 2., (b.y0 + b.y1) as f32 / 2.),
                None
            )
            .unwrap()
        );
        assert!(hit.entries().iter().any(|e| e.target == s.action.id()));
        assert!(
            !hit.entries().iter().any(|e| e.target == s.trigger.id()),
            "transparent open button must stay below actions"
        );
        assert_eq!(
            order,
            c.tree
                .node(s.attachment.id())
                .unwrap()
                .child_ids()
                .collect::<Vec<_>>()
        );
    });
}
#[component(hierarchy:root {group})]
struct GroupScene {
    #[child]
    root: crate::layout_direction::LayoutDirectionProvider<Rect>,
    #[child]
    group: AttachmentGroup,
}
#[test]
fn group_snaps_to_retained_attachments_across_layout_changes() {
    use gfx_ui::lib::taffy::Dimension;

    with_build_context(|c| {
        let mut s = GroupScene::build(c).unwrap();
        s.root
            .width(px(540.))
            .height(px(160.))
            .align_items(align_start());
        s.group.configure(c).unwrap();
        s.group.width(px(220.));
        let first_width = StateCell::new(Dimension::length(200.));
        for i in 0..3 {
            let first_width = first_width.clone();
            s.group
                .inner
                .content
                .handle()
                .push_with::<Attachment, _>(move |a, c| {
                    a.configure(c, &Theme::default(), AttachmentProps::default())?;
                    if i == 0 {
                        a.width(&first_width);
                    } else {
                        a.width(px(200.));
                    }
                    a.height(px(40.));
                    Ok(())
                })
                .unwrap();
        }
        crate::test_frames::idle(s.as_mut(), c, (540., 160.)).unwrap();
        assert_eq!(s.group.max_scroll_offset(), 404.);
        let ids = c.tree.children(s.group.inner.content.id()).unwrap();
        for (requested, expected) in [
            (34., 0.),
            (105., 208.),
            (150., 208.),
            (300., 208.),
            (309., 404.),
        ] {
            s.group.scroll_to(requested).unwrap();
            assert_eq!(s.group.scroll_offset(), expected);
        }
        s.group.scroll_to(150.).unwrap();
        first_width.set(Dimension::length(170.));
        crate::test_frames::idle(s.as_mut(), c, (540., 160.)).unwrap();
        assert_eq!(s.group.scroll_offset(), 178.);

        s.group.width(px(490.));
        crate::test_frames::idle(s.as_mut(), c, (540., 160.)).unwrap();
        assert_eq!(s.group.scroll_offset(), 104.);
        s.group.width(px(220.));
        crate::test_frames::idle(s.as_mut(), c, (540., 160.)).unwrap();
        assert_eq!(s.group.scroll_offset(), 178.);
        assert_eq!(c.tree.children(s.group.inner.content.id()).unwrap(), ids);
        assert!(s.group.scroll_to(f32::NAN).is_err());
        assert!(s.group.scroll_to(f32::INFINITY).is_err());
        assert_eq!(s.group.scroll_offset(), 178.);
        s.group.scroll_to(f32::MAX).unwrap();
        assert_eq!(s.group.scroll_offset(), 374.);
        s.group.scroll_to(-1.).unwrap();
        assert_eq!(s.group.scroll_offset(), 0.);
    });
}

#[test]
fn group_snaps_to_effective_visible_slots_and_allows_panning_an_oversized_item() {
    use crate::data::DataAttributes;
    use gfx_ui::lib::taffy::Display;

    with_build_context(|c| {
        let mut s = GroupScene::build(c).unwrap();
        s.root
            .width(px(400.))
            .height(px(160.))
            .align_items(align_start());
        s.group.configure(c).unwrap();
        s.group.width(px(220.));
        let first_slot = State::new(Attributes::default().with("slot", "other"));
        for (index, width) in [70., 200., 200., 360., 150.].into_iter().enumerate() {
            let first_slot = first_slot.clone();
            s.group
                .inner
                .content
                .handle()
                .push_with::<DataAttributes<Rect>, _>(move |item, c| {
                    item.configure(
                        c,
                        &if index == 0 {
                            first_slot
                        } else {
                            State::new(Attributes::default().with("slot", "attachment"))
                        },
                    )?;
                    item.root.width(px(width)).height(px(40.)).flex_shrink(0.);
                    if index == 2 {
                        item.root.display(Display::None);
                    }
                    Ok(())
                })
                .unwrap();
        }
        crate::test_frames::idle(s.as_mut(), c, (400., 160.)).unwrap();
        for (requested, expected) in [
            (0., 78.),
            (150., 78.),
            (275., 290.),
            (377., 377.),
            (462., 438.),
            (999., 596.),
        ] {
            s.group.scroll_to(requested).unwrap();
            assert_eq!(s.group.scroll_offset(), expected, "requested {requested}");
        }
        s.group.scroll_to(0.).unwrap();
        first_slot.set(Attributes::default().with("slot", "attachment"));
        crate::test_frames::idle(s.as_mut(), c, (400., 160.)).unwrap();
        assert_eq!(
            s.group.scroll_offset(),
            78.,
            "preserve the retained snap area"
        );
        s.group.scroll_to(0.).unwrap();
        assert_eq!(s.group.scroll_offset(), 0.);
    });
}
#[test]
fn group_uses_the_inline_start_in_rtl_layout() {
    use crate::layout_direction::LayoutDirection;

    with_build_context(|c| {
        let mut s = GroupScene::build(c).unwrap();
        let direction = StateCell::new(LayoutDirection::Rtl);
        s.root.configure(c, &direction).unwrap();
        s.root
            .width(px(400.))
            .height(px(160.))
            .align_items(align_start());
        s.group.configure(c).unwrap();
        s.group.width(px(220.));
        for _ in 0..3 {
            s.group
                .inner
                .content
                .handle()
                .push_with::<Attachment, _>(|a, c| {
                    a.configure(c, &Theme::default(), AttachmentProps::default())?;
                    a.width(px(200.)).height(px(40.));
                    Ok(())
                })
                .unwrap();
        }
        crate::test_frames::idle(s.as_mut(), c, (400., 160.)).unwrap();
        assert_eq!(s.group.max_scroll_offset(), 404.);
        let ids = c.tree.children(s.group.inner.content.id()).unwrap();
        assert_eq!(c.tree.layout(ids[1]).unwrap().location.x, -192.);
        s.group.scroll_to(150.).unwrap();
        assert_eq!(s.group.scroll_offset(), 208.);
        direction.set(LayoutDirection::Ltr);
        crate::test_frames::idle(s.as_mut(), c, (400., 160.)).unwrap();
        assert_eq!(c.tree.layout(ids[1]).unwrap().location.x, 212.);
        assert_eq!(s.group.scroll_offset(), 208.);
    });
}
#[test]
fn trigger_reconfiguration_retires_old_disabled_inputs_and_keeps_native_activation() {
    with_build_context(|c| {
        let mut s = Scene::build(c).unwrap();
        setup(&mut s, c, AttachmentProps::default());
        let old = StateCell::new(false);
        s.trigger
            .configure(
                c,
                AttachmentTriggerProps {
                    accessible_name: "Open report",
                    disabled: Some(&old),
                },
                crate::button::ButtonEvents::default(),
            )
            .unwrap();
        old.set(true);
        assert!(!s.trigger.get_base().is_enabled());
        s.trigger
            .configure(
                c,
                AttachmentTriggerProps {
                    accessible_name: "Open report",
                    ..Default::default()
                },
                crate::button::ButtonEvents::default(),
            )
            .unwrap();
        old.set(false);
        old.set(true);
        let snap = settled_semantic_snapshot(s.as_mut(), c, (400., 350.)).unwrap();
        assert!(s.trigger.get_base().is_enabled());
        assert!(
            snap.nodes
                .iter()
                .find(|n| n.name.as_deref() == Some("Open report"))
                .unwrap()
                .invokable
        );
    });
}

#[test]
fn idle_outline_tracks_live_state_without_changing_layout_or_part_identity() {
    use gfx_ui::props::BorderStyle;
    with_build_context(|c| {
        let mut s = Scene::build(c).unwrap();
        let state = StateCell::new(AttachmentState::Done);
        setup(
            &mut s,
            c,
            AttachmentProps {
                state_source: Some(&state),
                ..Default::default()
            },
        );
        let before = settled_semantic_snapshot(s.as_mut(), c, (400., 350.)).unwrap();
        let ids = (
            s.attachment.id(),
            s.media.id(),
            s.trigger.id(),
            s.action.id(),
        );
        for value in [
            AttachmentState::Idle,
            AttachmentState::Uploading,
            AttachmentState::Processing,
            AttachmentState::Error,
            AttachmentState::Done,
            AttachmentState::Idle,
        ] {
            state.set(value);
            let after = settled_semantic_snapshot(s.as_mut(), c, (400., 350.)).unwrap();
            assert_eq!(
                s.attachment.root.surface_mut().get_border_style(),
                if value == AttachmentState::Idle {
                    BorderStyle::Dashed
                } else {
                    BorderStyle::Solid
                }
            );
            assert_eq!(before.nodes, after.nodes);
            assert_eq!(
                ids,
                (
                    s.attachment.id(),
                    s.media.id(),
                    s.trigger.id(),
                    s.action.id()
                )
            );
        }
    });
}
#[test]
fn idle_data_override_and_rebinding_do_not_leave_a_stale_dashed_outline() {
    use gfx_ui::props::BorderStyle;
    with_build_context(|c| {
        let mut s = Scene::build(c).unwrap();
        let old = StateCell::new(AttachmentState::Idle);
        setup(
            &mut s,
            c,
            AttachmentProps {
                state_source: Some(&old),
                ..Default::default()
            },
        );
        let attrs = State::new(Attributes::default().with("state", "done"));
        let alias = data::Provider::new(c, s.attachment.as_ref()).unwrap();
        alias.bind(c, &attrs).unwrap();
        settled_semantic_snapshot(s.as_mut(), c, (400., 350.)).unwrap();
        assert_eq!(
            s.attachment.root.surface_mut().get_border_style(),
            BorderStyle::Solid
        );
        attrs.set(Attributes::default().with("state", "idle"));
        settled_semantic_snapshot(s.as_mut(), c, (400., 350.)).unwrap();
        assert_eq!(
            s.attachment.root.surface_mut().get_border_style(),
            BorderStyle::Dashed
        );
        attrs.set(Attributes::default());
        s.attachment
            .configure(c, &Theme::default(), AttachmentProps::default())
            .unwrap();
        old.set(AttachmentState::Done);
        old.set(AttachmentState::Idle);
        settled_semantic_snapshot(s.as_mut(), c, (400., 350.)).unwrap();
        assert_eq!(
            s.attachment.root.surface_mut().get_border_style(),
            BorderStyle::Solid
        );
    });
}

#[test]
fn title_shimmer_runs_one_timeline_only_for_active_attachments_and_motion() {
    use gfx_ui::motion::{MotionPolicy, binding::BindingState};

    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let state = StateCell::new(AttachmentState::Done);
        setup(
            &mut scene,
            ctx,
            AttachmentProps {
                state_source: Some(&state),
                ..Default::default()
            },
        );
        let theme = Theme::default();
        scene.title.configure(ctx, &theme).unwrap();
        let identity = (scene.title.id(), scene.name.id());
        let mut animation = None;
        for (status, motion, expected) in [
            (AttachmentState::Done, true, BindingState::Pending),
            (AttachmentState::Uploading, true, BindingState::Running),
            (AttachmentState::Processing, true, BindingState::Running),
            (AttachmentState::Processing, false, BindingState::Pending),
            (AttachmentState::Uploading, false, BindingState::Pending),
            (AttachmentState::Uploading, true, BindingState::Running),
            (AttachmentState::Error, true, BindingState::Pending),
            (AttachmentState::Idle, true, BindingState::Pending),
            (AttachmentState::Processing, true, BindingState::Running),
            (AttachmentState::Done, true, BindingState::Pending),
        ] {
            theme.motion.set(if motion {
                MotionPolicy::Animated(std::time::Duration::from_millis(150))
            } else {
                MotionPolicy::Instant
            });
            state.set(status);
            settled_semantic_snapshot(scene.as_mut(), ctx, (400., 350.)).unwrap();
            ctx.motion_manager.update_animations().unwrap();
            let cycles = ctx
                .motion_manager
                .get_component_animations(&scene.title.id());
            assert_eq!(cycles.len(), 1);
            let id = cycles[0];
            assert_eq!(*animation.get_or_insert(id), id);
            assert_eq!(
                ctx.motion_manager.get(id).unwrap().state(),
                expected,
                "{status:?} {motion}"
            );
            assert_eq!(identity, (scene.title.id(), scene.name.id()));
        }
    });
}

mod media_spinner;
mod media_svg;

#[test]
fn group_projects_flex_none_on_live_direct_slots_and_restores_the_authored_values() {
    use crate::data::DataAttributes;
    use gfx_ui::{elements::DynChildren, lib::taffy::Dimension};
    with_build_context(|c| {
        let mut s = GroupScene::build(c).unwrap();
        s.root
            .width(px(340.))
            .height(px(160.))
            .align_items(align_start());
        s.group.configure(c).unwrap();
        s.group.width(px(150.));
        let slot = || Attributes::default().with("slot", "attachment");
        let first_slot = State::new(slot());
        let grow = StateCell::new(3.);
        let basis = StateCell::new(Dimension::length(37.));
        let host = s.group.inner.content.handle();
        let (effective_slot, authored_grow, authored_basis) =
            (first_slot.clone(), grow.clone(), basis.clone());
        host.push_with::<DataAttributes<Rect>, _>(move |item, c| {
            item.configure(c, &effective_slot)?;
            item.root
                .width(px(96.))
                .height(px(40.))
                .flex_grow(&authored_grow)
                .flex_shrink(2.)
                .flex_basis(&authored_basis);
            Ok(())
        })
        .unwrap();
        host.push_with::<DataAttributes<DynChildren>, _>(move |wrapper, c| {
            wrapper.configure(c, &State::new(Attributes::default()))?;
            wrapper
                .root
                .width(px(20.))
                .height(px(40.))
                .flex_grow(1.)
                .flex_shrink(1.)
                .flex_basis(px(37.))
                .min_width(px(0.));
            wrapper
                .root
                .handle()
                .push_with::<DataAttributes<Rect>, _>(move |nested, c| {
                    nested.configure(c, &State::new(slot()))?;
                    nested
                        .root
                        .width(px(40.))
                        .height(px(10.))
                        .flex_grow(3.)
                        .flex_shrink(2.)
                        .flex_basis(px(37.));
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
            Ok(())
        })
        .unwrap();
        host.push_with::<DataAttributes<Rect>, _>(move |item, c| {
            item.configure(c, &State::new(slot()))?;
            item.root.width(px(56.)).height(px(40.));
            Ok(())
        })
        .unwrap();

        crate::test_frames::idle(s.as_mut(), c, (340., 160.)).unwrap();
        let ids = c.tree.children(s.group.inner.content.id()).unwrap();
        let nested = c.tree.children(ids[1]).unwrap()[0];
        let style = |tree: &gfx_ui::layout::LayoutTree, id| {
            let flex = tree.node(id).unwrap().style();
            (flex.flex_grow, flex.flex_shrink, flex.flex_basis)
        };
        assert_eq!(style(c.tree, ids[0]), (0., 0., Dimension::auto()));
        assert_eq!(style(c.tree, ids[1]), (1., 1., Dimension::length(37.)));
        assert_eq!(style(c.tree, nested), (3., 2., Dimension::length(37.)));
        assert_eq!(c.tree.layout(ids[0]).unwrap().size.width, 96.);
        assert_eq!(c.tree.layout(ids[2]).unwrap().size.width, 56.);

        grow.set(2.);
        basis.set(Dimension::length(54.));
        crate::test_frames::idle(s.as_mut(), c, (340., 160.)).unwrap();
        assert_eq!(style(c.tree, ids[0]), (0., 0., Dimension::auto()));
        first_slot.set(Attributes::default());
        crate::test_frames::idle(s.as_mut(), c, (340., 160.)).unwrap();
        assert_eq!(style(c.tree, ids[0]), (2., 2., Dimension::length(54.)));
        assert!(c.tree.layout(ids[0]).unwrap().size.width < 96.);
        first_slot.set(slot());
        crate::test_frames::idle(s.as_mut(), c, (340., 160.)).unwrap();
        assert_eq!(style(c.tree, ids[0]), (0., 0., Dimension::auto()));
        assert_eq!(c.tree.layout(ids[0]).unwrap().size.width, 96.);
        assert_eq!(c.tree.children(s.group.inner.content.id()).unwrap(), ids);
    });
}

#[test]
fn attachment_title_and_description_recompute_unitless_lines_for_authored_font_sizes() {
    with_build_context(|c| {
        let mut s = Scene::build(c).unwrap();
        let size = StateCell::new(AttachmentSize::Default);
        setup(
            &mut s,
            c,
            AttachmentProps {
                size_source: Some(&size),
                ..Default::default()
            },
        );
        let ids = (s.name.id(), s.details.id());
        let read = |text: &Text| {
            text.with_prepared_layout(|layout| layout.runs().next().unwrap().line_height)
                .unwrap()
        };
        crate::test_frames::idle(s.as_mut(), c, (400., 350.)).unwrap();
        assert_eq!([read(&s.name), read(&s.details)], [17.5, 16.]);

        let font = StateCell::new(20.);
        let hint_font = StateCell::new(15.);
        s.name.font_size(&font);
        s.details.font_size(&hint_font);
        for (style, title_font, description_font) in [
            (AttachmentSize::Default, 20., 15.),
            (AttachmentSize::Sm, 24., 21.),
            (AttachmentSize::Xs, 16., 18.),
        ] {
            size.set(style);
            font.set(title_font);
            hint_font.set(description_font);
            crate::test_frames::idle(s.as_mut(), c, (400., 350.)).unwrap();
            assert!(
                (read(&s.name) - title_font * 1.25).abs() < 0.0001,
                "title line height should follow the authored font on {style:?}"
            );
            assert!((read(&s.details) - description_font * (16. / 12.)).abs() < 0.0001);
            assert_eq!((s.name.id(), s.details.id()), ids);
        }
    });
}
