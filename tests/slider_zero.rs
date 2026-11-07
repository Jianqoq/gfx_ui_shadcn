//! The official clamp uses ECMAScript min/max: equal signed zeros have defined signs.
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        layout::StyleExt,
        prelude::*,
        semantics::{AutomationSnapshot, AutomationValue, SemanticRole},
        testing::with_build_context,
        var::State,
    },
    slider::{Slider, SliderEvents, SliderProps, SliderScale, SliderState, SliderValue},
    theme::Theme,
};

#[test]
fn scalar_clamping_preserves_ecmascript_zero_signs_in_actual_numeric_thumbs() {
    for (value, min, max, expected) in [
        (-0.0_f64, 0.0, 100.0, 0.0_f64),
        (0.0, -0.0, 100.0, 0.0),
        (0.0, -100.0, -0.0, -0.0),
        (-0.0, -100.0, 0.0, -0.0),
    ] {
        with_build_context(|ctx| {
            let state = SliderState::new(SliderValue::Scalar(value));
            let scale = SliderScale {
                min,
                max,
                ..Default::default()
            };
            assert_eq!(
                SliderValue::Scalar(value).values(scale).unwrap()[0].to_bits(),
                expected.to_bits(),
                "the numeric value algorithm differs before model/semantic publication"
            );
            state.scale.set(scale);
            let mut slider = Slider::build(ctx).unwrap();
            slider
                .configure(
                    ctx,
                    &Theme::default(),
                    &state,
                    SliderProps::default(),
                    SliderEvents::default(),
                )
                .unwrap();
            slider.width(px(320.));
            let snapshot = frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
            let values: Vec<_> = snapshot
                .nodes
                .iter()
                .filter(|node| node.role == SemanticRole::Slider)
                .map(|node| match node.value {
                    Some(AutomationValue::Number(value)) => value.to_bits(),
                    ref value => panic!("Missing real numeric thumb: {value:?}"),
                })
                .collect();
            assert_eq!(
                values,
                vec![expected.to_bits(); 2],
                "wrong zero sign after clamping raw={:016x}, min={:016x}, max={:016x}",
                value.to_bits(),
                min.to_bits(),
                max.to_bits()
            );
            let Some(SliderValue::Scalar(raw)) = state.value() else {
                panic!("Changed raw value shape")
            };
            assert_eq!(
                raw.to_bits(),
                value.to_bits(),
                "clamping rewrote the authored property"
            );
        });
    }
}

#[test]
fn array_values_keep_both_zero_signs_instead_of_using_scalar_clamping() {
    let source = SliderValue::Array(vec![-0., 0.]);
    let values = source.values(SliderScale::default()).unwrap();
    assert_eq!(
        values
            .iter()
            .map(|value| value.to_bits())
            .collect::<Vec<_>>(),
        vec![(-0.0_f64).to_bits(), 0.0_f64.to_bits()]
    );
    with_build_context(|ctx| {
        let state = SliderState::controlled(State::new(source));
        let mut slider = Slider::build(ctx).unwrap();
        slider
            .configure(
                ctx,
                &Theme::default(),
                &state,
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        slider.width(px(320.));
        let read = |snapshot: &AutomationSnapshot| {
            snapshot
                .nodes
                .iter()
                .filter(|node| node.role == SemanticRole::Slider)
                .map(|node| match node.value {
                    Some(AutomationValue::Number(value)) => (node.id, value.to_bits()),
                    ref value => panic!("Missing numeric array thumb: {value:?}"),
                })
                .collect::<Vec<_>>()
        };
        let first = frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
        let original = read(&first);
        assert_eq!(original.len(), 2);
        for values in [[0.0_f64, -0.0], [-0.0, 0.0], [0.0, 0.0]] {
            state.set_value(SliderValue::Array(values.to_vec()));
            let next = frames::idle(slider.as_mut(), ctx, (400., 100.)).unwrap();
            let actual = read(&next);
            assert_eq!(
                actual.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
                original.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
                "zero updates remounted the controls"
            );
            assert_eq!(
                actual.iter().map(|(_, bits)| *bits).collect::<Vec<_>>(),
                values
                    .iter()
                    .map(|value| value.to_bits())
                    .collect::<Vec<_>>(),
                "cached numeric metadata lost a zero sign change"
            );
        }
    });
}
