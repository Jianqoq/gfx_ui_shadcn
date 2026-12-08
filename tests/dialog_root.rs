//! Headless assertions cover committed factory/ownership semantics, not native focus dispatch.
use gfx_ui_shadcn::{
    button::{Button, ButtonProps},
    dialog::*,
    gfx_ui::{
        build::Widget,
        elements::{Rect, Text},
        macros::component,
        motion::MotionPolicy,
        semantics::SemanticPopup,
        testing::{layout_node_count, semantic_snapshot, with_build_context},
    },
    theme::Theme,
};
use std::{cell::Cell, rc::Rc};

#[path = "support/frames.rs"]
mod frames;

#[test]
fn each_committed_open_constructs_fresh_content_and_closed_owners_do_not_keep_it() {
    with_build_context(|ctx| {
        let mut root: Box<Dialog> = Dialog::build(ctx).unwrap();
        let state = DialogState::new(true);
        let count = Rc::new(Cell::new(0));
        let seen = count.clone();
        root.configure::<Text, _>(
            ctx,
            &Theme::default(),
            &state,
            DialogProps::default(),
            DialogEvents::default(),
            move |body, _, _| {
                seen.set(seen.get() + 1);
                body.text("Fresh content".to_owned()).automation_id("body");
                Ok(())
            },
        )
        .unwrap();
        // Mutations submitted by prepare become eligible in the next snapshot, as in a window.
        semantic_snapshot(&mut *root, ctx, (960.0, 720.0)).unwrap();
        let first = semantic_snapshot(&mut *root, ctx, (960.0, 720.0)).unwrap();
        let id = first.unique_node_by_automation_id("body").unwrap().id;
        assert_eq!(count.get(), 1);
        state.open.set(false);
        semantic_snapshot(&mut *root, ctx, (960.0, 720.0)).unwrap();
        let closed = semantic_snapshot(&mut *root, ctx, (960.0, 720.0)).unwrap();
        assert!(closed.unique_node_by_automation_id("body").is_none());
        assert_eq!(root.context().status(), DialogStatus::Closed);
        state.open.set(true);
        semantic_snapshot(&mut *root, ctx, (960.0, 720.0)).unwrap();
        let second = semantic_snapshot(&mut *root, ctx, (960.0, 720.0)).unwrap();
        assert_ne!(second.unique_node_by_automation_id("body").unwrap().id, id);
        assert_eq!(count.get(), 2);
    });
}
#[test]
fn a_close_before_the_queued_mount_never_initializes_or_presents_a_stale_body() {
    with_build_context(|ctx| {
        let mut root: Box<Dialog> = Dialog::build(ctx).unwrap();
        let state = DialogState::new(true);
        let count = Rc::new(Cell::new(0));
        let seen = count.clone();
        root.configure::<Text, _>(
            ctx,
            &Theme::default(),
            &state,
            DialogProps::default(),
            DialogEvents::default(),
            move |body, _, _| {
                seen.set(seen.get() + 1);
                body.text("Must not appear".to_owned())
                    .automation_id("body");
                Ok(())
            },
        )
        .unwrap();
        semantic_snapshot(&mut *root, ctx, (960.0, 720.0)).unwrap();
        state.open.set(false);
        for _ in 0..2 {
            let snapshot = semantic_snapshot(&mut *root, ctx, (960.0, 720.0)).unwrap();
            assert!(snapshot.unique_node_by_automation_id("body").is_none());
        }
        assert_eq!(count.get(), 0);
        assert_eq!(root.context().status(), DialogStatus::Closed);
    });
}
#[test]
fn failed_factories_roll_back_the_candidate_and_retired_contexts_cannot_enqueue() {
    with_build_context(|ctx| {
        let mut root: Box<Dialog> = Dialog::build(ctx).unwrap();
        let state = DialogState::new(true);
        root.configure::<Text, _>(
            ctx,
            &Theme::default(),
            &state,
            DialogProps::default(),
            DialogEvents::default(),
            |_, _, _| Err(anyhow::anyhow!("body rejected").into()),
        )
        .unwrap();
        let before = layout_node_count(ctx);
        semantic_snapshot(&mut *root, ctx, (960.0, 720.0)).unwrap();
        assert!(semantic_snapshot(&mut *root, ctx, (960.0, 720.0)).is_err());
        assert_eq!(layout_node_count(ctx), before);
        assert_eq!(root.context().status(), DialogStatus::Failed);
        assert!(root.context().popup_id().is_none());
        state.open.set(false);
        semantic_snapshot(&mut *root, ctx, (960.0, 720.0)).unwrap();
        assert_eq!(root.context().status(), DialogStatus::Closed);
        let context = root.context();
        ctx.remove(root.id()).unwrap();
        let retired = layout_node_count(ctx);
        state.open.set(true);
        assert!(context.open(None).is_err());
        assert!(context.close().is_err());
        assert_eq!(layout_node_count(ctx), retired);
    });
}
#[test]
fn detached_triggers_require_the_same_window_even_when_element_ids_overlap() {
    with_build_context(|ctx| {
        let root: Box<Dialog> = Dialog::build(ctx).unwrap();
        let context = root.context();
        with_build_context(|other| {
            let mut trigger: Box<DialogTrigger<Button>> = DialogTrigger::build(other).unwrap();
            assert!(
                trigger
                    .configure(
                        other,
                        &Theme::default(),
                        &context,
                        ButtonProps {
                            label: "Open",
                            ..Default::default()
                        },
                        None,
                        DialogActionEvents::default()
                    )
                    .is_err()
            );
        });
    });
}
#[component(hierarchy:root {title description})]
struct Heading {
    #[child]
    root: gfx_ui_shadcn::gfx_ui::elements::Rect,
    #[child]
    title: DialogTitle,
    #[child]
    description: DialogDescription,
}
#[test]
fn static_header_composition_and_show_close_replacement_preserve_the_popup() {
    with_build_context(|ctx| {
        let mut root: Box<Dialog> = Dialog::build(ctx).unwrap();
        let state = DialogState::new(true);
        root.configure::<Heading, _>(
            ctx,
            &Theme::default(),
            &state,
            DialogProps::default(),
            DialogEvents::default(),
            |body, ctx, dialog| {
                let theme = dialog.theme()?;
                body.title.configure_in(ctx, &theme, "Title", dialog)?;
                body.description
                    .configure_in(ctx, &theme, "Description", dialog)?;
                dialog
                    .popup_semantics()
                    .unwrap()
                    .set_automation_id("popup".to_owned());
                Ok(())
            },
        )
        .unwrap();
        semantic_snapshot(&mut *root, ctx, (960.0, 720.0)).unwrap();
        let before = semantic_snapshot(&mut *root, ctx, (960.0, 720.0)).unwrap();
        let popup = before.unique_node_by_automation_id("popup").unwrap().id;
        let title = before
            .nodes
            .iter()
            .find(|n| n.name.as_deref() == Some("Title"))
            .unwrap()
            .id;
        assert_eq!(
            before
                .unique_node_by_automation_id("popup")
                .unwrap()
                .labelled_by,
            vec![title]
        );
        // Reconfiguration replaces the content chrome's source without remounting the existing body.
        root.configure::<Heading, _>(
            ctx,
            &Theme::default(),
            &state,
            DialogProps {
                show_close_button: false,
                ..Default::default()
            },
            DialogEvents::default(),
            |_, _, _| Ok(()),
        )
        .unwrap();
        let after = semantic_snapshot(&mut *root, ctx, (960.0, 720.0)).unwrap();
        assert_eq!(
            after.unique_node_by_automation_id("popup").unwrap().id,
            popup
        );
        assert!(
            !after
                .nodes
                .iter()
                .any(|n| n.name.as_deref() == Some("Close"))
        );
        assert_eq!(
            after
                .nodes
                .iter()
                .find(|n| n.name.as_deref() == Some("Title"))
                .unwrap()
                .id,
            title
        );
    });
}

