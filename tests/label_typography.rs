//! Source typography belongs to the real Label host, including caller-owned descendants.
use gfx_ui_shadcn::{
    field::{FieldContext, FieldLabel, FieldLabelProps},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::{settled_semantic_snapshot, with_build_context},
        text::{Family, TextStyle, TextWeight},
        var::State,
    },
    label::{Label, LabelProps},
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};

#[component(hierarchy:root {label {label_child} field {field_child}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    label: Label,
    #[child]
    label_child: Text,
    #[child]
    field: FieldLabel,
    #[child]
    field_child: Text,
}
fn setup(ctx: &mut BuildContext) -> (Box<Scene>, Theme) {
    ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
    ctx.default_font = FONT_FAMILY;
    let theme = Theme::default();
    let mut scene = Scene::build(ctx).unwrap();
    scene
        .root
        .width(px(640.))
        .height(px(200.))
        .flex_direction(flex_column());
    ctx.provide_text_style(
        scene.id(),
        TextStyle {
            family: Some(FONT_FAMILY),
            font_size: Some(32.),
            line_height: Some(40.0.into()),
            weight: Some(TextWeight::NORMAL),
            ..Default::default()
        },
    )
    .unwrap();
    scene
        .label
        .configure(
            ctx,
            &theme,
            LabelProps {
                text: "Caption",
                ..Default::default()
            },
        )
        .unwrap();
    scene
        .field
        .configure(
            ctx,
            &theme,
            &FieldContext::default(),
            FieldLabelProps {
                text: "Field caption",
                ..Default::default()
            },
        )
        .unwrap();
    scene.label_child.text("Custom label content".to_owned());
    scene.field_child.text("Custom field content".to_owned());
    (scene, theme)
}
fn frame(scene: &mut Scene, ctx: &mut BuildContext) {
    settled_semantic_snapshot(scene, ctx, (640., 200.)).unwrap();
}
fn weight(text: &Text) -> u16 {
    text.get_buffer().lines[0].attrs_list().defaults().weight.0
}

#[test]
fn host_recipe_applies_to_scalar_and_arbitrary_native_text_descendants() {
    with_build_context(|ctx| {
        let (mut scene, _) = setup(ctx);
        frame(scene.as_mut(), ctx);
        for text in [&scene.label.text, &scene.label_child] {
            assert_eq!(text.get_font_size(), 14.);
            assert_eq!(text.get_line_height(), 14.);
            assert_eq!(weight(text), 500);
        }
        for text in [&scene.field.text, &scene.field_child] {
            assert_eq!(text.get_font_size(), 14.);
            assert_eq!(text.get_line_height(), 19.25);
            assert_eq!(weight(text), 500);
        }
    });
}

#[test]
fn authored_host_metrics_update_both_scalar_and_custom_children() {
    with_build_context(|ctx| {
        let (mut scene, _) = setup(ctx);
        let custom = State::new(TextStyle {
            font_size: Some(20.),
            line_height: Some(28.0.into()),
            weight: Some(TextWeight::BOLD),
            ..Default::default()
        });
        ctx.provide_text_style(scene.label.id(), &custom).unwrap();
        frame(scene.as_mut(), ctx);
        let ids = (scene.label.text.id(), scene.label_child.id());
        for text in [&scene.label.text, &scene.label_child] {
            assert_eq!(text.get_font_size(), 20.);
            assert_eq!(text.get_line_height(), 28.);
            assert_eq!(weight(text), 700);
        }
        custom.set(TextStyle {
            font_size: Some(18.),
            line_height: Some(24.0.into()),
            weight: Some(TextWeight::NORMAL),
            ..Default::default()
        });
        frame(scene.as_mut(), ctx);
        assert_eq!(ids, (scene.label.text.id(), scene.label_child.id()));
        for text in [&scene.label.text, &scene.label_child] {
            assert_eq!(text.get_font_size(), 18.);
            assert_eq!(text.get_line_height(), 24.);
            assert_eq!(weight(text), 400);
        }
    });
}

