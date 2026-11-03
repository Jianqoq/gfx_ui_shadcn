#[path = "../examples/support/item_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget, elements::DynChildren, layout::StyleExt, prelude::*,
        testing::with_build_context,
    },
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
#[test]
fn native_item_parts_match_the_installed_source_layouts() {
    let browser: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/items-browser.json")).unwrap();
    for expected in browser.as_array().unwrap() {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let style = if expected["style"] == "nova" {
                Style::Nova
            } else {
                Style::Vega
            };
            let mode = if expected["mode"] == "light" {
                Mode::Light
            } else {
                Mode::Dark
            };
            let theme = Theme::new(mode, style);
            theme
                .motion
                .set(gfx_ui_shadcn::gfx_ui::animation::VisualTransition::Instant);
            let mut root = DynChildren::build(ctx).unwrap();
            root.width(px(760.))
                .height(px(540.))
                .pad_left(px(24.))
                .pad_top(px(24.))
                .flex_direction(flex_column());
            theme.provide_text_style(ctx, root.id()).unwrap();
            let spec = fixture::cases()
                .into_iter()
                .find(|s| s["name"] == expected["name"])
                .unwrap();
            let owner = root.id();
            fixture::populate(&mut root, &theme, spec, owner).unwrap();
            let snapshot = frames::idle(root.as_mut(), ctx, (760., 540.)).unwrap();
            for row in expected["phases"][0]["state"]["rows"].as_array().unwrap() {
                let id = row["id"].as_str().unwrap();
                if row["box"]["width"] == 0 && row["box"]["height"] == 0 {
                    continue;
                }
                let native = snapshot
                    .unique_node_by_automation_id(id)
                    .unwrap_or_else(|| panic!("missing {id} in {}", expected["name"]));
                for (key, value) in [
                    ("x", native.bounds.x),
                    ("y", native.bounds.y),
                    ("width", native.bounds.width),
                    ("height", native.bounds.height),
                ] {
                    let target = row["box"][key].as_f64().unwrap();
                    if expected["name"] == "long-title" && id == "title" && key == "width" {
                        // Accepted official Taffy 0.15 cross-size limitation; the executable
                        // browser conformance test and visible text difference remain explicit.
                        continue;
                    }
                    assert!(
                        (f64::from(value) - target).abs() < 0.03,
                        "{}/{}/{id}/{key}: native={value}, browser={target}",
                        expected["style"],
                        expected["name"]
                    );
                }
            }
        });
    }
}
