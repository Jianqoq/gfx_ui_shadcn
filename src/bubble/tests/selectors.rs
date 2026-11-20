//! Browser-derived coverage for selector inputs on authored native roots.
use crate::{
    bubble::{Bubble, BubbleContent, BubbleContentRender, BubbleProps, BubbleVariant},
    data::{Attributes, Reading},
    theme::Theme,
};
use gfx_ui::{
    build::Widget,
    macros::component,
    testing::{settled_semantic_snapshot, with_build_context},
    var::{State, StateCell},
};

#[component(hierarchy:host {bubble {content {label}}})]
struct SelectorHost {
    #[child]
    host: gfx_ui::elements::Rect,
    #[child]
    bubble: crate::data::DataAttributes<Bubble>,
    #[child]
    content: BubbleContent,
    #[child]
    label: gfx_ui::elements::Text,
}

#[test]
fn effective_ghost_attribute_controls_width_independently_of_the_variant_recipe() {
    use gfx_ui::{layout::StyleExt, prelude::*};
    use sha2::{Digest, Sha256};

    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/bubble-source-selectors-browser.json"
    ))
    .unwrap();
    let project = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (file, digest) in oracle["sources"].as_object().unwrap() {
        let native = Sha256::digest(std::fs::read(project.join(file)).unwrap());
        assert_eq!(format!("{native:x}"), digest.as_str().unwrap(), "{file}");
    }

    for profile in oracle["profiles"].as_array().unwrap() {
        with_build_context(|ctx| {
            let style = if profile["style"] == "nova" {
                crate::style::Style::Nova
            } else {
                crate::style::Style::Vega
            };
            let mode = if profile["mode"] == "dark" {
                crate::theme::Mode::Dark
            } else {
                crate::theme::Mode::Light
            };
            let theme = Theme::new(mode, style);
            let mut scene = SelectorHost::build(ctx).unwrap();
            let variant = StateCell::new(BubbleVariant::Outline);
            let attrs = State::new(Attributes::default());
            let id = scene.bubble.id();
            let content_id = scene.content.id();
            scene
                .host
                .width(px(320.0))
                .flex_direction(flex_column())
                .align_items(align_start());
            scene
                .bubble
                .root
                .configure(
                    ctx,
                    BubbleProps {
                        variant_source: Some(&variant),
                        ..Default::default()
                    },
                )
                .unwrap();
            scene.bubble.configure(ctx, &attrs).unwrap();
            scene.content.configure(ctx, &theme).unwrap();
            scene.content.width(px(500.0)).height(px(36.0));
            scene.label.text("Custom content".to_owned());

            let reads = Reading::new(ctx, std::rc::Weak::new());
            for (case, authored_variant, data_attrs) in [
                ("outline", BubbleVariant::Outline, Attributes::default()),
                (
                    "ghost-data-only",
                    BubbleVariant::Outline,
                    Attributes::default().with("variant", "ghost"),
                ),
                (
                    "ghost-prop-only",
                    BubbleVariant::Ghost,
                    Attributes::default().with("variant", "outline"),
                ),
                (
                    "ghost-data-removed",
                    BubbleVariant::Ghost,
                    Attributes::default().without("variant"),
                ),
                ("ghost", BubbleVariant::Ghost, Attributes::default()),
                (
                    "caller-align",
                    BubbleVariant::Outline,
                    Attributes::default().with("align", "end"),
                ),
                ("outline", BubbleVariant::Outline, Attributes::default()),
            ] {
                variant.set(authored_variant);
                attrs.set(data_attrs);
                scene
                    .content
                    .width(px(if case == "caller-align" { 140.0 } else { 500.0 }));
                settled_semantic_snapshot(scene.as_mut(), ctx, (400.0, 220.0)).unwrap();
                assert_eq!([scene.bubble.id(), scene.content.id()], [id, content_id]);
                let expected = profile["cases"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|row| row["id"] == case)
                    .unwrap();
                assert_eq!(
                    reads.read(ctx, id, "variant", str::to_owned).as_deref(),
                    expected["variant"].as_str(),
                    "{case}"
                );
                let layout = ctx.tree.layout(id).unwrap();
                assert_eq!(
                    f64::from(layout.size.width),
                    expected["width"].as_f64().unwrap(),
                    "{style:?} {mode:?} {case} width"
                );
                assert_eq!(
                    f64::from(layout.location.x),
                    expected["x"].as_f64().unwrap(),
                    "{style:?} {mode:?} {case} x"
                );
                assert_eq!(
                    scene
                        .content
                        .part
                        .as_ref()
                        .unwrap()
                        .facts()
                        .get_val()
                        .variant,
                    Some(authored_variant),
                    "{case} recipe"
                );
                let content = ctx.tree.layout(content_id).unwrap();
                let expected_padding = if authored_variant == BubbleVariant::Ghost {
                    (0.0, 0.0)
                } else {
                    (12.0, 8.0)
                };
                assert_eq!(
                    (content.padding.left, content.padding.top),
                    expected_padding,
                    "{case}"
                );
            }
        });
    }
}

