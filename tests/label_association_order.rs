//! Implicit Label association follows current connected authored order, never mount chronology.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{DynChildId, Rect},
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::AutomationSnapshot,
        testing::{settled_semantic_snapshot, with_build_context},
        var::StateCell,
    },
    label::{Label, LabelProps},
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};

fn configure(label: &mut Label, ctx: &mut BuildContext) {
    label
        .configure(
            ctx,
            &Theme::default(),
            LabelProps {
                text: "Choices",
                has_custom_content: true,
                ..Default::default()
            },
        )
        .unwrap();
    label.automation_id("label");
}
fn child(label: &Label, ctx_theme: Theme, name: &'static str, index: Option<usize>) -> DynChildId {
    let setup = move |button: &mut Box<Button>, ctx: &mut BuildContext| {
        button.configure(
            ctx,
            &ctx_theme,
            ButtonProps {
                label: name,
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        button.automation_id(name);
        Ok(())
    };
    let handle = label.root.handle();
    match index {
        None => handle.push_with::<Button, _>(setup).unwrap().0,
        Some(index) => handle.insert_with::<Button, _>(index, setup).unwrap().0,
    }
}
fn fixture(ctx: &mut BuildContext, configured: bool) -> (Box<Label>, DynChildId, DynChildId) {
    ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
    ctx.default_font = FONT_FAMILY;
    let mut label = Label::build(ctx).unwrap();
    label.width(px(640.)).height(px(200.));
    if configured {
        configure(&mut label, ctx);
    }
    let first = child(&label, Theme::default(), "First", None);
    let second = child(&label, Theme::default(), "Second", None);
    (label, first, second)
}
fn check(snapshot: &AutomationSnapshot, target: &str) {
    let label_id = snapshot.unique_node_by_automation_id("label").unwrap().id;
    for name in ["First", "Second", "Inserted"] {
        if let Some(node) = snapshot
            .nodes
            .iter()
            .find(|n| n.automation_id.as_deref() == Some(name))
        {
            assert_eq!(
                node.labelled_by,
                if name == target {
                    vec![label_id]
                } else {
                    vec![]
                },
                "Wrong current implicit target for {name}"
            );
        }
    }
}
#[test]
fn retained_dynamic_reordering_changes_the_implicit_target_without_remounting() {
    with_build_context(|ctx| {
        let (mut label, first, second) = fixture(ctx, true);
        let before = settled_semantic_snapshot(label.as_mut(), ctx, (640., 200.)).unwrap();
        check(&before, "First");
        let ids = before
            .nodes
            .iter()
            .filter_map(|n| n.automation_id.clone().map(|name| (name, n.id)))
            .collect::<Vec<_>>();
        label.root.handle().move_child(second, 0).unwrap();
        let reordered = settled_semantic_snapshot(label.as_mut(), ctx, (640., 200.)).unwrap();
        check(&reordered, "Second");
        for (name, id) in ids {
            assert_eq!(
                reordered.unique_node_by_automation_id(&name).unwrap().id,
                id
            );
        }
        label.root.handle().move_child(first, 0).unwrap();
        let restored = settled_semantic_snapshot(label.as_mut(), ctx, (640., 200.)).unwrap();
        check(&restored, "First");
    });
}
#[test]
fn inserting_before_existing_controls_uses_the_new_authored_first_child() {
    with_build_context(|ctx| {
        let (mut label, _, _) = fixture(ctx, true);
        settled_semantic_snapshot(label.as_mut(), ctx, (640., 200.)).unwrap();
        child(&label, Theme::default(), "Inserted", Some(0));
        let snapshot = settled_semantic_snapshot(label.as_mut(), ctx, (640., 200.)).unwrap();
        check(&snapshot, "Inserted");
    });
}
#[test]
fn removing_the_current_implicit_target_selects_the_next_committed_control() {
    with_build_context(|ctx| {
        let (mut label, first, _) = fixture(ctx, true);
        settled_semantic_snapshot(label.as_mut(), ctx, (640., 200.)).unwrap();
        label.root.handle().remove(first).unwrap();
        let snapshot = settled_semantic_snapshot(label.as_mut(), ctx, (640., 200.)).unwrap();
        check(&snapshot, "Second");
    });
}
#[test]
fn controls_committed_before_label_configuration_are_discovered() {
    with_build_context(|ctx| {
        let (mut label, _, _) = fixture(ctx, false);
        settled_semantic_snapshot(label.as_mut(), ctx, (640., 200.)).unwrap();
        configure(&mut label, ctx);
        let snapshot = settled_semantic_snapshot(label.as_mut(), ctx, (640., 200.)).unwrap();
        check(&snapshot, "First");
    });
}
#[test]
fn disabled_first_control_remains_the_associated_control() {
    with_build_context(|ctx| {
        let (mut label, _, _) = fixture(ctx, true);
        let theme = Theme::default();
        label
            .root
            .handle()
            .insert_with::<Button, _>(0, move |button, ctx| {
                button.configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label: "Inserted",
                        disabled: Some(&StateCell::new(true)),
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )?;
                button.automation_id("Inserted");
                Ok(())
            })
            .unwrap();
        let snapshot = settled_semantic_snapshot(label.as_mut(), ctx, (640., 200.)).unwrap();
        check(&snapshot, "Inserted");
        assert!(
            snapshot
                .unique_node_by_automation_id("Inserted")
                .unwrap()
                .disabled
        );
    });
}

#[component(hierarchy:root {label {first second} elsewhere})]
struct StaticScene {
    #[child]
    root: Rect,
    #[child]
    label: Label,
    #[child]
    first: Button,
    #[child]
    second: Button,
    #[child]
    elsewhere: Rect,
}
#[test]
fn a_retained_control_moved_out_of_the_label_no_longer_owns_its_association() {
    with_build_context(|ctx| {
        let mut scene = StaticScene::build(ctx).unwrap();
        scene
            .root
            .width(px(640.))
            .height(px(240.))
            .flex_direction(flex_column());
        configure(&mut scene.label, ctx);
        for (control, name) in [(&mut scene.first, "First"), (&mut scene.second, "Second")] {
            control
                .configure(
                    ctx,
                    &Theme::default(),
                    ButtonProps {
                        label: name,
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )
                .unwrap();
            control.automation_id(name);
        }
        let before = settled_semantic_snapshot(scene.as_mut(), ctx, (640., 240.)).unwrap();
        check(&before, "First");
        ctx.tree
            .remove_child(scene.label.id(), scene.first.id())
            .unwrap();
        ctx.tree
            .add_child(scene.elsewhere.id(), scene.first.id())
            .unwrap();
        let moved = settled_semantic_snapshot(scene.as_mut(), ctx, (640., 240.)).unwrap();
        check(&moved, "Second");
        ctx.tree
            .remove_child(scene.elsewhere.id(), scene.first.id())
            .unwrap();
        ctx.tree
            .add_child(scene.label.id(), scene.first.id())
            .unwrap();
        let restored = settled_semantic_snapshot(scene.as_mut(), ctx, (640., 240.)).unwrap();
        check(&restored, "Second");
    });
}

#[test]
fn static_children_participate_without_mounted_content_and_follow_live_button_kind() {
    with_build_context(|ctx| {
        let mut scene = StaticScene::build(ctx).unwrap();
        let theme = Theme::default();
        let second = scene.second.id();
        scene.root.width(px(640.)).height(px(240.));
        scene.label.automation_id("label");
        for (control, name) in [(&mut scene.first, "First"), (&mut scene.second, "Second")] {
            control
                .configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label: name,
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )
                .unwrap();
            control.automation_id(name);
        }
        for (native, explicit, show_mounted, target) in [
            (true, Some(second), false, "Second"),
            (true, None, false, "First"),
            (false, None, false, "Second"),
            (true, None, true, "First"),
            (true, None, false, "First"),
        ] {
            scene
                .label
                .configure(
                    ctx,
                    &theme,
                    LabelProps {
                        text: "Choices",
                        has_custom_content: show_mounted,
                        target: explicit,
                        ..Default::default()
                    },
                )
                .unwrap();
            scene
                .first
                .configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label: "First",
                        native_button: native,
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )
                .unwrap();
            let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (640., 240.)).unwrap();
            check(&snapshot, target);
        }
    });
}

