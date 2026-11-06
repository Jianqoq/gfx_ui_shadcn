#[path = "../examples/support/card_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget, elements::DynChildren, semantics::AutomationBounds,
        testing::with_build_context,
    },
    style::Style,
    theme::FONT_INTER,
};
use serde_json::Value;
fn assert_bounds(label: &str, actual: AutomationBounds, expected: &Value) {
    for (key, value) in [
        ("x", actual.x),
        ("y", actual.y),
        ("width", actual.width),
        ("height", actual.height),
    ] {
        let target = expected[key].as_f64().unwrap();
        assert!(
            (f64::from(value) - target).abs() < 0.03,
            "{label}/{key}: native {value}, browser {target}"
        );
    }
}

#[test]
fn independent_card_compositions_match_official_installed_layouts() {
    let browser: serde_json::Value =
        serde_json::from_str(include_str!("../docs/screenshots/browser-cards.json")).unwrap();
    for style in [Style::Nova, Style::Vega] {
        for group in fixture::cases().as_object().unwrap().keys() {
            with_build_context(|ctx| {
                ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
                let mut root = DynChildren::build(ctx).unwrap();
                fixture::populate(&mut root, style, group).unwrap();
                let snapshot = frames::idle(&mut *root, ctx, (1040.0, 1000.0)).unwrap();
                let name = if style == Style::Nova { "nova" } else { "vega" };
                let reference = browser
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|r| r["style"] == name && r["group"] == group.as_str())
                    .unwrap();
                for expected in reference["rows"].as_array().unwrap() {
                    let id = expected["id"].as_str().unwrap();
                    if expected["box"]["width"].as_f64().unwrap() == 0.0 {
                        continue;
                    }
                    let node = snapshot
                        .unique_node_by_automation_id(id)
                        .unwrap_or_else(|| panic!("missing {name}/{group}/{id}"));
                    assert_bounds(
                        &format!("{name}/{group}/{id}"),
                        node.bounds,
                        &expected["box"],
                    );
                }
                if let Some(anchors) = reference[group.as_str()]["anchors"].as_array() {
                    for expected in anchors {
                        let id = expected["id"].as_str().unwrap();
                        let node = fixture::inline_anchor(&snapshot, id)
                            .unwrap_or_else(|| panic!("missing {name}/{group}/{id}"));
                        let href = expected["href"].as_str();
                        assert!(node.visible);
                        assert_eq!(node.name.as_deref(), expected["name"].as_str());
                        assert_eq!(node.url.as_deref(), href);
                        assert_eq!(node.focusable, href.is_some());
                        assert_eq!(node.invokable, href.is_some());
                        assert_bounds(
                            &format!("{name}/{group}/{id}"),
                            node.bounds,
                            &expected["box"],
                        );
                    }
                }
            });
        }
    }
}
