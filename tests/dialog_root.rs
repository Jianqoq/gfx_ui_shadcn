//! Headless assertions cover committed factory/ownership semantics, not native focus dispatch.
use gfx_ui_shadcn::{
    button::{Button, ButtonProps},
    dialog::*,
    gfx_ui::{
        build::Widget,
        elements::Text,
        macros::component,
        testing::{layout_node_count, semantic_snapshot, with_build_context},
    },
    theme::Theme,
};
use std::{cell::Cell, rc::Rc};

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
        let theme = Theme::default();
        host.dialog
            .configure::<Text, _>(
                ctx,
                &theme,
                &state,
                DialogProps::default(),
                DialogEvents::default(),
                |body, _, _| {
                    body.text("Content".to_owned());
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
        assert_eq!(
            snapshot
                .nodes
                .iter()
                .find(|n| n.name.as_deref() == Some("Open"))
                .unwrap()
                .expanded,
            Some(false)
        );
        for _ in 0..2 {
            semantic_snapshot(host.as_mut(), ctx, (960.0, 720.0)).unwrap();
        }
        assert!(
            context.popup_id().is_some(),
            "an unchanged open=true source must remount fresh content"
        );
        assert_ne!(context.popup_id(), Some(first_popup));
        assert_eq!(state.trigger.get_val(), None);
    });
}
