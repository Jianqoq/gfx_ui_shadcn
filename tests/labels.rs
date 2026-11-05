#[path = "support/context.rs"]
mod font_context;
use font_context::with_fonts as with_build_context;
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        build::Widget,
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::SemanticRole,
        testing::{pointer_handler_counts, semantic_snapshot},
        var::StateCell,
    },
    input::{Input, InputEvents, InputProps},
    label::{Label, LabelProps},
    style::Style,
    text_field::TextFieldState,
    theme::{Mode, Theme},
};
#[component(hierarchy:root {label first second})]
struct Pair {
    #[child]
    root: Rect,
    #[child]
    label: Label,
    #[child]
    first: Input,
    #[child]
    second: Input,
}
#[test]
fn labels_have_official_line_height_live_relationships_and_stable_theme_identity() {
    with_build_context(|ctx| {
        let mut pair = Pair::build(ctx).unwrap();
        let theme = Theme::default();
        pair.root
            .width(px(320.0))
            .flex_direction(flex_column())
            .gap(px(8.0));
        pair.first
            .configure(
                ctx,
                &theme,
                &TextFieldState::new(""),
                InputProps {
                    accessible_name: "Email",
                    ..Default::default()
                },
                InputEvents::default(),
            )
            .unwrap();
        pair.second.visible(false);
        pair.label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Email",
                    target: Some(pair.first.id()),
                    ..Default::default()
                },
            )
            .unwrap();
        pair.label
            .link()
            .connect_text_input(ctx, &mut *pair.first)
            .unwrap();
        let identity = pair.first.id();
        for (style, mode, height) in [
            (Style::Nova, Mode::Light, 32.0),
            (Style::Vega, Mode::Dark, 36.0),
        ] {
            theme.style.set(style);
            theme.set_mode(mode);
            let snapshot = semantic_snapshot(pair.as_mut(), ctx, (320.0, 100.0)).unwrap();
            let label = snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::Label)
                .unwrap();
            let input = snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::TextField)
                .unwrap();
            assert!(!label.focusable);
            assert_eq!(label.bounds.height, 14.0);
            assert_eq!(input.bounds.y, label.bounds.y + 22.0);
            assert_eq!(input.bounds.height, height);
            assert_eq!(input.labelled_by, [label.id]);
            assert_eq!(pair.first.id(), identity);
        }
    });
}
#[test]
fn reassigning_and_removing_an_explicit_target_updates_both_controls_without_remounting() {
    with_build_context(|ctx| {
        let mut pair = Pair::build(ctx).unwrap();
        let theme = Theme::default();
        pair.root.width(px(320.0)).flex_direction(flex_column());
        for (input, name) in [(&mut pair.first, "First"), (&mut pair.second, "Second")] {
            input
                .configure(
                    ctx,
                    &theme,
                    &TextFieldState::new(""),
                    InputProps {
                        accessible_name: name,
                        ..Default::default()
                    },
                    InputEvents::default(),
                )
                .unwrap();
            input.automation_id(name);
        }
        pair.label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Selection",
                    target: Some(pair.first.id()),
                    ..Default::default()
                },
            )
            .unwrap();
        let link = pair.label.link();
        link.connect_text_input(ctx, &mut *pair.first).unwrap();
        link.connect_text_input(ctx, &mut *pair.second).unwrap();
        let identities = (pair.first.id(), pair.second.id());
        for target in [Some(pair.first.id()), Some(pair.second.id()), None] {
            pair.label
                .configure(
                    ctx,
                    &theme,
                    LabelProps {
                        text: "Selection",
                        target,
                        ..Default::default()
                    },
                )
                .unwrap();
            let snapshot = semantic_snapshot(pair.as_mut(), ctx, (320.0, 150.0)).unwrap();
            for (name, id) in [("First", identities.0), ("Second", identities.1)] {
                let node = snapshot.unique_node_by_automation_id(name).unwrap();
                assert_eq!(!node.labelled_by.is_empty(), target == Some(id));
            }
            assert_eq!((pair.first.id(), pair.second.id()), identities);
        }
    });
}
#[test]
fn disabled_label_groups_suppress_pointer_hits_but_preserve_keyboard_children() {
    with_build_context(|ctx| {
        let mut label = Label::build(ctx).unwrap();
        let theme = Theme::default();
        let peer = StateCell::new(true);
        let group = StateCell::new(false);
        label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    accessible_name: Some("Actions"),
                    has_custom_content: true,
                    peer_disabled: Some(&peer),
                    group_disabled: Some(&group),
                    ..Default::default()
                },
            )
            .unwrap();
        let t = theme.clone();
        label
            .content
            .handle()
            .push_with::<Button, _>(move |button, ctx| {
                button.configure(
                    ctx,
                    &t,
                    ButtonProps {
                        label: "Embedded",
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )?;
                button.automation_id("embedded");
                Ok(())
            })
            .unwrap();
        let initial = semantic_snapshot(label.as_mut(), ctx, (200.0, 70.0)).unwrap();
        let child = initial.unique_node_by_automation_id("embedded").unwrap();
        assert!(!child.disabled && child.focusable && child.invokable);
        let identity = child.id;
        group.set(true);
        let disabled = semantic_snapshot(label.as_mut(), ctx, (200.0, 70.0)).unwrap();
        let child = disabled.unique_node_by_automation_id("embedded").unwrap();
        assert!(!child.disabled && child.focusable && child.invokable);
        let mut hits = gfx_ui_shadcn::gfx_ui::hit_test::result::BoxHitTestResult::new();
        assert!(
            !label
                .hit_test(
                    &mut hits,
                    (
                        child.bounds.x + child.bounds.width / 2.,
                        child.bounds.y + child.bounds.height / 2.
                    ),
                    None
                )
                .unwrap()
        );
        assert!(hits.is_empty());
        assert_eq!(child.id, identity);
        group.set(false);
        peer.set(false);
        let restored = semantic_snapshot(label.as_mut(), ctx, (200.0, 70.0)).unwrap();
        let child = restored.unique_node_by_automation_id("embedded").unwrap();
        assert!(!child.disabled && child.invokable);
        assert_eq!(child.id, identity);
    });
}
#[test]
fn replacement_and_failed_self_association_preserve_label_ownership_and_sources() {
    with_build_context(|ctx| {
        let mut label = Label::build(ctx).unwrap();
        let theme = Theme::default();
        let old = StateCell::new(false);
        let current = StateCell::new(false);
        label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Old",
                    group_disabled: Some(&old),
                    ..Default::default()
                },
            )
            .unwrap();
        label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Current",
                    group_disabled: Some(&current),
                    has_custom_content: true,
                    ..Default::default()
                },
            )
            .unwrap();
        let child = StateCell::new(None);
        let output = child.clone();
        label
            .content
            .handle()
            .push_with::<Rect, _>(move |rect, ctx| {
                rect.width(px(16.0)).height(px(16.0));
                rect.on_hovered(ctx, |_| Ok(()));
                output.set(Some(rect.id()));
                Ok(())
            })
            .unwrap();
        semantic_snapshot(label.as_mut(), ctx, (200.0, 50.0)).unwrap();
        let id = child.get_val().unwrap();
        label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Updated",
                    group_disabled: Some(&current),
                    has_custom_content: true,
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(pointer_handler_counts(ctx, id).hovered, 1);
        old.set(true);
        assert!(label.interaction_handle().is_enabled());
        let self_id = label.id();
        assert!(
            label
                .configure(
                    ctx,
                    &theme,
                    LabelProps {
                        text: "Rejected",
                        target: Some(self_id),
                        group_disabled: Some(&old),
                        ..Default::default()
                    }
                )
                .is_err()
        );
        current.set(true);
        let snapshot = semantic_snapshot(label.as_mut(), ctx, (200.0, 50.0)).unwrap();
        let node = snapshot
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Label)
            .unwrap();
        assert_eq!(node.name.as_deref(), Some("Updated"));
        assert!(!node.disabled);
        assert_eq!(
            label.pointer_events(),
            gfx_ui_shadcn::gfx_ui::interaction::PointerEvents::None
        );
        assert_eq!(pointer_handler_counts(ctx, id).hovered, 1);
        assert!(label.link().connect(ctx, label.root.as_mut()).is_err());
    });
}

