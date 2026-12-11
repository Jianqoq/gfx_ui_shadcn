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

#[test]
fn select_separator_is_horizontally_labelled_and_pointer_inert_by_default() {
    use gfx_ui_shadcn::{
        gfx_ui::{
            interaction::PointerEvents,
            semantics::{SemanticOrientation, SemanticRole},
        },
        select::SelectSeparator,
        theme::Theme,
    };

    with_build_context(|ctx| {
        let mut rule = SelectSeparator::build(ctx).unwrap();
        rule.root.automation_id("rule");
        rule.configure(ctx, &Theme::default()).unwrap();
        let snapshot = frames::idle(rule.as_mut(), ctx, (120., 40.)).unwrap();
        let separator = snapshot.unique_node_by_automation_id("rule").unwrap();
        assert_eq!(separator.role, SemanticRole::Separator);
        assert_eq!(separator.orientation, Some(SemanticOrientation::Horizontal));
        assert_eq!(rule.root.pointer_events(), PointerEvents::None);
        assert!(!separator.focusable && !separator.invokable);
    });
}

#[test]
fn rejected_group_label_cannot_replace_the_committed_accessible_name() {
    use gfx_ui_shadcn::{
        gfx_ui::{layout::StyleExt, prelude::*},
        select::{SelectGroup, SelectLabel},
        theme::Theme,
    };

    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut group = SelectGroup::build(ctx).unwrap();
        group.width(px(220.)).automation_id("group");
        let scope = group.context();
        let setup_scope = scope.clone();
        let palette = theme.clone();
        group
            .root
            .handle()
            .push_with::<SelectLabel, _>(move |label, ctx| {
                label.automation_id("committed");
                label.configure(ctx, &palette, &setup_scope, "Committed label")
            })
            .unwrap();

        let bounds = (220., 160.);
        let initial = frames::idle(group.as_mut(), ctx, bounds).unwrap();
        let label = initial
            .unique_node_by_automation_id("committed")
            .unwrap()
            .id;
        assert_eq!(
            initial
                .unique_node_by_automation_id("group")
                .unwrap()
                .labelled_by,
            vec![label]
        );

        let mut candidate_host = DynChildren::build(ctx).unwrap();
        candidate_host
            .handle()
            .push_with::<SelectLabel, _>(move |candidate, ctx| {
                candidate.configure(ctx, &theme, &scope, "Rejected label")?;
                Err(anyhow::anyhow!("reject the configured GroupLabel candidate").into())
            })
            .unwrap();
        assert!(frames::idle(candidate_host.as_mut(), ctx, bounds).is_err());

        let restored = frames::idle(group.as_mut(), ctx, bounds).unwrap();
        let group = restored.unique_node_by_automation_id("group").unwrap();
        assert_eq!(group.labelled_by, vec![label]);
        let label = restored.unique_node_by_automation_id("committed").unwrap();
        assert_eq!(label.name.as_deref(), Some("Committed label"));
    });
}

#[test]
fn retained_popup_matches_real_browser_alignment_and_becomes_inert_after_close() {
    use gfx_ui_shadcn::{
        gfx_ui::{layout::StyleExt, prelude::*},
        select::SelectContext,
        theme::{Mode, Theme},
    };
    use std::{cell::RefCell, rc::Rc};
    let source: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/select-browser.json")).unwrap();
    for (name, style) in [("nova", Style::Nova), ("vega", Style::Vega)] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let mut root = DynChildren::build(ctx).unwrap();
            root.width(px(1040.))
                .height(px(1100.))
                .pad_top(px(24.))
                .pad_left(px(24.));
            let context = Rc::new(RefCell::new(None::<SelectContext<String>>));
            let c = context.clone();
            root.handle()
                .push_with::<fixture::Case, _>(move |case, ctx| {
                    let theme = Theme::new(Mode::Light, style);
                    theme
                        .motion
                        .set(gfx_ui_shadcn::gfx_ui::motion::MotionPolicy::Instant);
                    case.configure(
                        ctx,
                        &theme,
                        &serde_json::json!({"id":"selected","value":"banana"}),
                        "light",
                    )?;
                    let context = case.select.context();
                    context.open()?;
                    c.replace(Some(context));
                    Ok(())
                })
                .unwrap();
            let snapshot = frames::idle(root.as_mut(), ctx, (1040., 1100.)).unwrap();
            let popup = snapshot
                .unique_node_by_automation_id("light-selected-content")
                .expect("open popup must be exposed");
            let reference = source
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["style"] == name)
                .unwrap()["operations"]
                .as_array()
                .unwrap()
                .iter()
                .find(|o| o["action"] == "pointer align=true")
                .unwrap()["geometry"]
                .as_array()
                .unwrap()
                .iter()
                .find(|n| n["id"] == "light-selected-content")
                .unwrap();
            for (axis, value) in [
                ("x", popup.bounds.x),
                ("y", popup.bounds.y),
                ("width", popup.bounds.width),
                ("height", popup.bounds.height),
            ] {
                let expected = reference["box"][axis].as_f64().unwrap();
                assert!(
                    (f64::from(value) - expected).abs() < 0.03,
                    "{name} {axis}: {value} != {expected}"
                );
            }
            let identity = popup.id;
            context.borrow().as_ref().unwrap().close().unwrap();
            let closed = frames::idle(root.as_mut(), ctx, (1040., 1100.)).unwrap();
            assert!(
                closed
                    .unique_node_by_automation_id("light-selected-content")
                    .is_none()
            );
            context.borrow().as_ref().unwrap().open().unwrap();
            let reopened = frames::idle(root.as_mut(), ctx, (1040., 1100.)).unwrap();
            assert_eq!(
                reopened
                    .unique_node_by_automation_id("light-selected-content")
                    .unwrap()
                    .id,
                identity
            );
        });
    }
}

