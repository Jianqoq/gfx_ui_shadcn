use super::*;
use crate::{
    button::{Button, ButtonProps},
    data::Reading,
    style::Style,
    theme::{FONT_INTER, Mode},
};
use gfx_ui::{
    elements::Rect,
    motion::MotionPolicy,
    prelude::*,
    semantics::SemanticRole,
    testing::{settled_semantic_snapshot, with_build_context},
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{path::Path, rc::Weak};

#[test]
fn ordinary_breadcrumb_link_publishes_its_actual_anchor_and_slot() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut link = BreadcrumbLink::build(ctx).unwrap();
        link.configure(ctx, &theme, Default::default(), Default::default())
            .unwrap();
        let reading = Reading::new(ctx, Weak::new());
        assert!(reading.element(ctx, link.id()) == Some(SourceElement::Link));
        assert!(reading.matches(ctx, link.id(), "slot", "breadcrumb-link"));
    });
}

#[component(hierarchy:root {anchor button passive})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    anchor: BreadcrumbLink,
    #[child]
    button: BreadcrumbLink<Button>,
    #[child]
    passive: BreadcrumbLink<Rect>,
}

#[test]
fn authored_breadcrumb_roots_keep_native_semantics_and_live_browser_attribute_precedence() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/breadcrumb-render-roots-browser.json"
    ))
    .unwrap();
    for (path, hash) in fixture["sources"].as_object().unwrap() {
        let source = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(source)),
            hash.as_str().unwrap()
        );
    }

    for profile in fixture["profiles"].as_array().unwrap() {
        with_build_context(|ctx| compare(ctx, profile));
    }
}

fn compare(ctx: &mut BuildContext, profile: &Value) {
    ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
    let style = if profile["style"] == "vega" {
        Style::Vega
    } else {
        Style::Nova
    };
    let mode = if profile["mode"] == "dark" {
        Mode::Dark
    } else {
        Mode::Light
    };
    let theme = Theme::new(mode, style);
    theme.motion.set(MotionPolicy::Instant);
    let mut scene = Scene::build(ctx).unwrap();
    let root = &mut scene.root;
    root.width(px(130.0)).height(px(36.0));
    ctx.provide_text_style(
        root.id(),
        TextStyle {
            color: Some(Brush::Solid(Color::rgb(180, 35, 24))),
            ..Default::default()
        },
    )
    .unwrap();
    scene
        .anchor
        .configure(
            ctx,
            &theme,
            BreadcrumbLinkProps {
                label: "Open link",
                href: Some("#destination"),
                ..Default::default()
            },
            BreadcrumbLinkEvents::new(|_, _| Ok(())),
        )
        .unwrap();
    scene.anchor.automation_id("anchor");
    scene
        .button
        .root
        .configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Open button",
                ..Default::default()
            },
            Default::default(),
        )
        .unwrap();
    scene.button.root.automation_id("button");
    scene.passive.root.automation_id("span");
    let make_render = |tone: Option<&str>| {
        let root = Attributes::default().with("slot", "rendered");
        match tone {
            Some(tone) => root.with("tone", tone),
            None => root.without("tone"),
        }
    };
    let caller = State::new(
        Attributes::default()
            .with("slot", "caller")
            .with("tone", "caller")
            .with("kept", "base"),
    );
    let render = State::new(make_render(Some("rendered")));
    let passive = State::new(Attributes::default().with("tone", "passive"));
    scene
        .button
        .configure_render(
            ctx,
            &theme,
            BreadcrumbLinkRenderProps {
                attributes: Some(&caller),
                render_attributes: Some(&render),
                ..Default::default()
            },
        )
        .unwrap();
    scene
        .passive
        .configure_render(
            ctx,
            &theme,
            BreadcrumbLinkRenderProps {
                element: Some(SourceElement::Other),
                render_attributes: Some(&passive),
                ..Default::default()
            },
        )
        .unwrap();

    let ids = [scene.anchor.id(), scene.button.id(), scene.passive.id()];
    assert_eq!(
        ids,
        [
            scene.anchor.root.id(),
            scene.button.root.id(),
            scene.passive.root.id()
        ]
    );
    let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (130.0, 36.0)).unwrap();
    let reading = Reading::new(ctx, Weak::new());
    for (id, row) in ids.into_iter().zip(profile["idle"].as_array().unwrap()) {
        let (source, role) = match row["tag"].as_str().unwrap() {
            "a" => (SourceElement::Link, Some(SemanticRole::Link)),
            "button" => (SourceElement::Button, Some(SemanticRole::Button)),
            "span" => (SourceElement::Other, None),
            tag => panic!("unsupported source tag {tag}"),
        };
        assert!(reading.element(ctx, id) == Some(source));
        for key in ["slot", "tone", "kept"] {
            assert_eq!(reading.value(ctx, id, key).as_deref(), row[key].as_str());
        }
        let semantic = snapshot.unique_node_by_automation_id(row["id"].as_str().unwrap());
        if let Some(role) = role {
            let semantic = semantic.unwrap();
            assert_eq!(semantic.role, role);
            assert!(semantic.focusable && semantic.invokable);
        } else {
            assert!(semantic.is_none_or(|node| !node.focusable && !node.invokable));
        }
    }
    for tone in [Some("updated"), None, Some("rendered")] {
        render.set(make_render(tone));
        let index = match tone {
            Some("updated") => 0,
            None => 1,
            _ => 2,
        };
        assert_eq!(
            reading.value(ctx, ids[1], "tone").as_deref(),
            profile["tones"][index].as_str()
        );
        assert!(reading.matches(ctx, ids[1], "kept", "base"));
    }
    render.set(Attributes::default());
    assert!(reading.matches(ctx, ids[1], "slot", "caller"));
    assert!(reading.matches(ctx, ids[1], "tone", "caller"));

    // Caller-authored color has higher priority than the breadcrumb's inherited color default.
    let authored = Color::rgb(33, 94, 128);
    ctx.provide_text_style(
        ids[1],
        TextStyle {
            color: Some(Brush::Solid(authored)),
            ..Default::default()
        },
    )
    .unwrap();
    let color = ctx
        .text_color_reader(ids[1], gfx_ui::text::TextColorScope::SelfAndAncestors)
        .unwrap();
    color.prepare(ctx).unwrap();
    assert_eq!(*color.source().get_ref(), Some(Brush::Solid(authored)));
}