#[test]
fn rejected_candidate_association_cannot_change_a_committed_controls_accessible_label() {
    use gfx_ui_shadcn::gfx_ui::elements::DynChildren;
    use std::{cell::RefCell, rc::Rc};
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut pair = Pair::build(ctx).unwrap();
        pair.root.width(px(300.0)).flex_direction(flex_column());
        pair.second.visible(false);
        pair.first
            .configure(
                ctx,
                &theme,
                &TextFieldState::new(""),
                InputProps {
                    accessible_name: "Committed",
                    ..Default::default()
                },
                InputEvents::default(),
            )
            .unwrap();
        pair.first.automation_id("committed");
        pair.label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Original",
                    target: Some(pair.first.id()),
                    ..Default::default()
                },
            )
            .unwrap();
        pair.label
            .link()
            .connect_text_input(ctx, &mut *pair.first)
            .unwrap();
        let initial = semantic_snapshot(pair.as_mut(), ctx, (300.0, 100.0)).unwrap();
        let original = initial
            .unique_node_by_automation_id("committed")
            .unwrap()
            .labelled_by
            .clone();
        assert_eq!(original.len(), 1);
        let mut other = Label::build(ctx).unwrap();
        other
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Candidate",
                    target: Some(pair.first.id()),
                    ..Default::default()
                },
            )
            .unwrap();
        let link = other.link();
        let committed = Rc::new(RefCell::new(pair));
        let shared = committed.clone();
        let mut host = DynChildren::build(ctx).unwrap();
        host.width(px(20.0)).height(px(20.0));
        host.handle()
            .push_with::<Rect, _>(move |_, ctx| {
                link.connect_text_input(ctx, &mut *shared.borrow_mut().first)?;
                Ok(())
            })
            .unwrap();
        assert!(semantic_snapshot(host.as_mut(), ctx, (20.0, 20.0)).is_err());
        host.handle().clear().unwrap();
        semantic_snapshot(host.as_mut(), ctx, (20.0, 20.0)).unwrap();
        let mut pair = committed.borrow_mut();
        let after = semantic_snapshot(pair.as_mut(), ctx, (300.0, 100.0)).unwrap();
        assert_eq!(
            after
                .unique_node_by_automation_id("committed")
                .unwrap()
                .labelled_by,
            original
        );
    });
}

