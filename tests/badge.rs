//! Public native Badge behavior compared with the pinned installed recipe.
#[path = "../examples/support/badge_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    badge::{Badge, BadgeProps, BadgeRender, BadgeRenderProps, BadgeVisualState, badge_variants},
    data::DataAttributes,
    gfx_ui::{
        Color,
        build::Widget,
        elements::{DynChildren, Rect, Svg},
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::{settled_semantic_snapshot, with_build_context},
    },
    style::Style,
    theme::{FONT_INTER, Mode, Theme, Tokens},
};

use fixture::ICON;
use serde_json::Value;

#[component(hierarchy:column { badge })]
struct Column {
    #[child]
    column: Rect,
    #[child]
    badge: Badge,
}

#[test]
fn label_badge_fits_its_content_in_a_stretching_column() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = Column::build(ctx).unwrap();
        scene.column.width(px(280.0)).flex_direction(flex_column());
        scene
            .badge
            .configure(
                &Theme::default(),
                BadgeProps {
                    label: "Verified",
                    icon: Some(ICON),
                    ..Default::default()
                },
            )
            .unwrap();
        settled_semantic_snapshot(scene.as_mut(), ctx, (320.0, 100.0)).unwrap();
        let layout = ctx.tree.layout(scene.badge.id()).unwrap();
        assert!(
            layout.size.width < 100.0,
            "stretched to {}px",
            layout.size.width
        );
        assert_eq!(layout.size.height, 20.0);
        assert_eq!((layout.padding.left, layout.padding.right), (6.0, 8.0));
        assert_eq!(ctx.tree.size(scene.badge.icon.id()).unwrap(), (12.0, 12.0));

        let before = ctx.tree.size(scene.badge.id()).unwrap();
        assert!(
            scene
                .badge
                .configure(
                    &Theme::default(),
                    BadgeProps {
                        label: "This label must never replace the original",
                        icon: Some("<svg invalid"),
                        ..Default::default()
                    }
                )
                .is_err()
        );
        settled_semantic_snapshot(scene.as_mut(), ctx, (320.0, 100.0)).unwrap();
        assert_eq!(ctx.tree.size(scene.badge.id()).unwrap(), before);

        ctx.remove(scene.badge.id()).unwrap();
        assert!(
            scene
                .badge
                .configure(&Theme::default(), BadgeProps::default())
                .is_err()
        );
    });
}

#[test]
fn retained_badge_matches_literal_text_and_icon_placement_in_the_browser() {
    use gfx_ui_shadcn::gfx_ui::motion::MotionPolicy;

    for report in oracle()["reports"].as_array().unwrap() {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let theme = Theme::new(mode(report), style(report));
            theme.motion.set(MotionPolicy::Instant);
            let mut scene = Column::build(ctx).unwrap();
            scene.column.width(px(280.0)).flex_direction(flex_column());
            scene.badge.label.automation_id("literal-label");
            let owner = scene.badge.id();
            let label = scene.badge.label.id();
            let icon = scene.badge.icon.id();

            for case in fixture::literal_cases()
                .into_iter()
                .filter(|case| !case.composed)
            {
                let id = case.id.as_str();
                let expected = report["literals"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|entry| entry["id"] == id)
                    .unwrap();
                scene
                    .badge
                    .configure(
                        &theme,
                        BadgeProps {
                            label: &case.label,
                            icon: case.icon.then_some(ICON),
                            ..Default::default()
                        },
                    )
                    .unwrap();
                let view = frames::idle(scene.as_mut(), ctx, (320.0, 100.0)).unwrap();
                let size = ctx.tree.size(owner).unwrap();
                let width = expected["box"]["width"].as_f64().unwrap();
                assert!(
                    (f64::from(size.0) - width).abs() < 0.06,
                    "{id}: native width {} vs browser {width}",
                    size.0
                );
                assert_eq!(size.1, 20.0);
                let text = expected["text"].as_str().unwrap();
                let label_node = view.unique_node_by_automation_id("literal-label");
                if text.is_empty() {
                    assert!(label_node.is_none_or(|node| !node.visible), "{id}");
                } else {
                    let buffer = scene.badge.label.get_buffer();
                    assert_eq!(buffer.lines.len(), 1, "{id}");
                    assert_eq!(buffer.lines[0].text(), text, "{id}");
                    assert!(label_node.unwrap().visible, "{id}");
                }
                if let Some(browser_icon) = expected["icon"].as_object() {
                    let local = ctx.tree.layout(icon).unwrap();
                    let left = browser_icon["x"].as_f64().unwrap()
                        - expected["box"]["x"].as_f64().unwrap();
                    assert!((f64::from(local.location.x) - left).abs() < 0.06, "{id}");
                    assert_eq!(ctx.tree.size(icon).unwrap(), (12.0, 12.0), "{id}");
                } else {
                    assert_eq!(ctx.tree.size(icon).unwrap(), (0.0, 0.0), "{id}");
                }
                assert_eq!(
                    (
                        scene.badge.id(),
                        scene.badge.label.id(),
                        scene.badge.icon.id()
                    ),
                    (owner, label, icon)
                );
            }
        });
    }
}