#[test]
fn a_retired_or_foreign_render_root_cannot_rebind_its_attributes() {
    let mut retained = None;
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut link = BreadcrumbLink::<Rect>::build(ctx).unwrap();
        link.configure_render(ctx, &theme, Default::default())
            .unwrap();
        ctx.remove(link.id()).unwrap();
        assert!(
            link.configure_render(ctx, &theme, Default::default())
                .is_err()
        );
        retained = Some(link);
    });
    with_build_context(|ctx| {
        assert!(
            retained
                .unwrap()
                .configure_render(ctx, &Theme::default(), Default::default())
                .is_err()
        );
    });
}

#[test]
fn replacing_the_authored_event_group_restores_one_breadcrumb_hover_observer() {
    use gfx_ui::testing::pointer_handler_counts;
    with_build_context(|ctx| {
        let mut link = BreadcrumbLink::<Rect>::build(ctx).unwrap();
        let theme = Theme::default();
        let id = link.id();
        let counts = |ctx: &BuildContext| {
            let counts = pointer_handler_counts(ctx, id);
            (counts.hovered, counts.hovered_out)
        };
        link.root.on_hovered(ctx, |_| Ok(()));
        link.root.on_hovered_out(ctx, |_| Ok(()));
        link.configure_render(ctx, &theme, Default::default())
            .unwrap();
        assert_eq!(counts(ctx), (2, 2));
        link.configure_render(ctx, &theme, Default::default())
            .unwrap();
        assert_eq!(counts(ctx), (2, 2));

        link.root.drop_events(ctx).unwrap();
        link.root.on_hovered(ctx, |_| Ok(()));
        link.root.on_hovered_out(ctx, |_| Ok(()));
        assert_eq!(counts(ctx), (1, 1));
        settled_semantic_snapshot(link.as_mut(), ctx, (100.0, 36.0)).unwrap();
        assert_eq!(counts(ctx), (2, 2));
        settled_semantic_snapshot(link.as_mut(), ctx, (100.0, 36.0)).unwrap();
        assert_eq!(counts(ctx), (2, 2));
    });
}

#[test]
fn render_recipe_reconfiguration_preserves_metrics_and_hover_on_the_same_root() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
        let mut link = BreadcrumbLink::<gfx_ui::elements::Rect>::build(ctx).unwrap();
        link.configure_render(ctx, &theme, Default::default())
            .unwrap();

        let reading = ctx
            .text_style_reader(link.id(), gfx_ui::text::TextStyleScope::SelfAndAncestors)
            .unwrap();
        let hover = link.hover.as_ref().unwrap().hovered.clone();
        let first = Color::rgb(180, 35, 24);
        let second = Color::rgb(23, 120, 53);
        let recipe = |font_size, color| TextStyle {
            font_size: Some(font_size),
            color: Some(Brush::Solid(color)),
            ..Default::default()
        };
        ctx.provide_default_text_style(link.id(), recipe(14.0, first))
            .unwrap();
        link.prepare(ctx).unwrap();
        reading.prepare(ctx).unwrap();
        assert_eq!(*reading.source().get_ref(), recipe(14.0, first));

        hover.set(true);
        ctx.provide_default_text_style(link.id(), recipe(18.0, second))
            .unwrap();
        link.prepare(ctx).unwrap();
        reading.prepare(ctx).unwrap();
        assert_eq!(
            *reading.source().get_ref(),
            recipe(18.0, theme.tokens.get_val().foreground)
        );
        hover.set(false);
        link.prepare(ctx).unwrap();
        reading.prepare(ctx).unwrap();
        assert_eq!(*reading.source().get_ref(), recipe(18.0, second));
    });
}
