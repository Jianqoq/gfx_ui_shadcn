use gfx_ui_shadcn::{
    gfx_ui::{build::Widget, testing::with_build_context},
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
#[path = "../examples/combobox_trigger/fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
fn kind() -> String {
    "popup".into()
}
#[test]
fn popup_input_and_options_follow_the_official_direct_child_recipe_in_both_styles() {
    let oracle: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/combobox-trigger-browser.json")).unwrap();
    for report in oracle["reports"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["kind"] == "popup")
    {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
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
            let mut host = fixture::Case::build(ctx).unwrap();
            host.configure(ctx, &theme).unwrap();
            host.owner.context().open().unwrap();
            let snapshot = frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
            let reference = &report["phases"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["op"] == "keyboard-open")
                .unwrap()["state"];
            for (name, reference) in [
                ("input", &reference["input"]["box"]),
                ("content", &reference["popup"]["box"]),
                ("item-Apple", &reference["options"][0]["box"]),
            ] {
                let b = snapshot.unique_node_by_automation_id(name).unwrap().bounds;
                for (field, actual) in [
                    ("x", b.x),
                    ("y", b.y),
                    ("width", b.width),
                    ("height", b.height),
                ] {
                    assert!(
                        (f64::from(actual) - reference[field].as_f64().unwrap()).abs() < 0.03,
                        "{} {} {}: native={actual}, source={}",
                        report["style"],
                        name,
                        field,
                        reference[field]
                    );
                }
            }
        });
    }
}