#[test]
fn field_label_uses_the_same_current_authored_order_after_retained_reordering() {
    use gfx_ui_shadcn::field::{FieldContext, FieldLabel, FieldLabelProps};
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        ctx.default_font = FONT_FAMILY;
        let mut label = FieldLabel::build(ctx).unwrap();
        label
            .configure(
                ctx,
                &Theme::default(),
                &FieldContext::default(),
                FieldLabelProps {
                    text: "Choices",
                    has_custom_content: true,
                    ..Default::default()
                },
            )
            .unwrap();
        label.automation_id("label");
        label.width(px(640.)).height(px(200.));
        let mut children = Vec::new();
        for name in ["First", "Second"] {
            let link = label.link();
            children.push(
                label
                    .content
                    .handle()
                    .push_with::<Button, _>(move |button, ctx| {
                        button.configure(
                            ctx,
                            &Theme::default(),
                            ButtonProps {
                                label: name,
                                ..Default::default()
                            },
                            ButtonEvents::default(),
                        )?;
                        button.automation_id(name);
                        link.connect(ctx, button.as_mut())?;
                        Ok(())
                    })
                    .unwrap()
                    .0,
            );
        }
        let initial = settled_semantic_snapshot(label.as_mut(), ctx, (640., 200.)).unwrap();
        check(&initial, "First");
        let first_id = initial.unique_node_by_automation_id("First").unwrap().id;
        label.content.handle().move_child(children[1], 0).unwrap();
        let reordered = settled_semantic_snapshot(label.as_mut(), ctx, (640., 200.)).unwrap();
        check(&reordered, "Second");
        assert_eq!(
            reordered.unique_node_by_automation_id("First").unwrap().id,
            first_id
        );
    });
}
