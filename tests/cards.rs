#[path = "../examples/support/card_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{build::Widget, elements::DynChildren, testing::with_build_context},
    style::Style,
    theme::FONT_INTER,
};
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
                    let actual = node.bounds;
                    for (key, value) in [
                        ("x", actual.x),
                        ("y", actual.y),
                        ("width", actual.width),
                        ("height", actual.height),
                    ] {
                        let target = expected["box"][key].as_f64().unwrap();
                        assert!(
                            (f64::from(value) - target).abs() < 0.03,
                            "{name}/{group}/{id}/{key}: native {value}, browser {target}"
                        );
                    }
                }
            });
        }
    }
}