#[component(hierarchy:root {trigger dialog})]
struct TriggerHost {
    #[child]
    root: gfx_ui_shadcn::gfx_ui::elements::Rect,
    #[child]
    trigger: DialogTrigger<Button>,
    #[child]
    dialog: Dialog,
}
#[test]
fn forced_unmount_retires_managed_trigger_ownership_even_if_open_remains_true() {
    with_build_context(|ctx| {
        let mut host = TriggerHost::build(ctx).unwrap();
        let state = DialogState::new(false);
        state.modal.set(DialogModal::NonModal);
        let theme = Theme::default();
        host.dialog
            .configure::<Text, _>(
                ctx,
                &theme,
                &state,
                DialogProps::default(),
                DialogEvents::default(),
                |body, _, dialog| {
                    body.text("Content".to_owned());
                    dialog
                        .popup_semantics()
                        .unwrap()
                        .set_automation_id("popup".to_owned());
                    Ok(())
                },
            )
            .unwrap();
        host.trigger
            .configure(
                ctx,
                &theme,
                &host.dialog.context(),
                ButtonProps {
                    label: "Open",
                    ..Default::default()
                },
                None,
                DialogActionEvents::default(),
            )
            .unwrap();
        let context = host.dialog.context();
        context.open(Some(host.trigger.id())).unwrap();
        for _ in 0..2 {
            semantic_snapshot(host.as_mut(), ctx, (960.0, 720.0)).unwrap();
        }
        assert_eq!(state.trigger.get_val(), Some(host.trigger.id()));
        let first_popup = context.popup_id().unwrap();
        context.unmount().unwrap();
        let snapshot = semantic_snapshot(host.as_mut(), ctx, (960.0, 720.0)).unwrap();
        assert!(
            state.open.get_val(),
            "unmount does not publish a new logical open value"
        );
        assert_eq!(
            state.trigger.get_val(),
            None,
            "actual unmount retires the managed active trigger"
        );
        let trigger = snapshot
            .nodes
            .iter()
            .find(|n| n.name.as_deref() == Some("Open"))
            .unwrap();
        assert_eq!(trigger.expanded, Some(false));
        assert!(trigger.controls.is_empty());
        for _ in 0..2 {
            semantic_snapshot(host.as_mut(), ctx, (960.0, 720.0)).unwrap();
        }
        assert!(
            context.popup_id().is_some(),
            "an unchanged open=true source must remount fresh content"
        );
        assert_ne!(context.popup_id(), Some(first_popup));
        let remounted = frames::idle(host.as_mut(), ctx, (960.0, 720.0)).unwrap();
        let popup = remounted.unique_node_by_automation_id("popup").unwrap();
        let trigger = remounted
            .nodes
            .iter()
            .find(|n| n.name.as_deref() == Some("Open"))
            .unwrap();
        assert_eq!(trigger.controls, [popup.id]);
        assert_eq!(trigger.expanded, Some(false));
        assert_eq!(state.trigger.get_val(), None);
    });
}