#[test]
fn badge_render_reconfiguration_retires_inputs_without_replacing_its_host() {
    use gfx_ui_shadcn::gfx_ui::{semantics::SemanticRole, var::StateCell};

    with_build_context(|ctx| {
        let mut badge = BadgeRender::<Rect>::build(ctx).unwrap();
        badge
            .root
            .automation_id("authored-button")
            .semantic_role(SemanticRole::Button);
        badge.root.interaction_handle().set_focus_target(true);
        badge.root.on_activated(ctx, |_| Ok(()));
        let theme = Theme::default();
        let old = StateCell::new(true);
        let new = StateCell::new(false);
        let id = badge.root.id();
        assert_eq!(badge.id(), id);

        let props = |invalid| BadgeRenderProps {
            invalid: Some(invalid),
            ..Default::default()
        };
        badge.configure(ctx, &theme, props(&old)).unwrap();
        let first = frames::idle(badge.as_mut(), ctx, (100.0, 40.0)).unwrap();
        assert_eq!(
            first
                .unique_node_by_automation_id("authored-button")
                .unwrap()
                .invalid,
            Some(true)
        );
        with_build_context(|foreign| {
            assert!(badge.configure(foreign, &theme, props(&new)).is_err());
        });
        badge.configure(ctx, &theme, props(&new)).unwrap();
        old.set(false);
        old.set(true);
        let second = frames::idle(badge.as_mut(), ctx, (100.0, 40.0)).unwrap();
        let node = second
            .unique_node_by_automation_id("authored-button")
            .unwrap();
        let initial_owner = first
            .unique_node_by_automation_id("authored-button")
            .unwrap();
        assert_eq!(node.id, initial_owner.id);
        assert_eq!(node.role, SemanticRole::Button);
        assert!(node.focusable && node.invokable);
        assert_eq!(node.invalid, Some(false));
        new.set(true);
        let third = frames::idle(badge.as_mut(), ctx, (100.0, 40.0)).unwrap();
        assert_eq!(
            third
                .unique_node_by_automation_id("authored-button")
                .unwrap()
                .invalid,
            Some(true)
        );
    });
}

#[component(hierarchy:root {badge {direct wrapper {nested}} outside})]
struct SvgComposition {
    #[child]
    root: Rect,
    #[child]
    badge: BadgeRender<Rect>,
    #[child]
    direct: DataAttributes<Svg>,
    #[child]
    wrapper: Rect,
    #[child]
    nested: Svg,
    #[child]
    outside: Svg,
}

#[test]
fn direct_authored_svg_uses_badge_geometry_and_hit_policy() {
    use gfx_ui_shadcn::gfx_ui::{hit_test::result::BoxHitTestResult, interaction::PointerEvents};

    with_build_context(|ctx| {
        let mut scene = SvgComposition::build(ctx).unwrap();
        scene
            .root
            .width(px(160.0))
            .height(px(40.0))
            .align_items(align_start());
        scene
            .badge
            .configure(ctx, &Theme::default(), BadgeRenderProps::default())
            .unwrap();
        for icon in [
            scene.direct.root.as_mut(),
            scene.nested.as_mut(),
            scene.outside.as_mut(),
        ] {
            icon.width(px(24.0)).height(px(16.0));
            icon.data(ICON).unwrap();
        }
        scene.nested.set_pointer_events(PointerEvents::Auto);
        settled_semantic_snapshot(scene.as_mut(), ctx, (160.0, 40.0)).unwrap();
        assert_eq!(ctx.tree.size(scene.direct.id()).unwrap(), (12.0, 12.0));
        assert_eq!(ctx.tree.size(scene.nested.id()).unwrap(), (24.0, 16.0));
        assert_eq!(ctx.tree.size(scene.outside.id()).unwrap(), (24.0, 16.0));

        let target_at_svg_center =
            |ctx: &gfx_ui_shadcn::gfx_ui::build::BuildContext, scene: &SvgComposition, id| {
                let mut position = (6.0, 6.0);
                for node in ctx.tree.node(id).unwrap().ancestors() {
                    let location = node.layout().location;
                    position.0 += location.x;
                    position.1 += location.y;
                }
                let mut hit = BoxHitTestResult::new();
                scene.hit_test(&mut hit, position, None).unwrap();
                hit.entries().first().unwrap().target
            };
        let direct = scene.direct.id();
        assert_eq!(
            target_at_svg_center(ctx, scene.as_ref(), direct),
            scene.badge.id()
        );
        let nested = scene.nested.id();
        assert_eq!(target_at_svg_center(ctx, scene.as_ref(), nested), nested);

        scene.direct.root.set_pointer_events(PointerEvents::Auto);
        settled_semantic_snapshot(scene.as_mut(), ctx, (160.0, 40.0)).unwrap();
        assert_eq!(target_at_svg_center(ctx, scene.as_ref(), direct), direct);
    });
}

