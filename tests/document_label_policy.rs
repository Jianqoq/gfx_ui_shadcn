//! The source Label's select-none class also governs its FieldLabel composition.
use gfx_ui_shadcn::{
    field::{FieldContext, FieldLabel, FieldLabelProps},
    gfx_ui::{
        build::Widget,
        elements::{Rect, Text, TextSelectionDocument, TextSelectionStyle, TextUserSelect},
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::{settled_semantic_snapshot, with_build_context},
    },
    label::{Label, LabelProps},
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};

#[component(hierarchy:root {before label field after})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    before: Text,
    #[child]
    label: Label,
    #[child]
    field: FieldLabel,
    #[child]
    after: Text,
}
impl Scene {
    fn configure(&mut self, ctx: &mut gfx_ui_shadcn::gfx_ui::build::BuildContext, theme: &Theme) {
        self.root
            .width(px(360.))
            .height(px(200.))
            .flex_direction(flex_column());
        self.before.text("Before".to_owned());
        self.after.text("After".to_owned());
        self.label
            .configure(
                ctx,
                theme,
                LabelProps {
                    text: "Plain label",
                    ..Default::default()
                },
            )
            .unwrap();
        self.field
            .configure(
                ctx,
                theme,
                &FieldContext::default(),
                FieldLabelProps {
                    text: "Field label",
                    ..Default::default()
                },
            )
            .unwrap();
    }
}

#[test]
fn default_label_and_field_label_text_do_not_join_the_document() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        ctx.default_font = FONT_FAMILY;
        let theme = Theme::default();
        let mut scene = Scene::build(ctx).unwrap();
        scene.configure(ctx, &theme);
        let document = TextSelectionDocument::new(ctx, scene.root.as_ref()).unwrap();
        settled_semantic_snapshot(scene.as_mut(), ctx, (360., 200.)).unwrap();
        document.selection().select_all().unwrap();
        assert_eq!(
            document.selection().selected_text().as_deref(),
            Some("Before\nAfter"),
            "The official Label's select-none recipe must also apply through FieldLabel"
        );
        assert!(!document.selection().contains_member(scene.label.text.id()));
        assert!(!document.selection().contains_member(scene.field.text.id()));
    });
}

#[test]
fn explicit_host_and_child_text_overrides_survive_label_reconfiguration() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        ctx.default_font = FONT_FAMILY;
        let theme = Theme::default();
        let mut scene = Scene::build(ctx).unwrap();
        scene.configure(ctx, &theme);
        let document = TextSelectionDocument::new(ctx, scene.root.as_ref()).unwrap();
        ctx.provide_text_selection_style(
            scene.label.text.id(),
            TextSelectionStyle {
                user_select: Some(TextUserSelect::Text),
                ..Default::default()
            },
        )
        .unwrap();
        ctx.provide_text_selection_style(
            scene.field.id(),
            TextSelectionStyle {
                user_select: Some(TextUserSelect::Text),
                ..Default::default()
            },
        )
        .unwrap();
        scene.configure(ctx, &theme);
        settled_semantic_snapshot(scene.as_mut(), ctx, (360., 200.)).unwrap();
        document.selection().select_all().unwrap();
        assert_eq!(
            document.selection().selected_text().as_deref(),
            Some("Before\nPlain label\nField label\nAfter")
        );

        ctx.provide_text_selection_style(scene.label.text.id(), TextSelectionStyle::default())
            .unwrap();
        ctx.provide_text_selection_style(
            scene.field.id(),
            TextSelectionStyle {
                user_select: Some(TextUserSelect::None),
                ..Default::default()
            },
        )
        .unwrap();
        settled_semantic_snapshot(scene.as_mut(), ctx, (360., 200.)).unwrap();
        document.selection().select_all().unwrap();
        assert_eq!(
            document.selection().selected_text().as_deref(),
            Some("Before\nAfter")
        );
    });
}

#[test]
fn native_label_declarations_match_all_source_programmatic_ranges() {
    use gfx_ui_shadcn::{style::Style, theme::Mode};
    use serde_json::Value;
    use sha2::{Digest, Sha256};

    let source: Value = serde_json::from_str(include_str!(
        "fixtures/document-label-selection-browser.json"
    ))
    .unwrap();
    for (path, bytes) in [
        (
            "upstream/base/label.tsx",
            include_bytes!("../upstream/base/label.tsx").as_slice(),
        ),
        (
            "upstream/base/field.tsx",
            include_bytes!("../upstream/base/field.tsx").as_slice(),
        ),
    ] {
        assert_eq!(
            source["sources"][path],
            format!("{:x}", Sha256::digest(bytes))
        );
    }
    let reports = source["reports"].as_array().unwrap();
    assert_eq!(reports.len(), 4);
    for report in reports {
        assert_eq!(report["cases"].as_array().unwrap().len(), 12);
        for case in report["cases"].as_array().unwrap() {
            with_build_context(|ctx| {
                ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
                ctx.default_font = FONT_FAMILY;
                let theme = Theme::new(
                    if report["mode"] == "dark" {
                        Mode::Dark
                    } else {
                        Mode::Light
                    },
                    if report["style"] == "vega" {
                        Style::Vega
                    } else {
                        Style::Nova
                    },
                );
                let mut scene = Scene::build(ctx).unwrap();
                scene.configure(ctx, &theme);
                let caption = case["text"].as_str().unwrap();
                let (host, child) = match case["host"].as_str().unwrap() {
                    "label" => {
                        scene.field.visible(false);
                        scene
                            .label
                            .configure(
                                ctx,
                                &theme,
                                LabelProps {
                                    text: caption,
                                    ..Default::default()
                                },
                            )
                            .unwrap();
                        (scene.label.id(), scene.label.text.id())
                    }
                    "field-label" => {
                        scene.label.visible(false);
                        scene
                            .field
                            .configure(
                                ctx,
                                &theme,
                                &FieldContext::default(),
                                FieldLabelProps {
                                    text: caption,
                                    ..Default::default()
                                },
                            )
                            .unwrap();
                        (scene.field.id(), scene.field.text.id())
                    }
                    host => panic!("Unknown source host {host}"),
                };
                let document = TextSelectionDocument::new(ctx, scene.root.as_ref()).unwrap();
                for (key, owner) in [
                    ("ancestor", scene.root.id()),
                    ("host", host),
                    ("child", child),
                ] {
                    if let Some(value) = case["request"][key].as_str() {
                        let user_select = match value {
                            "text" => TextUserSelect::Text,
                            "none" => TextUserSelect::None,
                            value => panic!("Unknown source declaration {value}"),
                        };
                        ctx.provide_text_selection_style(
                            owner,
                            TextSelectionStyle {
                                user_select: Some(user_select),
                                ..Default::default()
                            },
                        )
                        .unwrap();
                    }
                }
                settled_semantic_snapshot(scene.as_mut(), ctx, (360., 200.)).unwrap();
                document.selection().select_all().unwrap();
                // Programmatic membership is distinct from associated-label pointer/focus behavior.
                let selected = case["programmatic"].as_str().unwrap();
                let expected = if selected.is_empty() {
                    "Before\nAfter".to_owned()
                } else {
                    format!("Before\n{selected}\nAfter")
                };
                assert_eq!(
                    document.selection().selected_text().as_deref(),
                    Some(expected.as_str()),
                    "{} / {} / {} / {}",
                    report["style"],
                    report["mode"],
                    case["host"],
                    case["request"]["id"]
                );
                assert_eq!(
                    document.selection().contains_member(child),
                    !selected.is_empty()
                );
            });
        }
    }
}
