//! Browser-backed property/default mutations through actual retained native parts.
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        macros::component,
        testing::with_build_context,
        var::State,
    },
    native_select::*,
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{cell::Cell, rc::Rc};
#[component(hierarchy:root {a b c})]
struct Options {
    #[child]
    root: Rect,
    #[child]
    a: NativeSelectOption,
    #[child]
    b: NativeSelectOption,
    #[child]
    c: NativeSelectOption,
}
#[component(hierarchy:root {select})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    select: NativeSelect<Options>,
}
fn oracle() -> Value {
    use sha2::{Digest, Sha256};
    let result: Value =
        serde_json::from_str(include_str!("fixtures/native-select-dynamic-browser.json")).unwrap();
    for (key, source) in [
        (
            "source_sha256",
            include_str!("../upstream/base/native-select.tsx"),
        ),
        (
            "host_sha256",
            include_str!("../reference/native-selects.tsx"),
        ),
        (
            "capture_sha256",
            include_str!("../reference/capture-native-select-dynamic.mjs"),
        ),
    ] {
        assert_eq!(
            result[key],
            format!("{:x}", Sha256::digest(source.as_bytes())),
            "stale dynamic browser evidence: {key}"
        );
    }
    result
}
fn scene(
    ctx: &mut BuildContext,
    state: &NativeSelectState,
    events: NativeSelectEvents,
) -> Box<Scene> {
    ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
    let mut scene = Scene::build(ctx).unwrap();
    let theme = Theme::new(Mode::Light, Style::Nova);
    theme.provide_text_style(ctx, scene.id()).unwrap();
    scene
        .select
        .configure(ctx, &theme, state, NativeSelectProps::default(), events)
        .unwrap();
    scene
}
fn standard_options(scene: &mut Scene, ctx: &mut BuildContext) {
    let context = scene.select.context();
    let body = scene.select.body_mut();
    for (option, value, text) in [
        (&mut body.a, "a", "Apple"),
        (&mut body.b, "b", "Banana"),
        (&mut body.c, "c", "Cherry"),
    ] {
        option
            .configure(ctx, &context, NativeSelectOptionProps::new(value, text))
            .unwrap();
    }
}
fn reading(scene: &mut Scene, ctx: &mut BuildContext, events: &Cell<usize>) -> Value {
    frames::idle(scene, ctx, (760., 540.)).unwrap();
    let context = scene.select.context();
    let selection = context.snapshot().unwrap();
    let form = context.form_snapshot(Some("fruit")).unwrap();
    assert_eq!(
        events.get(),
        0,
        "native property updates never emit input/change"
    );
    json!({"value":selection.value,"index":selection.selected_index.map_or(-1,|i|i as i64),"values":selection.selected_values,"entries":form.entries,"events":[]})
}
#[test]
fn actual_option_reconfiguration_matches_browser_selectedness_and_default_attribute_mutations() {
    let oracle = oracle();
    with_build_context(|ctx| {
        let events = Rc::new(Cell::new(0));
        let callback: NativeSelectHandler = Rc::new({
            let events = events.clone();
            move |_| {
                events.set(events.get() + 1);
                Ok(())
            }
        });
        let mut scene = scene(
            ctx,
            &NativeSelectState::default(),
            NativeSelectEvents {
                on_input: Some(callback.clone()),
                on_change: Some(callback),
            },
        );
        standard_options(scene.as_mut(), ctx);
        let context = scene.select.context();
        let identity = scene.select.body_mut().b.id();
        for expected in oracle["phases"].as_array().unwrap() {
            let op = expected["op"].as_str().unwrap();
            match op {
                "initial" => {}
                "value-b" => context.set_value("b").unwrap(),
                "content-value-label"
                | "selected-b-off"
                | "default-b-on-dirty"
                | "remove-default-b" => scene
                    .select
                    .body_mut()
                    .b
                    .configure(
                        ctx,
                        &context,
                        NativeSelectOptionProps {
                            text: "Blueberry",
                            value: Some("berry"),
                            label: Some("Chosen berry"),
                            selected: (op == "selected-b-off").then_some(false),
                            default_selected: (op == "default-b-on-dirty").then_some(true),
                            ..Default::default()
                        },
                    )
                    .unwrap(),
                "default-c-on" | "default-c-off" => scene
                    .select
                    .body_mut()
                    .c
                    .configure(
                        ctx,
                        &context,
                        NativeSelectOptionProps {
                            default_selected: Some(op == "default-c-on"),
                            ..NativeSelectOptionProps::new("c", "Cherry")
                        },
                    )
                    .unwrap(),
                "reset" => context.reset().unwrap(),
                _ => panic!("unrecognized browser operation {op}"),
            }
            assert_eq!(
                reading(scene.as_mut(), ctx, &events),
                expected["state"],
                "{op}"
            );
            assert_eq!(
                scene.select.body_mut().b.id(),
                identity,
                "reconfiguration preserves the real native option node"
            );
        }
    });
}
#[test]
fn initial_selected_properties_follow_unconnected_html_option_construction() {
    selected_before_layout(false);
}
#[test]
fn equal_live_selected_writes_before_first_layout_keep_default_attributes_live() {
    selected_before_layout(true);
}
fn selected_before_layout(connected: bool) {
    let oracle = oracle();
    for expected in oracle[if connected {
        "before_layout"
    } else {
        "detached"
    }]
    .as_array()
    .unwrap()
    {
        with_build_context(|ctx| {
            let state = NativeSelectState::default();
            state.multiple.set(true);
            let mut scene = scene(ctx, &state, NativeSelectEvents::default());
            let context = scene.select.context();
            let initial = expected["initial"].as_bool().unwrap();
            let a = &mut scene.select.body_mut().a;
            a.configure(
                ctx,
                &context,
                NativeSelectOptionProps {
                    selected: (!connected).then_some(initial),
                    default_selected: Some(initial),
                    ..NativeSelectOptionProps::new("detached", "Detached")
                },
            )
            .unwrap();
            if connected {
                a.set_selected(initial).unwrap();
            }
            a.set_default_selected(!initial).unwrap();
            assert_eq!(
                reading(scene.as_mut(), ctx, &Cell::new(0)),
                expected["state"],
                "connected {connected}, initial default {initial}"
            );
        });
    }
}
#[test]
fn unchanged_default_attribute_does_not_change_a_clean_controlled_selection() {
    let oracle = oracle();
    with_build_context(|ctx| {
        let state =
            NativeSelectState::controlled(State::new(NativeSelectValue::Single(Some("b".into()))));
        let mut scene = scene(ctx, &state, NativeSelectEvents::default());
        standard_options(scene.as_mut(), ctx);
        assert_eq!(
            reading(scene.as_mut(), ctx, &Cell::new(0)),
            oracle["same_default"][0]["state"]
        );
        scene
            .select
            .body_mut()
            .b
            .set_default_selected(false)
            .unwrap();
        assert_eq!(
            reading(scene.as_mut(), ctx, &Cell::new(0)),
            oracle["same_default"][1]["state"]
        );
    });
}
#[test]
fn native_fallback_to_the_same_option_does_not_dirty_its_selected_property() {
    let oracle = oracle();
    with_build_context(|ctx| {
        let state = NativeSelectState::default();
        let mut scene = scene(ctx, &state, NativeSelectEvents::default());
        standard_options(scene.as_mut(), ctx);
        assert_eq!(
            reading(scene.as_mut(), ctx, &Cell::new(0)),
            oracle["fallback_dirtiness"][0]["state"]
        );
        scene.select.body_mut().a.set_selected(false).unwrap();
        state.multiple.set(true);
        scene
            .select
            .body_mut()
            .a
            .set_default_selected(true)
            .unwrap();
        scene
            .select
            .body_mut()
            .a
            .set_default_selected(false)
            .unwrap();
        assert_eq!(
            reading(scene.as_mut(), ctx, &Cell::new(0)),
            oracle["fallback_dirtiness"][1]["state"]
        );
    });
}
