//! Native range input availability is independent of the enabled div Control.
#[path = "support/context.rs"]
mod font_context;
use font_context::with_fonts as with_build_context;
use gfx_ui_shadcn::{
    checkable::ChangeDecision,
    direction::Direction,
    field::{FieldSet, FieldTextProps, GroupKind, LegendVariant},
    gfx_ui::{
        build::{BuildContext, Widget},
        layout::StyleExt,
        prelude::*,
        testing::settled_semantic_snapshot,
        var::StateCell,
    },
    slider::*,
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;
use std::{cell::RefCell, rc::Rc};
#[path = "../src/slider/fixtures.rs"]
mod fixtures;

fn append_slider(
    parent: &gfx_ui_shadcn::gfx_ui::elements::DynChildren,
    theme: Theme,
    state: SliderState,
) -> Rc<RefCell<Option<SliderContext>>> {
    let context = Rc::new(RefCell::new(None));
    let output = context.clone();
    parent
        .handle()
        .push_with::<Slider, _>(move |slider, ctx| {
            slider.configure(
                ctx,
                &theme,
                &state,
                SliderProps::default(),
                Default::default(),
            )?;
            slider.width(px(320.));
            output.replace(Some(slider.context()));
            Ok(())
        })
        .unwrap();
    context
}
fn settle(set: &mut FieldSet, ctx: &mut BuildContext) {
    for _ in 0..64 {
        let generation = ctx.tree.structure_generation();
        let redraw = set.get_base().get_redraw_signal();
        redraw.set(false);
        settled_semantic_snapshot(set, ctx, (600., 400.)).unwrap();
        if generation == ctx.tree.structure_generation() && !redraw.get() {
            return;
        }
    }
    panic!("Nested native fieldset slots failed to settle");
}

#[test]
fn nested_range_inputs_match_official_fieldset_availability_without_disabling_the_root() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/slider-field-cases.json")).unwrap();
    let source: Value =
        serde_json::from_str(include_str!("fixtures/slider-field-browser.json")).unwrap();
    assert_eq!(source["reports"].as_array().unwrap().len(), cases.len() * 4);
    for report in source["reports"].as_array().unwrap() {
        with_build_context(|ctx| {
            let spec = cases
                .iter()
                .find(|case| case["name"] == report["name"])
                .unwrap();
            let (state, _, _, _) = fixtures::fixture(spec);
            let own_disabled = state.disabled.clone();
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
            let inherited = StateCell::new(spec["fieldsetDisabled"].as_bool().unwrap_or(false));
            let mut set = FieldSet::build(ctx).unwrap();
            set.configure(&theme, Some(&inherited), GroupKind::Default);
            let control = append_slider(set.content.as_ref(), theme, state);
            settle(set.as_mut(), ctx);
            let control = control.borrow().as_ref().unwrap().clone();
            for phase in report["phases"].as_array().unwrap() {
                match phase["op"].as_str().unwrap() {
                    "disabled" => own_disabled.set(true),
                    "enabled" => own_disabled.set(false),
                    _ => {}
                }
                settle(set.as_mut(), ctx);
                let expected = &phase["state"];
                let actual = control.form_snapshot(Some("risk")).unwrap();
                assert_eq!(
                    serde_json::to_value(&actual.entries).unwrap(),
                    expected["form"]["entries"],
                    "{}/{}",
                    report["name"],
                    phase["op"]
                );
                let inputs = expected["inputs"].as_array().unwrap();
                let expected_validation = inputs.iter().any(|input| input["willValidate"] == true);
                assert_eq!(
                    actual.will_validate, expected_validation,
                    "{}/{}",
                    report["name"], phase["op"]
                );
                assert_eq!(
                    actual.valid(),
                    expected["form"]["valid"].as_bool().unwrap(),
                    "{}/{}",
                    report["name"],
                    phase["op"]
                );
                let snapshot = control.snapshot().unwrap();
                assert_eq!(
                    snapshot.disabled,
                    expected["props"]["disabled"].as_bool().unwrap(),
                    "fieldset inheritance must not rewrite Root disabled"
                );
                if let Some(input) = inputs.first() {
                    assert_eq!(
                        snapshot.input_disabled,
                        input["effectiveDisabled"].as_bool().unwrap()
                    );
                }
            }
        });
    }
}