#[test]
fn actual_native_long_lists_and_viewport_collisions_match_the_browser_matrix() {
    assert_select_placement(include_str!("fixtures/select-positioning-browser.json"));
}

#[test]
fn actual_native_placement_preserves_hidden_selected_text_geometry() {
    assert_select_placement(include_str!(
        "fixtures/select-hidden-placement-browser.json"
    ));
}

fn assert_select_placement(fixture: &str) {
    use gfx_ui_shadcn::{
        gfx_ui::{layout::StyleExt, prelude::*},
        theme::{Mode, Theme},
    };
    let cases: serde_json::Value = serde_json::from_str(fixture).unwrap();
    for c in cases.as_array().unwrap() {
        // The native popup is an independent window layout root. The pure solver test
        // separately covers the offset HTML owner and document flow origins.
        if c["portal"]
            .as_str()
            .is_some_and(|portal| portal != "viewport")
        {
            continue;
        }
        let style = if c["style"] == "nova" {
            Style::Nova
        } else {
            Style::Vega
        };
        let width = c["viewport"][0].as_f64().unwrap() as f32;
        let height = c["viewport"][1].as_f64().unwrap() as f32;
        let x = c["trigger"]["x"].as_f64().unwrap() as f32;
        let y = c["trigger"]["y"].as_f64().unwrap() as f32 - 24.;
        let selection = c["selection"].as_str().unwrap();
        let mut hides = vec![c["hide"].clone()];
        if c["hide"][1] == "display" {
            // The native layout visibility switch also removes the box.
            hides.push(serde_json::json!([c["hide"][0], "native"]));
        }
        for hide in hides {
            let spec = serde_json::json!({
                "id": "matrix",
                "value": (!selection.is_empty()).then_some(selection),
                "longList": c["longList"],
                "hideBeforeOpen": hide,
            });
            with_build_context(|ctx| {
                ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
                let mut root = DynChildren::build(ctx).unwrap();
                root.width(px(width)).height(px(height));
                root.handle()
                    .push_with::<fixture::Case, _>(move |case, ctx| {
                        let theme = Theme::new(Mode::Light, style);
                        theme
                            .motion
                            .set(gfx_ui_shadcn::gfx_ui::motion::MotionPolicy::Instant);
                        case.configure(ctx, &theme, &spec, "light")?;
                        case.position(absolute()).inset_left(px(x)).inset_top(px(y));
                        case.select.context().open()?;
                        Ok(())
                    })
                    .unwrap();
                let snapshot = frames::idle(root.as_mut(), ctx, (width, height)).unwrap();
                let popup = snapshot
                    .unique_node_by_automation_id("light-matrix-content")
                    .unwrap();
                for (axis, value) in [
                    ("x", popup.bounds.x),
                    ("y", popup.bounds.y),
                    ("width", popup.bounds.width),
                    ("height", popup.bounds.height),
                ] {
                    let expected = c["popup"][axis].as_f64().unwrap();
                    assert!(
                        (f64::from(value) - expected).abs() < 0.03,
                        "{} {} {hide} {axis}: {value} != {expected}",
                        c["style"],
                        c["name"]
                    );
                }
            });
        }
    }
}

#[path = "select/semantics.rs"]
mod semantics;

#[path = "select/form.rs"]
mod form;

#[path = "../examples/support/select_anchor_geometry.rs"]
mod anchor_geometry;

#[test]
fn anchored_select_uses_the_resolved_side_and_available_height() {
    let mut mismatches = Vec::new();
    for case in anchor_geometry::cases()
        .into_iter()
        .filter(|case| case.scale == 1.)
    {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let mut root = DynChildren::build(ctx).unwrap();
            if let Err(error) = anchor_geometry::measure(root.as_mut(), ctx, &case) {
                mismatches.push(error.to_string());
            }
        });
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