fn oracle() -> Value {
    serde_json::from_str(include_str!("fixtures/badge-browser.json")).unwrap()
}

fn mode(report: &Value) -> Mode {
    if report["mode"] == "dark" {
        Mode::Dark
    } else {
        Mode::Light
    }
}

fn style(report: &Value) -> Style {
    if report["style"] == "vega" {
        Style::Vega
    } else {
        Style::Nova
    }
}

fn assert_rgba(id: &str, property: &str, color: Color, expected: &Value) {
    for (index, actual) in [color.r, color.g, color.b, color.a].into_iter().enumerate() {
        let target = expected[index].as_u64().unwrap() as u8;
        assert!(
            actual.abs_diff(target) <= 4,
            "{id}/{property}[{index}]: native {actual}, browser {target}"
        );
    }
}

#[test]
fn badge_variant_recipes_match_browser_hover_invalid_and_focus_colors() {
    for report in oracle()["reports"].as_array().unwrap() {
        let tokens = Tokens::neutral(mode(report));
        let rows = ["initial", "hover", "focus"]
            .into_iter()
            .flat_map(|phase| report[phase].as_array().unwrap().iter())
            .chain(std::iter::once(&report["live"]));
        for row in rows.filter(|row| row["slot"] == "badge") {
            let id = row["id"].as_str().unwrap();
            let variant = fixture::VARIANTS
                .into_iter()
                .find(|(name, _)| row["variant"] == *name)
                .unwrap()
                .1;
            let recipe = badge_variants(variant);
            let state = BadgeVisualState {
                anchor: row["tag"] == "a",
                hovered: row["hovered"].as_bool().unwrap(),
                focus_visible: row["focusVisible"].as_bool().unwrap(),
                invalid: row["invalid"].as_bool().unwrap(),
            };
            let inherited = if id == "inherited" {
                Color::rgb(49, 92, 145)
            } else {
                tokens.foreground
            };
            let colors = recipe.colors(tokens, inherited, state);
            for (property, color) in [
                ("background", colors.background),
                ("foreground", colors.foreground),
                ("border", colors.border),
                ("ring", colors.ring),
            ] {
                assert_rgba(id, property, color, &row["rgba"][property]);
            }
            assert_eq!(
                recipe.underline(state.hovered),
                row["decoration"] == "underline",
                "{id}"
            );
            assert_eq!(row["variant"], recipe.data_variant());
            let mut radius_tokens = tokens;
            if row == &report["live"] {
                radius_tokens.radius = 3.0;
            }
            let radius: f32 = row["radius"]
                .as_str()
                .unwrap()
                .strip_suffix("px")
                .unwrap()
                .parse()
                .unwrap();
            assert!(
                (recipe.radius(radius_tokens) - radius).abs() < 0.01,
                "{id} radius"
            );
        }
    }
}

