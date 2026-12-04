//! Native projection against actual Base UI Control/Thumb scopes.
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    direction::{Direction, DirectionProvider, DirectionScope},
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::{AutomationBounds, SemanticRole},
        testing::with_build_context,
        var::{State, StateCell},
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    slider::{Slider, SliderOrientation, SliderProps, SliderState, SliderValue},
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;

#[component(hierarchy:root {inline {provider}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    inline: LayoutDirectionProvider,
    #[child]
    provider: DirectionProvider<Slider>,
}

fn geometry(bounds: AutomationBounds) -> [f32; 4] {
    [bounds.x, bounds.y, bounds.width, bounds.height]
}

fn compare(actual: [f32; 4], expected: &Value, context: &str) {
    let expected = expected.as_array().unwrap();
    for (value, source) in actual.into_iter().zip(expected) {
        let source = source.as_f64().unwrap();
        assert!(
            (f64::from(value) - source).abs() < 0.03,
            "{context}: {value} vs {source}"
        );
    }
}

fn configured_scene(
    ctx: &mut BuildContext,
    theme: &Theme,
    state: &SliderState,
    control: &StateCell<Direction>,
) -> Box<Scene> {
    let mut scene = Scene::build(ctx).unwrap();
    let vertical = state.orientation.get_val() == SliderOrientation::Vertical;
    scene
        .root
        .display(gfx_ui::lib::taffy::Display::Block)
        .width(pct(100.))
        .height(pct(100.));
    scene.provider.configure(ctx, Some(control)).unwrap();
    let slider = &mut scene.provider.root;
    slider
        .configure(
            ctx,
            theme,
            state,
            SliderProps::default(),
            Default::default(),
        )
        .unwrap();
    slider
        .position(absolute())
        .inset_left(px(40.))
        .inset_top(px(40.))
        .width(px(if vertical { 32. } else { 240. }));
    if vertical {
        slider.height(px(160.));
    }
    slider.control_mut().automation_id("control");
    slider.indicator_mut().automation_id("range");
    scene
}

#[test]
fn independently_scoped_thumbs_match_source_geometry_without_remounting() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/slider-direction-browser.json")).unwrap();
    let mut states = 0;
    for report in source["reports"].as_array().unwrap() {
        with_build_context(|ctx| {
            let state = SliderState::controlled(State::new(SliderValue::Array(vec![25., 75.])));
            if report["orientation"] == "vertical" {
                state.orientation.set(SliderOrientation::Vertical);
            }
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
            let control = StateCell::new(Direction::Rtl);
            let first = StateCell::new(Direction::Ltr);
            let mut scene = configured_scene(ctx, &theme, &state, &control);
            let (original, flipped, local_override) = if report["css"] == "rtl" {
                (LayoutDirection::Rtl, LayoutDirection::Ltr, Direction::Rtl)
            } else {
                (LayoutDirection::Ltr, LayoutDirection::Rtl, Direction::Ltr)
            };
            let inline = StateCell::new(original);
            scene.inline.configure(ctx, &inline).unwrap();
            assert!(scene.provider.root.thumb_direction_target(0).is_none());
            let initial = frames::idle(scene.as_mut(), ctx, (400., 260.)).unwrap();
            let ids: Vec<_> = initial
                .nodes
                .iter()
                .filter(|node| node.role == SemanticRole::Slider)
                .map(|node| node.id)
                .collect();
            let scope = DirectionScope::new(ctx, scene.root.as_ref()).unwrap();
            scope.configure(ctx, Some(&first)).unwrap();
            let target = scene.provider.root.thumb_direction_target(0).unwrap();
            scope.add_target(ctx, &target).unwrap();
            let generation = ctx.tree.structure_generation();

            for phase in report["phases"].as_array().unwrap() {
                match phase["label"].as_str().unwrap() {
                    "first-switch" => first.set(Direction::Rtl),
                    "second-switch" => control.set(Direction::Ltr),
                    "track-rtl" => control.set(Direction::Rtl),
                    "ancestor-flip" => inline.set(flipped),
                    "local-override" => state.css_direction.set(Some(local_override)),
                    "local-reset" => state.css_direction.set(None),
                    "ancestor-restore" => inline.set(original),
                    _ => {}
                }
                let thumbs = phase["thumbs"].as_array().unwrap();
                state.set_value(SliderValue::Array(
                    thumbs
                        .iter()
                        .map(|thumb| thumb["value"].as_f64().unwrap())
                        .collect(),
                ));
                let snapshot = frames::idle(scene.as_mut(), ctx, (400., 260.)).unwrap();
                let label = format!(
                    "{}/{}/{}/{}",
                    report["style"], report["mode"], report["css"], phase["label"]
                );
                let direction = if phase["direction"] == "rtl" {
                    Direction::Rtl
                } else {
                    Direction::Ltr
                };
                assert_eq!(
                    scene
                        .provider
                        .root
                        .context()
                        .snapshot()
                        .unwrap()
                        .css_direction,
                    direction,
                    "{label}"
                );
                for name in ["control", "range"] {
                    compare(
                        geometry(snapshot.unique_node_by_automation_id(name).unwrap().bounds),
                        &phase[name],
                        &format!("{label}/{name}"),
                    );
                }
                let nodes: Vec<_> = snapshot
                    .nodes
                    .iter()
                    .filter(|node| node.role == SemanticRole::Slider)
                    .collect();
                assert_eq!(nodes.iter().map(|node| node.id).collect::<Vec<_>>(), ids);
                for (index, (node, wanted)) in nodes.into_iter().zip(thumbs).enumerate() {
                    compare(
                        geometry(node.bounds),
                        &wanted["box"],
                        &format!("{label}/thumb-{index}"),
                    );
                }
                assert_eq!(ctx.tree.structure_generation(), generation);
                states += 1;
            }
        });
    }
    assert_eq!(states, 156);
}

