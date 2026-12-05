//! Optional aria-label must compose with real Label associations on native checkable controls.
#[path = "support/context.rs"]
mod font_context;
#[path = "support/frames.rs"]
mod frames;
use font_context::with_fonts as with_build_context;
use gfx_ui_shadcn::{
    checkable::{CheckableEvents, CheckableState},
    checkbox::{Checkbox, CheckboxProps},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
    },
    label::{Label, LabelProps},
    switch::{Switch, SwitchProps, SwitchRenderProps},
    theme::Theme,
};
#[component(hierarchy:root {check_label check switch_label toggle})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    check_label: Label,
    #[child]
    check: Checkbox,
    #[child]
    switch_label: Label,
    #[child]
    toggle: Switch,
}
fn configure(scene: &mut Scene, ctx: &mut BuildContext, names: [&str; 2], state: &CheckableState) {
    let theme = Theme::default();
    scene
        .check
        .configure(
            ctx,
            &theme,
            state,
            CheckboxProps {
                accessible_name: names[0],
                ..Default::default()
            },
            CheckableEvents::default(),
        )
        .unwrap();
    scene
        .toggle
        .configure(
            ctx,
            &theme,
            state,
            SwitchProps {
                accessible_name: names[1],
                ..Default::default()
            },
            CheckableEvents::default(),
        )
        .unwrap();
}
fn scene(ctx: &mut BuildContext) -> Box<Scene> {
    let mut scene = Scene::build(ctx).unwrap();
    scene
        .root
        .width(px(360.))
        .gap(px(8.))
        .flex_direction(flex_column());
    scene.check.automation_id("check");
    scene.toggle.automation_id("toggle");
    scene.check_label.automation_id("check-label");
    scene.switch_label.automation_id("switch-label");
    scene
}
#[test]
fn checkbox_and_switch_accept_default_props_without_an_invented_explicit_name_requirement() {
    with_build_context(|ctx| {
        let mut scene = scene(ctx);
        configure(&mut scene, ctx, ["", ""], &CheckableState::default());
        let snapshot = frames::idle(scene.as_mut(), ctx, (360., 240.)).unwrap();
        for id in ["check", "toggle"] {
            let node = snapshot.unique_node_by_automation_id(id).unwrap();
            assert_eq!(node.name, None);
            assert!(node.labelled_by.is_empty());
            assert_eq!(node.checked, Some(false));
        }
    });
}
#[test]
fn external_labels_name_both_checkable_controls_without_an_explicit_name() {
    with_build_context(|ctx| {
        let mut scene = scene(ctx);
        configure(&mut scene, ctx, ["", ""], &CheckableState::new(true));
        let theme = Theme::default();
        scene
            .check_label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Enable reports",
                    target: Some(scene.check.id()),
                    ..Default::default()
                },
            )
            .unwrap();
        scene
            .switch_label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Email notifications",
                    target: Some(scene.toggle.id()),
                    ..Default::default()
                },
            )
            .unwrap();
        scene
            .check_label
            .link()
            .connect(ctx, scene.check.as_mut())
            .unwrap();
        scene
            .switch_label
            .link()
            .connect(ctx, scene.toggle.as_mut())
            .unwrap();
        let snapshot = frames::idle(scene.as_mut(), ctx, (360., 240.)).unwrap();
        for (control, label) in [("check", "check-label"), ("toggle", "switch-label")] {
            let node = snapshot.unique_node_by_automation_id(control).unwrap();
            assert_eq!(
                node.name, None,
                "Label-derived naming was replaced by an explicit empty declaration"
            );
            assert_eq!(
                node.labelled_by,
                [snapshot.unique_node_by_automation_id(label).unwrap().id]
            );
            assert_eq!(node.checked, Some(true));
        }
    });
}
#[test]
fn removing_checkable_names_clears_retired_declarations_and_keeps_label_relations() {
    with_build_context(|ctx| {
        let mut scene = scene(ctx);
        let state = CheckableState::new(true);
        configure(&mut scene, ctx, ["Explicit", "Explicit"], &state);
        let theme = Theme::default();
        scene
            .check_label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Reports",
                    target: Some(scene.check.id()),
                    ..Default::default()
                },
            )
            .unwrap();
        scene
            .switch_label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Notifications",
                    target: Some(scene.toggle.id()),
                    ..Default::default()
                },
            )
            .unwrap();
        scene
            .check_label
            .link()
            .connect(ctx, scene.check.as_mut())
            .unwrap();
        scene
            .switch_label
            .link()
            .connect(ctx, scene.toggle.as_mut())
            .unwrap();
        let original = (scene.check.id(), scene.toggle.id());
        for name in ["Explicit", "", " \t ", "New name"] {
            configure(&mut scene, ctx, [name, name], &state);
            let snapshot = frames::idle(scene.as_mut(), ctx, (360., 240.)).unwrap();
            for (control, label) in [("check", "check-label"), ("toggle", "switch-label")] {
                let node = snapshot.unique_node_by_automation_id(control).unwrap();
                assert_eq!(
                    node.name.as_deref(),
                    if name.trim().is_empty() {
                        None
                    } else {
                        Some(name)
                    }
                );
                assert_eq!(
                    node.labelled_by,
                    [snapshot.unique_node_by_automation_id(label).unwrap().id]
                );
                assert_eq!(node.checked, Some(true));
            }
            assert_eq!((scene.check.id(), scene.toggle.id()), original);
        }
    });
}

#[test]
fn native_button_restores_its_linked_label_when_the_explicit_name_is_removed() {
    with_build_context(|ctx| {
        let mut scene = scene(ctx);
        let theme = Theme::default();
        let state = CheckableState::default();
        let original = scene.toggle.id();
        scene
            .switch_label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Notifications",
                    target: Some(original),
                    ..Default::default()
                },
            )
            .unwrap();
        scene
            .switch_label
            .link()
            .connect(ctx, scene.toggle.as_mut())
            .unwrap();

        for (name, native_button, from_label) in [
            ("Enable email", true, false),
            (" ", true, true),
            ("Enable email", false, true),
            ("Enable email", true, false),
        ] {
            scene
                .toggle
                .configure_render(
                    ctx,
                    &theme,
                    &state,
                    SwitchRenderProps {
                        switch: SwitchProps {
                            accessible_name: name,
                            ..Default::default()
                        },
                        native_button,
                        ..Default::default()
                    },
                    CheckableEvents::default(),
                )
                .unwrap();
            let snapshot = frames::idle(scene.as_mut(), ctx, (360., 240.)).unwrap();
            let label = snapshot
                .unique_node_by_automation_id("switch-label")
                .unwrap();
            let control = snapshot.unique_node_by_automation_id("toggle").unwrap();
            let targets = if from_label {
                std::slice::from_ref(&label.id)
            } else {
                &[]
            };
            assert_eq!(control.labelled_by, targets);
            assert_eq!(
                control.name.as_deref(),
                (!name.trim().is_empty()).then_some(name)
            );
            assert_eq!(scene.toggle.id(), original);
        }
    });
}