#[test]
fn outer_font_family_and_explicit_child_metrics_are_preserved() {
    with_build_context(|ctx| {
        let (mut scene, theme) = setup(ctx);
        ctx.provide_text_style(
            scene.id(),
            TextStyle {
                family: Some(Family::Monospace),
                ..Default::default()
            },
        )
        .unwrap();
        scene
            .label_child
            .font_size(18.)
            .line_height(27.)
            .weight(TextWeight::BOLD);
        scene
            .label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Updated caption",
                    ..Default::default()
                },
            )
            .unwrap();
        frame(scene.as_mut(), ctx);
        assert_eq!(scene.label_child.get_font_size(), 18.);
        assert_eq!(scene.label_child.get_line_height(), 27.);
        assert_eq!(weight(&scene.label_child), 700);
        for text in [
            &scene.label.text,
            &scene.label_child,
            &scene.field.text,
            &scene.field_child,
        ] {
            assert_eq!(
                format!(
                    "{:?}",
                    text.get_buffer().lines[0].attrs_list().defaults().family
                ),
                "Monospace",
                "A label must inherit its parent's font family"
            );
        }
    });
}

#[test]
fn late_dynamic_plain_text_receives_the_same_host_line_height() {
    with_build_context(|ctx| {
        let (mut scene, theme) = setup(ctx);
        scene
            .label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Caption",
                    has_custom_content: true,
                    ..Default::default()
                },
            )
            .unwrap();
        scene
            .field
            .configure(
                ctx,
                &theme,
                &FieldContext::default(),
                FieldLabelProps {
                    text: "Field caption",
                    has_custom_content: true,
                    ..Default::default()
                },
            )
            .unwrap();
        frame(scene.as_mut(), ctx);
        for (handle, name) in [
            (scene.label.content.handle(), "late-label"),
            (scene.field.content.handle(), "late-field"),
        ] {
            handle
                .push_with::<Text, _>(move |text, _| {
                    text.text("Late text".to_owned()).automation_id(name);
                    Ok(())
                })
                .unwrap();
        }
        let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (640., 200.)).unwrap();
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("late-label")
                .unwrap()
                .bounds
                .height,
            14.
        );
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("late-field")
                .unwrap()
                .bounds
                .height,
            19.25
        );
    });
}

#[test]
fn retired_label_reconfiguration_rejects_before_changing_its_live_metrics() {
    with_build_context(|ctx| {
        let (mut scene, theme) = setup(ctx);
        let label = scene.label.id();
        scene.label.text.font_size(22.);
        ctx.remove(label).unwrap();
        assert!(
            scene
                .label
                .configure(
                    ctx,
                    &theme,
                    LabelProps {
                        text: "Rejected",
                        ..Default::default()
                    }
                )
                .is_err()
        );
        assert_eq!(scene.label.text.get_font_size(), 22.);
    });
}

#[test]
fn custom_field_label_children_keep_the_source_eight_pixel_gap() {
    with_build_context(|ctx| {
        let (mut scene, theme) = setup(ctx);
        scene.field_child.visible(false);
        scene
            .field
            .configure(
                ctx,
                &theme,
                &FieldContext::default(),
                FieldLabelProps {
                    has_custom_content: true,
                    ..Default::default()
                },
            )
            .unwrap();
        for name in ["field-first", "field-second"] {
            scene
                .field
                .content
                .handle()
                .push_with::<Text, _>(move |text, _| {
                    text.text("Value".to_owned()).automation_id(name);
                    Ok(())
                })
                .unwrap();
        }
        let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (640., 200.)).unwrap();
        let first = snapshot
            .unique_node_by_automation_id("field-first")
            .unwrap()
            .bounds;
        let second = snapshot
            .unique_node_by_automation_id("field-second")
            .unwrap()
            .bounds;
        assert_eq!(second.x - first.x - first.width, 8.);
    });
}
