#[path = "../examples/support/item_direction.rs"]
mod evidence;
#[path = "../examples/support/item_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget, elements::DynChildren, layout::StyleExt, prelude::*,
        testing::with_build_context, var::StateCell,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};

#[test]
fn item_parts_follow_live_direction_without_replacing_their_nodes() {
    for profile in evidence::reference()["profiles"].as_array().unwrap() {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let theme = Theme::new(
                if profile["mode"] == "dark" {
                    Mode::Dark
                } else {
                    Mode::Light
                },
                if profile["style"] == "vega" {
                    Style::Vega
                } else {
                    Style::Nova
                },
            );
            theme
                .motion
                .set(gfx_ui_shadcn::gfx_ui::motion::MotionPolicy::Instant);
            let direction = StateCell::new(LayoutDirection::Ltr);
            let mut host = LayoutDirectionProvider::<DynChildren>::build(ctx).unwrap();
            host.configure(ctx, &direction).unwrap();
            host.width(px(760.))
                .height(px(540.))
                .pad(px(24.))
                .flex_direction(flex_column());
            theme.provide_text_style(ctx, host.id()).unwrap();
            let spec = fixture::cases()
                .into_iter()
                .find(|case| case["name"] == profile["name"])
                .unwrap();
            let owner = host.id();
            fixture::populate(&mut host.root, &theme, spec, owner).unwrap();
            let mut ids = None;
            for expected in profile["states"].as_array().unwrap() {
                match expected["phase"].as_str().unwrap() {
                    "rtl" => direction.set(LayoutDirection::Rtl),
                    "restored" => direction.set(LayoutDirection::Ltr),
                    "ltr" => {}
                    _ => continue,
                }
                let snapshot = frames::idle(host.as_mut(), ctx, (760., 540.)).unwrap();
                evidence::check_layout(&snapshot, expected).unwrap();
                let current: Vec<_> = expected["parts"]
                    .as_object()
                    .unwrap()
                    .keys()
                    .map(String::as_str)
                    .chain(["item"])
                    .map(|name| snapshot.unique_node_by_automation_id(name).unwrap().id)
                    .collect();
                assert_eq!(*ids.get_or_insert_with(|| current.clone()), current);
            }
        });
    }
}