#[test]
fn badge_render_geometry_and_semantics_match_the_installed_reference() {
    use gfx_ui_shadcn::gfx_ui::{motion::MotionPolicy, semantics::SemanticRole};
    for report in oracle()["reports"].as_array().unwrap() {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let theme = Theme::new(mode(report), style(report));
            theme.motion.set(MotionPolicy::Instant);
            let mut root = DynChildren::build(ctx).unwrap();
            let state = fixture::SceneState::new(&theme);
            fixture::populate(root.as_mut(), ctx, &theme, &state).unwrap();
            let initial = frames::idle(root.as_mut(), ctx, (860.0, 360.0)).unwrap();
            for expected in report["initial"].as_array().unwrap() {
                let id = expected["id"].as_str().unwrap();
                let node = initial.unique_node_by_automation_id(id);
                if expected["box"]["width"] == 0.0 && expected["box"]["height"] == 0.0 {
                    assert!(node.is_none_or(|node| !node.visible), "{id}");
                    continue;
                }
                let node = node.unwrap_or_else(|| panic!("missing visible Badge part {id}"));
                let bounds = node.bounds;
                for (key, actual) in [
                    ("x", bounds.x),
                    ("y", bounds.y),
                    ("width", bounds.width),
                    ("height", bounds.height),
                ] {
                    let target = expected["box"][key].as_f64().unwrap();
                    assert!(
                        (f64::from(actual) - target).abs() < 0.08,
                        "{}/{}/{id}/{key}: native {actual}, browser {target}",
                        report["style"],
                        report["mode"]
                    );
                }
                if expected["slot"] != "badge" {
                    continue;
                }
                assert!(node.clips_children, "{id} lost its rounded clip");
                let focusable = id.starts_with("link-") || matches!(id, "custom" | "invalid");
                assert_eq!(node.focusable, focusable, "{id}");
                if id.starts_with("link-") {
                    assert_eq!(node.role, SemanticRole::Link);
                    assert!(node.invokable && node.url.is_some());
                }
                assert_eq!(
                    node.invalid,
                    Some(expected["invalid"].as_bool().unwrap()),
                    "{id}"
                );
            }
            state.switch_live();
            let updated = frames::idle(root.as_mut(), ctx, (860.0, 360.0)).unwrap();
            let prior = initial.unique_node_by_automation_id("live").unwrap();
            let next = updated.unique_node_by_automation_id("live").unwrap();
            assert_eq!(prior.id, next.id);
            assert_eq!(next.invalid, Some(false));
            assert!(
                (f64::from(next.bounds.width) - report["live"]["box"]["width"].as_f64().unwrap())
                    .abs()
                    < 0.03
            );
        });
    }
}

#[test]
fn badge_text_is_read_as_text_without_adding_focus_or_invocation_targets() {
    use gfx_ui_shadcn::gfx_ui::semantics::SemanticRole;

    for (style, mode) in [
        (Style::Nova, Mode::Light),
        (Style::Nova, Mode::Dark),
        (Style::Vega, Mode::Light),
        (Style::Vega, Mode::Dark),
    ] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let theme = Theme::new(mode, style);
            let mut root = DynChildren::build(ctx).unwrap();
            let state = fixture::SceneState::new(&theme);
            fixture::populate(root.as_mut(), ctx, &theme, &state).unwrap();
            let snapshot = frames::idle(root.as_mut(), ctx, (860., 360.)).unwrap();
            for (id, text) in [
                ("plain-label", "Verified"),
                ("leading-label", "Verified"),
                ("placeholder-label", "Placeholder"),
                ("invalid-label", "Invalid"),
            ] {
                let label = snapshot.unique_node_by_automation_id(id).unwrap();
                assert_eq!(label.role, SemanticRole::Label, "{style:?}/{mode:?}/{id}");
                assert_eq!(label.name.as_deref(), Some(text));
                assert!(!label.focusable && !label.invokable);
            }
            for (id, name, role) in [
                ("link-default", "default", SemanticRole::Link),
                ("custom", "Custom button", SemanticRole::Button),
            ] {
                let control = snapshot.unique_node_by_automation_id(id).unwrap();
                assert_eq!(control.role, role);
                assert_eq!(control.name.as_deref(), Some(name));
                assert!(control.focusable && control.invokable);
            }
            let invalid = snapshot.unique_node_by_automation_id("invalid").unwrap();
            assert!(invalid.focusable);
            assert_eq!(invalid.invalid, Some(true));
            let mut badge = Badge::build(ctx).unwrap();
            badge.label.automation_id("convenience-badge-label");
            for text in ["Ready", "Updated"] {
                badge
                    .configure(
                        &theme,
                        BadgeProps {
                            label: text,
                            ..Default::default()
                        },
                    )
                    .unwrap();
                let snapshot = settled_semantic_snapshot(badge.as_mut(), ctx, (200., 80.)).unwrap();
                let label = snapshot
                    .unique_node_by_automation_id("convenience-badge-label")
                    .unwrap();
                assert_eq!(label.role, SemanticRole::Label);
                assert_eq!(label.name.as_deref(), Some(text));
                assert!(!label.focusable && !label.invokable);
            }
        });
    }
}
