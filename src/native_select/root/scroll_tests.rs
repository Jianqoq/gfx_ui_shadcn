//! Actual retained rows must follow native HTML listbox scroll/reveal behavior.
use super::*;
use crate::test_frames as frames;
use gfx_ui::{semantics::AutomationSnapshot, testing::with_build_context};
use serde_json::Value;
#[component(hierarchy:root {select})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    select: NativeSelect,
}
fn add_option(
    ctx: &mut BuildContext,
    option: &mut super::super::NativeSelectOption,
    owner: &NativeSelectContext,
    spec: &Value,
) -> gfx_ui::errors::Result<()> {
    let disabled = StateCell::new(spec["disabled"] == true);
    let hidden = StateCell::new(spec["hidden"] == true);
    option.configure(
        ctx,
        owner,
        super::super::NativeSelectOptionProps {
            value: spec["value"].as_str(),
            text: spec["text"].as_str().unwrap(),
            disabled: Some(&disabled),
            hidden: Some(&hidden),
            ..Default::default()
        },
    )?;
    if let Some(size) = spec["font_size"].as_f64() {
        option.text.font_size(size as f32);
    }
    option.automation_id(spec["id"].as_str().unwrap());
    Ok(())
}
fn configure(ctx: &mut BuildContext, scene: &mut Scene, spec: &Value) {
    scene
        .root
        .width(pct(100.))
        .height(pct(100.))
        .align_items(align_start())
        .pad_top(px(24.))
        .pad_left(px(24.));
    let theme = Theme::new(
        crate::theme::Mode::Light,
        if spec["style"] == "vega" {
            crate::style::Style::Vega
        } else {
            crate::style::Style::Nova
        },
    );
    theme.provide_text_style(ctx, scene.id()).unwrap();
    let state = NativeSelectState::default();
    state.multiple.set(true);
    scene
        .select
        .configure(
            ctx,
            &theme,
            &state,
            NativeSelectProps {
                size: if spec["size"] == "sm" {
                    NativeSelectSize::Sm
                } else {
                    NativeSelectSize::Default
                },
                ..Default::default()
            },
            NativeSelectEvents::default(),
        )
        .unwrap();
    scene.select.automation_id("select");
    for node in spec["nodes"].as_array().unwrap() {
        let node = node.clone();
        let owner = scene.select.context();
        if node.get("options").is_some() {
            scene
                .select
                .body_mut()
                .handle()
                .push_with::<super::super::NativeSelectOptGroup, _>(move |g, ctx| {
                    g.configure(
                        ctx,
                        &owner,
                        super::super::NativeSelectOptGroupProps {
                            label: node["label"].as_str().unwrap(),
                            ..Default::default()
                        },
                    )?;
                    for row in node["options"].as_array().unwrap() {
                        let row = row.clone();
                        let owner = owner.clone();
                        g.body_mut()
                            .handle()
                            .push_with::<super::super::NativeSelectOption, _>(move |o, ctx| {
                                add_option(ctx, o, &owner, &row)
                            })
                            .map_err(anyhow::Error::from)?;
                    }
                    Ok(())
                })
                .unwrap();
        } else {
            scene
                .select
                .body_mut()
                .handle()
                .push_with::<super::super::NativeSelectOption, _>(move |o, ctx| {
                    add_option(ctx, o, &owner, &node)
                })
                .unwrap();
        }
    }
    frames::idle(scene, ctx, (760., 540.)).unwrap();
    scene.select.context().set_selected_index(Some(0)).unwrap();
}
fn assert_rows(snapshot: &AutomationSnapshot, expected: &Value, label: &str) {
    let control = snapshot.unique_node_by_automation_id("select").unwrap();
    for row in expected["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["height"].as_f64().unwrap() > 0.)
    {
        let actual = snapshot
            .unique_node_by_automation_id(row["id"].as_str().unwrap())
            .unwrap();
        let top = actual.bounds.y - control.bounds.y;
        assert!(
            (f64::from(top) - row["top"].as_f64().unwrap()).abs() < 0.03,
            "{label} {} top: native {top}, browser {}",
            row["id"],
            row["top"]
        );
    }
}

#[test]
fn long_popup_fits_twenty_font_sized_options_in_its_viewport() {
    for (font, row_height) in [(14., 25.), (20., 32.)] {
        with_build_context(|ctx| {
            ctx.font_system
                .db_mut()
                .load_font_data(crate::theme::FONT_INTER.to_vec());
            let mut scene = Scene::build(ctx).unwrap();
            let nodes: Vec<_> = (0..40)
                .map(|index| {
                    serde_json::json!({"id":format!("row-{index}"),"text":format!("Option {:02}",index+1),
                        "value":index.to_string()})
                })
                .collect();
            configure(ctx, &mut scene, &serde_json::json!({"nodes":nodes}));
            let context = scene.select.context();
            context.state().unwrap().multiple.set(false);
            ctx.provide_text_style(
                scene.select.id(),
                TextStyle {
                    font_size: Some(font),
                    ..Default::default()
                },
            )
            .unwrap();
            frames::idle(scene.as_mut(), ctx, (760., 900.)).unwrap();
            scene.select.model.toggle_open().unwrap();
            frames::idle(scene.as_mut(), ctx, (760., 900.)).unwrap();
            let metrics = context.scroll_snapshot().unwrap();
            assert_eq!(metrics.viewport_extent, row_height * 20., "{font}px font");
            assert_eq!(metrics.content_extent, row_height * 40., "{font}px font");
            assert!(
                ctx.tree
                    .get_visible(scene.select.inner.list.rail_track.id())
                    .unwrap()
            );
            context.set_scroll_top(metrics.content_extent).unwrap();
            frames::idle(scene.as_mut(), ctx, (760., 900.)).unwrap();
            let scroll = context.scroll_snapshot().unwrap();
            assert_eq!(scroll.offset, row_height * 20.);
            assert_eq!(
                f64::from(scene.select.inner.list.rail.controller().logical_offset()),
                scroll.offset
            );
            assert_eq!(context.snapshot().unwrap().value, "0");
        });
    }
}

#[test]
fn actual_listbox_rows_follow_browser_keyboard_and_property_reveal() {
    use gfx_ui::input::{Key, ModifiersState, NamedKey};
    let oracle: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/native-select-scroll-browser.json"
    ))
    .unwrap();
    use sha2::{Digest, Sha256};
    for (key, bytes) in [
        (
            "source_sha256",
            include_str!("../../../upstream/base/native-select.tsx"),
        ),
        (
            "host_sha256",
            include_str!("../../../reference/native-selects.tsx"),
        ),
        (
            "capture_sha256",
            include_str!("../../../reference/capture-native-select-scroll.mjs"),
        ),
    ] {
        assert_eq!(
            oracle[key],
            format!("{:x}", Sha256::digest(bytes.as_bytes())),
            "stale scrolling oracle {key}"
        );
    }
    for report in oracle["reports"].as_array().unwrap() {
        with_build_context(|ctx| {
            ctx.font_system
                .db_mut()
                .load_font_data(crate::theme::FONT_INTER.to_vec());
            let mut scene = Scene::build(ctx).unwrap();
            configure(ctx, &mut scene, &report["spec"]);
            for phase in report["phases"].as_array().unwrap().iter() {
                let op = phase["op"].as_str().unwrap();
                if op.starts_with("coalesce-") {
                    let context = scene.select.context();
                    context.set_scroll_top(0.).unwrap();
                    context.set_selected_index(Some(2)).unwrap();
                    match op {
                        "coalesce-clear-index" => context.set_selected_index(None).unwrap(),
                        "coalesce-clear-value" => context.set_value("missing").unwrap(),
                        "coalesce-first-index" => context.set_selected_index(Some(0)).unwrap(),
                        _ => unreachable!(),
                    }
                } else if let Some(offset) = op.strip_prefix("scroll-") {
                    scene
                        .select
                        .context()
                        .set_scroll_top(offset.parse().unwrap())
                        .unwrap();
                } else if let Some(index) = op.strip_prefix("index-") {
                    scene
                        .select
                        .context()
                        .set_selected_index(Some(index.parse().unwrap()))
                        .unwrap();
                } else if op != "initial" {
                    let mut modifiers = ModifiersState::empty();
                    if op.starts_with("Control+") {
                        modifiers |= ModifiersState::CONTROL;
                    }
                    if op.starts_with("Shift+") {
                        modifiers |= ModifiersState::SHIFT;
                    }
                    let key = match op.rsplit('+').next().unwrap() {
                        "Home" => Key::Named(NamedKey::Home),
                        "End" => Key::Named(NamedKey::End),
                        "ArrowDown" => Key::Named(NamedKey::ArrowDown),
                        "ArrowUp" => Key::Named(NamedKey::ArrowUp),
                        "ArrowRight" => Key::Named(NamedKey::ArrowRight),
                        "ArrowLeft" => Key::Named(NamedKey::ArrowLeft),
                        "PageDown" => Key::Named(NamedKey::PageDown),
                        "PageUp" => Key::Named(NamedKey::PageUp),
                        text => Key::Character(text.into()),
                    };
                    scene.select.model.key(&key, modifiers).unwrap();
                }
                let snapshot = frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
                let selection = scene.select.context().snapshot().unwrap();
                assert_eq!(
                    selection.selected_index.map_or(-1, |i| i as i64),
                    phase["state"]["index"].as_i64().unwrap(),
                    "{} {op}",
                    report["spec"]["name"]
                );
                assert_eq!(
                    serde_json::to_value(selection.selected_values).unwrap(),
                    phase["state"]["values"],
                    "{} {op} selected values",
                    report["spec"]["name"]
                );
                let metrics = scene.select.context().scroll_snapshot().unwrap();
                assert_eq!(
                    metrics.offset,
                    phase["state"]["scroll"].as_f64().unwrap(),
                    "{} {op} offset",
                    report["spec"]["name"]
                );
                assert_eq!(
                    metrics.content_extent,
                    phase["state"]["content"].as_f64().unwrap(),
                    "{} {op} content",
                    report["spec"]["name"]
                );
                assert_eq!(
                    metrics.viewport_extent,
                    phase["state"]["viewport"].as_f64().unwrap(),
                    "{} {op} viewport",
                    report["spec"]["name"]
                );
                assert_rows(
                    &snapshot,
                    &phase["state"],
                    &format!("{} {op}", report["spec"]["name"]),
                );
            }
        });
    }
}
#[test]
fn closing_or_disabling_a_list_rejects_scroll_before_another_layout() {
    with_build_context(|ctx| {
        ctx.font_system
            .db_mut()
            .load_font_data(crate::theme::FONT_INTER.to_vec());
        let oracle: Value = serde_json::from_str(include_str!(
            "../../../tests/fixtures/native-select-scroll-browser.json"
        ))
        .unwrap();
        let mut scene = Scene::build(ctx).unwrap();
        configure(ctx, &mut scene, &oracle["reports"][0]["spec"]);
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        let context = scene.select.context();
        let state = context.state().unwrap();
        assert_eq!(scene.select.model.user_scroll(10., false).unwrap(), 10.);
        state.disabled.set(true);
        assert_eq!(scene.select.model.user_scroll(10., false).unwrap(), 0.);
        state.disabled.set(false);
        state.multiple.set(false);
        // The old inline geometry can still be committed when a queued popup event arrives.
        let before = context.scroll_snapshot().unwrap();
        assert_eq!(scene.select.model.user_scroll(10., false).unwrap(), 0.);
        assert_eq!(context.scroll_snapshot().unwrap(), before);
        scene.select.model.toggle_open().unwrap();
        assert_eq!(scene.select.model.user_scroll(10., true).unwrap(), 0.);
        assert_eq!(scene.select.model.user_scroll(10., false).unwrap(), 10.);
        context.close().unwrap();
        let before = context.scroll_snapshot().unwrap();
        assert_eq!(scene.select.model.user_scroll(-10., false).unwrap(), 0.);
        assert_eq!(context.scroll_snapshot().unwrap(), before);
    });
}

mod retention;
