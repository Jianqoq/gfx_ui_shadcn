//! Real native parts are compared with frozen official-browser measurements; no pixel offsets.
#[path = "../examples/support/select_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{build::Widget, elements::DynChildren, testing::with_build_context},
    style::Style,
    theme::FONT_INTER,
};
#[test]
fn closed_trigger_and_value_boxes_match_the_pinned_browser_in_both_styles() {
    let source: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/select-browser.json")).unwrap();
    for (name, style) in [("nova", Style::Nova), ("vega", Style::Vega)] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let mut root = DynChildren::build(ctx).unwrap();
            fixture::populate(&mut root, style).unwrap();
            let native = frames::idle(root.as_mut(), ctx, (1040., 1100.)).unwrap();
            let browser = source
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["style"] == name)
                .unwrap();
            let mut count = 0;
            for row in browser["boxes"].as_array().unwrap() {
                let id = row["id"].as_str().unwrap();
                if let Some(node) = native.unique_node_by_automation_id(id) {
                    for (axis, value) in [
                        ("x", node.bounds.x),
                        ("y", node.bounds.y),
                        ("width", node.bounds.width),
                        ("height", node.bounds.height),
                    ] {
                        let expected = row["box"][axis].as_f64().unwrap();
                        assert!(
                            (f64::from(value) - expected).abs() < 0.02,
                            "{name} {id} {axis}: native {value}, browser {expected}"
                        );
                    }
                    count += 1;
                }
            }
            assert_eq!(
                count, 72,
                "all 24 cases, triggers and values must be measured"
            );
        });
    }
}

#[test]
fn native_trigger_semantics_distinguish_disabled_readonly_and_the_current_value() {
    use gfx_ui_shadcn::gfx_ui::semantics::{AutomationValue, SemanticRole};
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut root = DynChildren::build(ctx).unwrap();
        fixture::populate(&mut root, Style::Nova).unwrap();
        let snapshot = frames::idle(root.as_mut(), ctx, (1040., 1100.)).unwrap();
        let selected = snapshot
            .unique_node_by_automation_id("light-selected-trigger")
            .unwrap();
        assert_eq!(selected.role, SemanticRole::ComboBox);
        assert_eq!(selected.value, Some(AutomationValue::Text("Banana".into())));
        assert!(
            snapshot
                .unique_node_by_automation_id("light-disabled-trigger")
                .unwrap()
                .disabled
        );
        let readonly = snapshot
            .unique_node_by_automation_id("light-readonly-trigger")
            .unwrap();
        assert_eq!(readonly.read_only, Some(true));
        assert!(!readonly.disabled);
    });
}
#[test]
fn groups_label_their_actual_native_group_and_separator_preserves_the_source_spacing() {
    use gfx_ui_shadcn::{
        gfx_ui::{layout::StyleExt, macros::component, prelude::*, semantics::SemanticRole},
        select::*,
        theme::Theme,
    };
    #[component(hierarchy:root {group {label separator}})]
    struct GroupScene {
        #[child]
        root: DynChildren,
        #[child]
        group: SelectGroup,
        #[child]
        label: SelectLabel,
        #[child]
        separator: SelectSeparator,
    }
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let mut scene = GroupScene::build(ctx).unwrap();
            scene.root.width(px(220.)).flex_direction(flex_column());
            scene.group.automation_id("group");
            let group = scene.group.context();
            let theme = Theme::new(gfx_ui_shadcn::theme::Mode::Light, style);
            scene
                .label
                .configure(ctx, &theme, &group, "Fruits")
                .unwrap();
            scene.label.automation_id("label");
            scene.separator.configure(ctx, &theme).unwrap();
            scene.separator.automation_id("separator");
            let snapshot = frames::idle(scene.as_mut(), ctx, (220., 200.)).unwrap();
            let group = snapshot.unique_node_by_automation_id("group").unwrap();
            let label = snapshot.unique_node_by_automation_id("label").unwrap();
            let separator = snapshot.unique_node_by_automation_id("separator").unwrap();
            assert_eq!(group.role, SemanticRole::Group);
            assert_eq!(group.labelled_by, vec![label.id]);
            assert_eq!(
                label.bounds.height,
                if style == Style::Nova { 24. } else { 28. }
            );
            assert_eq!(separator.role, SemanticRole::Separator);
            assert_eq!(separator.bounds.height, 1.);
            assert_eq!(separator.bounds.width, 220.);
        });
    }
}