#[test]
fn inherited_disabling_is_live_preserves_values_and_retires_replaced_sources() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let old = StateCell::new(false);
        let current = StateCell::new(false);
        let state = SliderState::new(SliderValue::Array(vec![20., 70.]));
        let mut set = FieldSet::build(ctx).unwrap();
        set.configure(&theme, Some(&old), GroupKind::Default);
        let reading = append_slider(set.content.as_ref(), theme.clone(), state.clone());
        settle(set.as_mut(), ctx);
        let reading = reading.borrow().as_ref().unwrap().clone();
        set.configure(&theme, Some(&current), GroupKind::Default);
        old.set(true);
        settle(set.as_mut(), ctx);
        assert!(reading.form_snapshot(Some("risk")).unwrap().will_validate);
        for disabled in [true, false, true, false] {
            current.set(disabled);
            // An event may submit immediately after disabling a fieldset, before another frame.
            assert_eq!(
                reading.form_snapshot(Some("risk")).unwrap().will_validate,
                !disabled
            );
            settle(set.as_mut(), ctx);
            let form = reading.form_snapshot(Some("risk")).unwrap();
            assert_eq!(form.will_validate, !disabled);
            assert_eq!(form.entries.is_empty(), disabled);
            assert!(!state.disabled.get_val());
            assert_eq!(state.value(), Some(SliderValue::Array(vec![20., 70.])));
        }
    });
}

#[test]
fn first_legend_skips_its_own_fieldset_but_not_a_disabled_outer_fieldset() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let outer_disabled = StateCell::new(true);
        let inner_disabled = StateCell::new(false);
        let mut outer = FieldSet::build(ctx).unwrap();
        outer.configure(&theme, Some(&outer_disabled), GroupKind::Default);
        outer.legend.configure(
            &theme,
            FieldTextProps {
                text: "Outer",
                custom: true,
            },
            LegendVariant::Legend,
        );
        let first = append_slider(
            outer.legend.content.as_ref(),
            theme.clone(),
            SliderState::new(SliderValue::Array(vec![20., 70.])),
        );
        let inner_legend = Rc::new(RefCell::new(None));
        let inner_body = Rc::new(RefCell::new(None));
        let legend_output = inner_legend.clone();
        let body_output = inner_body.clone();
        let inner_source = inner_disabled.clone();
        outer
            .content
            .handle()
            .push_with::<FieldSet, _>(move |inner, _| {
                inner.configure(&theme, Some(&inner_source), GroupKind::Default);
                inner.legend.configure(
                    &theme,
                    FieldTextProps {
                        text: "Inner",
                        custom: true,
                    },
                    LegendVariant::Legend,
                );
                legend_output.replace(Some(append_slider(
                    inner.legend.content.as_ref(),
                    theme.clone(),
                    SliderState::new(SliderValue::Array(vec![20., 70.])),
                )));
                body_output.replace(Some(append_slider(
                    inner.content.as_ref(),
                    theme.clone(),
                    SliderState::new(SliderValue::Array(vec![20., 70.])),
                )));
                Ok(())
            })
            .unwrap();
        settle(outer.as_mut(), ctx);
        let first = first.borrow().as_ref().unwrap().clone();
        let legend = inner_legend
            .borrow()
            .as_ref()
            .unwrap()
            .borrow()
            .as_ref()
            .unwrap()
            .clone();
        let body = inner_body
            .borrow()
            .as_ref()
            .unwrap()
            .borrow()
            .as_ref()
            .unwrap()
            .clone();
        assert!(first.form_snapshot(None).unwrap().will_validate);
        assert!(!legend.form_snapshot(None).unwrap().will_validate);
        assert!(!body.form_snapshot(None).unwrap().will_validate);
        outer_disabled.set(false);
        inner_disabled.set(true);
        settle(outer.as_mut(), ctx);
        assert!(first.form_snapshot(None).unwrap().will_validate);
        assert!(legend.form_snapshot(None).unwrap().will_validate);
        assert!(!body.form_snapshot(None).unwrap().will_validate);
    });
}

#[test]
fn published_disability_observers_see_current_input_participation() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let disabled = StateCell::new(false);
        let mut set = FieldSet::build(ctx).unwrap();
        set.configure(&theme, Some(&disabled), GroupKind::Default);
        let reading = append_slider(
            set.content.as_ref(),
            theme,
            SliderState::new(SliderValue::Array(vec![20., 70.])),
        );
        settle(set.as_mut(), ctx);
        let reading = reading.borrow().as_ref().unwrap().clone();
        let published = set.context().disabled.clone();
        let current = published.clone();
        let records = Rc::new(RefCell::new(Vec::new()));
        let output = records.clone();
        let _watch = published.watch(move |_| {
            let form = reading.form_snapshot(Some("risk")).unwrap();
            output
                .borrow_mut()
                .push((current.get_val(), form.entries.is_empty()));
        });
        records.borrow_mut().clear();
        disabled.set(true);
        disabled.set(false);
        assert_eq!(*records.borrow(), [(true, true), (false, false)]);
    });
}