#[component(hierarchy:root { primary secondary dialog })]
struct TriggerRelations {
    #[child]
    root: Rect,
    #[child]
    primary: DialogTrigger<Button>,
    #[child]
    secondary: DialogTrigger<Button>,
    #[child]
    dialog: Dialog,
}

#[test]
fn only_the_active_open_dialog_trigger_controls_the_current_popup() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let state = DialogState::default();
        state.modal.set(DialogModal::NonModal);
        let mut root: Box<TriggerRelations> = TriggerRelations::build(ctx).unwrap();
        root.dialog
            .configure::<Text, _>(
                ctx,
                &theme,
                &state,
                DialogProps::default(),
                DialogEvents::default(),
                |body, _, dialog| {
                    body.text("Confirmation".to_owned());
                    dialog
                        .popup_semantics()
                        .unwrap()
                        .set_automation_id("popup".to_owned());
                    Ok(())
                },
            )
            .unwrap();
        let dialog = root.dialog.context();
        for (trigger, name) in [
            (&mut root.primary, "primary"),
            (&mut root.secondary, "secondary"),
        ] {
            trigger
                .configure(
                    ctx,
                    &theme,
                    &dialog,
                    ButtonProps {
                        label: name,
                        ..Default::default()
                    },
                    None,
                    DialogActionEvents::default(),
                )
                .unwrap();
            trigger.automation_id(name);
        }
        let trigger_ids = [root.primary.id(), root.secondary.id()];
        let closed = frames::idle(root.as_mut(), ctx, (960.0, 720.0)).unwrap();
        for name in ["primary", "secondary"] {
            let trigger = closed.unique_node_by_automation_id(name).unwrap();
            assert_eq!(trigger.has_popup, Some(SemanticPopup::Dialog));
            assert_eq!(trigger.expanded, Some(false));
            assert!(
                trigger.expandable,
                "the Windows disclosure must accept Expand"
            );
            assert!(trigger.controls.is_empty());
        }
        assert!(dialog.open(Some(trigger_ids[0])).unwrap());
        let mut first_popup = None;
        for (index, owner) in trigger_ids.into_iter().enumerate() {
            state.trigger.set(Some(owner));
            let opened = frames::idle(root.as_mut(), ctx, (960.0, 720.0)).unwrap();
            let popup = opened.unique_node_by_automation_id("popup").unwrap().id;
            assert_eq!(*first_popup.get_or_insert(popup), popup);
            for (candidate, name) in ["primary", "secondary"].into_iter().enumerate() {
                let trigger = opened.unique_node_by_automation_id(name).unwrap();
                assert_eq!(trigger.expanded, Some(index == candidate));
                assert!(
                    trigger.expandable,
                    "the active trigger must accept Collapse"
                );
                if index == candidate {
                    assert_eq!(trigger.controls.as_slice(), &[popup]);
                } else {
                    assert!(trigger.controls.is_empty());
                }
            }
        }
        state.trigger.set(None);
        let unowned = frames::idle(root.as_mut(), ctx, (960.0, 720.0)).unwrap();
        assert_eq!(
            unowned.unique_node_by_automation_id("popup").map(|n| n.id),
            first_popup
        );
        for name in ["primary", "secondary"] {
            let trigger = unowned.unique_node_by_automation_id(name).unwrap();
            assert_eq!(trigger.expanded, Some(false));
            assert!(trigger.controls.is_empty());
        }
        assert!(dialog.close().unwrap());
        let closed = frames::idle(root.as_mut(), ctx, (960.0, 720.0)).unwrap();
        for name in ["primary", "secondary"] {
            assert!(
                closed
                    .unique_node_by_automation_id(name)
                    .unwrap()
                    .controls
                    .is_empty()
            );
        }
        assert!(dialog.open(Some(trigger_ids[1])).unwrap());
        let reopened = frames::idle(root.as_mut(), ctx, (960.0, 720.0)).unwrap();
        let replacement = reopened.unique_node_by_automation_id("popup").unwrap().id;
        assert_ne!(Some(replacement), first_popup);
        assert_eq!(
            reopened
                .unique_node_by_automation_id("secondary")
                .unwrap()
                .controls,
            [replacement]
        );
    });
}