#[component(hierarchy:root {content})]
struct RenderAttributesHost {
    #[child]
    root: Bubble,
    #[child]
    content: BubbleContentRender<crate::dialog::DialogButton>,
}

#[test]
fn rendered_bubble_attributes_override_only_declared_keys_and_keep_the_native_button() {
    use crate::{
        bubble::BubbleContentRenderProps,
        button::ButtonEvents,
        data::SourceElement,
        dialog::{DialogAction, DialogActionState, DialogButtonProps},
    };
    use gfx_ui::semantics::SemanticRole;

    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/bubble-source-selectors-browser.json"
    ))
    .unwrap();
    for profile in oracle["profiles"].as_array().unwrap() {
        with_build_context(|ctx| {
            let style = if profile["style"] == "nova" {
                crate::style::Style::Nova
            } else {
                crate::style::Style::Vega
            };
            let mode = if profile["mode"] == "dark" {
                crate::theme::Mode::Dark
            } else {
                crate::theme::Mode::Light
            };
            let theme = Theme::new(mode, style);
            let mut host = RenderAttributesHost::build(ctx).unwrap();
            host.root
                .configure(
                    ctx,
                    BubbleProps {
                        variant: BubbleVariant::Outline,
                        ..Default::default()
                    },
                )
                .unwrap();
            host.content
                .root
                .configure_action(
                    ctx,
                    &theme,
                    DialogButtonProps {
                        label: "Custom content",
                        ..Default::default()
                    },
                    DialogActionState {
                        disabled: &StateCell::new(false),
                        expanded: None,
                        has_popup: false,
                    },
                    ButtonEvents::default(),
                )
                .unwrap();
            host.content.automation_id("rendered");
            let id = host.content.id();
            let caller = State::new(Attributes::default());
            let rendered = State::new(Attributes::default());
            host.content
                .configure_render_with(
                    ctx,
                    &theme,
                    BubbleContentRenderProps {
                        element: SourceElement::Button,
                        attributes: Some(&caller),
                        render_attributes: Some(&rendered),
                    },
                )
                .unwrap();
            let data = Reading::new(ctx, std::rc::Weak::new());
            for (case, outer_slot, inner) in [
                ("render-default-slot", None, Attributes::default()),
                (
                    "render-content-slot",
                    None,
                    Attributes::default().with("slot", "rendered"),
                ),
                (
                    "both-content-slots",
                    Some("caller"),
                    Attributes::default().with("slot", "rendered"),
                ),
                (
                    "render-slot-removed",
                    Some("caller"),
                    Attributes::default().without("slot"),
                ),
                ("render-default-slot", None, Attributes::default()),
            ] {
                let mut outer = Attributes::default().with("note", "caller-note");
                if let Some(slot) = outer_slot {
                    outer = outer.with("slot", slot);
                }
                caller.set(outer);
                rendered.set(inner);

                let snap = settled_semantic_snapshot(host.as_mut(), ctx, (360.0, 180.0)).unwrap();
                let node = snap.unique_node_by_automation_id("rendered").unwrap();
                assert_eq!(node.role, SemanticRole::Button);
                assert!(node.invokable, "{case}");
                assert_eq!(host.content.id(), id, "{case}");
                let browser = profile["cases"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|row| row["id"] == case)
                    .unwrap();
                let slot = browser["slot"].as_str();
                assert_eq!(
                    data.read(ctx, id, "slot", str::to_owned).as_deref(),
                    slot,
                    "{case}"
                );
                assert_eq!(
                    data.read(ctx, id, "note", str::to_owned).as_deref(),
                    browser["note"].as_str(),
                    "{case}"
                );
                assert_eq!(
                    host.content
                        .part
                        .as_ref()
                        .unwrap()
                        .facts()
                        .get_val()
                        .variant,
                    (slot == Some("bubble-content")).then_some(BubbleVariant::Outline),
                    "{case}"
                );
                let layout = ctx.tree.layout(id).unwrap();
                assert_eq!(
                    (layout.padding.top, layout.padding.left),
                    (8.0, 12.0),
                    "{case}"
                );
            }

            host.content
                .configure_render(ctx, &theme, SourceElement::Button)
                .unwrap();
            rendered.set(Attributes::default().with("slot", "stale"));
            caller.set(Attributes::default().with("note", "stale"));
            settled_semantic_snapshot(host.as_mut(), ctx, (360.0, 180.0)).unwrap();
            assert!(data.matches(ctx, id, "slot", "bubble-content"));
            assert_eq!(data.read(ctx, id, "note", str::to_owned), None);
        });
    }
}