#[test]
fn reversing_disability_from_its_public_observer_keeps_inputs_and_scope_coherent() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let disabled = StateCell::new(false);
        let mut set = FieldSet::build(ctx).unwrap();
        set.configure(&theme, Some(&disabled), GroupKind::Default);
        let reading = append_slider(
            set.content.as_ref(),
            theme,
            SliderState::new(SliderValue::Array(vec![20., 70.])),
        );
        settle(set.as_mut(), ctx);
        let published = set.context().disabled.clone();
        let current = published.clone();
        let source = disabled.clone();
        let _watch = published.watch(move |_| {
            if current.get_val() {
                source.set(false);
            }
        });
        disabled.set(true);
        assert!(!disabled.get_val());
        assert!(!published.get_val());
        assert!(set.content.interaction_handle().is_enabled());
        assert!(
            reading
                .borrow()
                .as_ref()
                .unwrap()
                .form_snapshot(Some("risk"))
                .unwrap()
                .will_validate
        );
    });
}

struct NestedObserverFixture {
    outer: Box<FieldSet>,
    source: StateCell<bool>,
    inner: gfx_ui_shadcn::field::FieldSetContext,
    input: SliderContext,
}
fn nested_observer_fixture(ctx: &mut BuildContext) -> NestedObserverFixture {
    let theme = Theme::default();
    let source = StateCell::new(false);
    let mut outer = FieldSet::build(ctx).unwrap();
    outer.configure(&theme, Some(&source), GroupKind::Default);
    let inner_context = Rc::new(RefCell::new(None));
    let inner_output = inner_context.clone();
    let reading = Rc::new(RefCell::new(None));
    let reading_output = reading.clone();
    outer
        .content
        .handle()
        .push_with::<FieldSet, _>(move |inner, _| {
            inner.configure(&theme, None, GroupKind::Default);
            inner_output.replace(Some(inner.context().clone()));
            reading_output.replace(Some(append_slider(
                inner.content.as_ref(),
                theme.clone(),
                SliderState::new(SliderValue::Array(vec![20., 70.])),
            )));
            Ok(())
        })
        .unwrap();
    settle(outer.as_mut(), ctx);
    let inner = inner_context.borrow().as_ref().unwrap().clone();
    let input = reading
        .borrow()
        .as_ref()
        .unwrap()
        .borrow()
        .as_ref()
        .unwrap()
        .clone();
    NestedObserverFixture {
        outer,
        source,
        inner,
        input,
    }
}

#[test]
fn descendant_notifications_cannot_restore_an_obsolete_parent_value() {
    with_build_context(|ctx| {
        let fixture = nested_observer_fixture(ctx);
        let source = fixture.source.clone();
        let _watch = fixture.inner.disabled.watch(move |disabled| {
            if disabled {
                source.set(false);
            }
        });
        fixture.source.set(true);
        assert!(!fixture.source.get_val());
        assert!(!fixture.outer.context().disabled.get_val());
        assert!(fixture.outer.content.interaction_handle().is_enabled());
        assert!(
            fixture
                .input
                .form_snapshot(Some("risk"))
                .unwrap()
                .will_validate
        );
    });
}

#[test]
fn rebinding_from_a_descendant_notification_retires_the_running_parent_publication() {
    with_build_context(|ctx| {
        let fixture = nested_observer_fixture(ctx);
        let outer = Rc::new(RefCell::new(fixture.outer));
        let target = outer.clone();
        let replacement = StateCell::new(false);
        let replacement_source = replacement.clone();
        let _watch = fixture.inner.disabled.watch(move |disabled| {
            if disabled {
                target.borrow_mut().configure(
                    &Theme::default(),
                    Some(&replacement_source),
                    GroupKind::Default,
                );
            }
        });
        fixture.source.set(true);
        assert!(fixture.source.get_val());
        assert!(!replacement.get_val());
        assert!(!outer.borrow().context().disabled.get_val());
        assert!(outer.borrow().content.interaction_handle().is_enabled());
        assert!(
            fixture
                .input
                .form_snapshot(Some("risk"))
                .unwrap()
                .will_validate
        );
    });
}