#[test]
fn label_pointer_binding_preserves_authored_availability_and_discards_old_groups() {
    use gfx_ui_shadcn::gfx_ui::interaction::PointerEvents;
    with_build_context(|ctx| {
        let mut label = Label::build(ctx).unwrap();
        let theme = Theme::default();
        let old = StateCell::new(false);
        let current = StateCell::new(false);
        label.root.set_enabled(false);
        label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Old",
                    group_disabled: Some(&old),
                    ..Default::default()
                },
            )
            .unwrap();
        assert!(!label.interaction_handle().is_enabled());
        label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Current",
                    group_disabled: Some(&current),
                    ..Default::default()
                },
            )
            .unwrap();
        old.set(true);
        assert_eq!(label.pointer_events(), PointerEvents::Inherit);
        assert!(!label.interaction_handle().is_enabled());
        label.root.set_enabled(true);
        current.set(true);
        old.set(false);
        assert_eq!(label.pointer_events(), PointerEvents::None);
        assert!(label.interaction_handle().is_enabled());
        current.set(false);
        assert_eq!(label.pointer_events(), PointerEvents::Inherit);
    });
}

#[test]
fn label_cursor_tracks_peer_disability_without_bubbling_mouse_move_over_children() {
    use gfx_ui_shadcn::gfx_ui::{input::CursorIcon, testing::settled_semantic_snapshot};
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut label = Label::build(ctx).unwrap();
        let mut button = Button::build(ctx).unwrap();
        button
            .configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Action",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        assert_eq!(
            button.root.get_base().get_cursor(),
            Some(CursorIcon::Default)
        );
        button.root.cursor_icon(CursorIcon::Crosshair);
        assert!(
            button
                .configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label: "Action",
                        leading_icon: Some("<svg"),
                        ..Default::default()
                    },
                    ButtonEvents::default()
                )
                .is_err()
        );
        assert_eq!(
            button.root.get_base().get_cursor(),
            Some(CursorIcon::Crosshair),
            "rejected button configuration must preserve caller-authored cursor state"
        );
        let group = StateCell::new(true);
        let old = StateCell::new(false);
        label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Label",
                    group_disabled: Some(&group),
                    peer_disabled: Some(&old),
                    ..Default::default()
                },
            )
            .unwrap();
        let assert_cursor = |label: &mut Box<Label>,
                             ctx: &mut gfx_ui_shadcn::gfx_ui::build::BuildContext,
                             expected| {
            settled_semantic_snapshot(label.as_mut(), ctx, (200., 60.)).unwrap();
            assert_eq!(label.root.get_base().get_cursor(), Some(expected));
        };
        // The browser UA gives label/button an explicit default cursor. A disabled peer
        // changes only the label declaration; child declarations keep normal precedence.
        assert_cursor(&mut label, ctx, CursorIcon::Default);
        let redraw = label.root.get_base().get_redraw_signal();
        redraw.set(false);
        old.set(true);
        assert!(
            redraw.get(),
            "peer changes must redraw even while group opacity remains 0.5"
        );
        assert_cursor(&mut label, ctx, CursorIcon::NotAllowed);
        let current = StateCell::new(false);
        label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Label",
                    peer_disabled: Some(&current),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_cursor(&mut label, ctx, CursorIcon::Default);
        old.set(false);
        old.set(true);
        assert_cursor(&mut label, ctx, CursorIcon::Default);
        current.set(true);
        assert_cursor(&mut label, ctx, CursorIcon::NotAllowed);
        assert!(
            label
                .configure(
                    ctx,
                    &theme,
                    LabelProps {
                        target: Some(label.id()),
                        ..Default::default()
                    }
                )
                .is_err()
        );
        current.set(false);
        assert_cursor(&mut label, ctx, CursorIcon::Default);
        ctx.remove(label.id()).unwrap();
        redraw.set(false);
        current.set(true);
        old.set(false);
        assert!(
            !redraw.get(),
            "removed labels must retire their peer cursor subscription"
        );
    });
}