#[test]
fn live_inline_sources_resolve_before_the_next_frame_and_retire_when_replaced() {
    with_build_context(|ctx| {
        // LayoutDirectionProvider and Slider alias the same physical root in this composition.
        let mut slider = LayoutDirectionProvider::<Slider>::build(ctx).unwrap();
        let state = SliderState::new(SliderValue::Array(vec![25., 75.]));
        let previous = StateCell::new(LayoutDirection::Rtl);
        slider.configure(ctx, &previous).unwrap();
        slider
            .root
            .configure(
                ctx,
                &Theme::default(),
                &state,
                SliderProps::default(),
                Default::default(),
            )
            .unwrap();
        frames::idle(slider.as_mut(), ctx, (400., 260.)).unwrap();
        let context = slider.root.context();
        let direction = || context.snapshot().unwrap().css_direction;
        assert_eq!(direction(), Direction::Rtl);

        state.css_direction.set(Some(Direction::Ltr));
        assert_eq!(direction(), Direction::Ltr);
        previous.set(LayoutDirection::Ltr);
        previous.set(LayoutDirection::Rtl);
        assert_eq!(direction(), Direction::Ltr);
        state.css_direction.set(None);
        assert_eq!(direction(), Direction::Rtl);

        let replacement = StateCell::new(LayoutDirection::Ltr);
        slider.configure(ctx, &replacement).unwrap();
        assert_eq!(direction(), Direction::Ltr);
        previous.set(LayoutDirection::Ltr);
        previous.set(LayoutDirection::Rtl);
        assert_eq!(direction(), Direction::Ltr);
        replacement.set(LayoutDirection::Rtl);
        assert_eq!(direction(), Direction::Rtl);
    });
}

#[test]
fn a_thumb_direction_target_cannot_attach_to_another_window_or_a_replacement_thumb() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let control = StateCell::new(Direction::Rtl);
        let state = SliderState::controlled(State::new(SliderValue::Array(vec![25., 75.])));
        let mut scene = configured_scene(ctx, &theme, &state, &control);
        frames::idle(scene.as_mut(), ctx, (400., 260.)).unwrap();
        let scope = DirectionScope::new(ctx, scene.root.as_ref()).unwrap();
        let retiring = scene.provider.root.thumb_direction_target(1).unwrap();
        scope.add_target(ctx, &retiring).unwrap();
        scope.remove_target(ctx, &retiring).unwrap();
        scope.add_target(ctx, &retiring).unwrap();
        with_build_context(|foreign| {
            let owner = Rect::build(foreign).unwrap();
            let foreign_scope = DirectionScope::new(foreign, owner.as_ref()).unwrap();
            assert!(foreign_scope.add_target(foreign, &retiring).is_err());
        });

        state.set_value(SliderValue::Array(vec![25.]));
        frames::idle(scene.as_mut(), ctx, (400., 260.)).unwrap();
        assert!(scene.provider.root.thumb_direction_target(1).is_none());
        assert!(scope.add_target(ctx, &retiring).is_err());

        state.set_value(SliderValue::Array(vec![25., 75.]));
        frames::idle(scene.as_mut(), ctx, (400., 260.)).unwrap();
        assert!(scope.remove_target(ctx, &retiring).is_err());
        let replacement = scene.provider.root.thumb_direction_target(1).unwrap();
        scope.add_target(ctx, &replacement).unwrap();
    });
}
