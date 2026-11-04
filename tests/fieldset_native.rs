//! Source-derived native input/textarea/button availability, independent of ancestor hit gates.
#[path = "support/context.rs"]
mod font_context;
use font_context::with_fonts as with_build_context;
use gfx_ui_shadcn::{
    button::{Button, ButtonProps},
    field::{FieldSet, FieldTextProps, GroupKind, LegendVariant},
    form::{FieldProps, Form, FormContext},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{DynChildren, Rect},
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::settled_semantic_snapshot,
        var::StateCell,
    },
    input::{Input, InputProps, InputState},
    style::Style,
    textarea::{Textarea, TextareaProps},
    theme::{Mode, Theme},
};
use serde_json::Value;
use std::{cell::RefCell, rc::Rc};

#[component(hierarchy:root {outer})]
struct Scene {
    #[child]
    root: Form,
    #[child]
    outer: FieldSet,
}
#[component(hierarchy:root {input textarea button})]
struct Controls {
    #[child]
    root: Rect,
    #[child]
    input: Input,
    #[child]
    textarea: Textarea,
    #[child]
    button: Button,
}
struct Reading {
    name: String,
    disabled: Box<dyn Fn() -> bool>,
}
type Readings = Rc<RefCell<Vec<Reading>>>;

fn append_controls(
    parent: &DynChildren,
    owner: FormContext,
    theme: Theme,
    own: StateCell<bool>,
    value: &'static str,
    prefix: &'static str,
    readings: Readings,
) {
    parent
        .handle()
        .push_with::<Controls, _>(move |controls, ctx| {
            controls.root.flex_direction(flex_column()).width(px(320.));
            let text_state = || InputState {
                disabled: own.clone(),
                required: StateCell::new(true),
                ..InputState::new(value)
            };
            let name = format!("{prefix}-input");
            controls.input.configure(
                ctx,
                &theme,
                &text_state(),
                InputProps {
                    accessible_name: &name,
                    ..Default::default()
                },
                Default::default(),
            )?;
            owner.bind(
                ctx,
                controls.input.as_ref(),
                FieldProps { name: Some(&name) },
            )?;
            let handle = controls.input.root.interaction_handle();
            readings.borrow_mut().push(Reading {
                name,
                disabled: Box::new(move || !handle.is_enabled()),
            });
            let name = format!("{prefix}-textarea");
            controls.textarea.configure(
                ctx,
                &theme,
                &text_state(),
                TextareaProps {
                    accessible_name: &name,
                    ..Default::default()
                },
                Default::default(),
            )?;
            owner.bind(
                ctx,
                controls.textarea.as_ref(),
                FieldProps { name: Some(&name) },
            )?;
            let handle = controls.textarea.root.interaction_handle();
            readings.borrow_mut().push(Reading {
                name,
                disabled: Box::new(move || !handle.is_enabled()),
            });
            let name = format!("{prefix}-button");
            controls.button.configure(
                ctx,
                &theme,
                ButtonProps {
                    label: &name,
                    disabled: Some(&own),
                    ..Default::default()
                },
                Default::default(),
            )?;
            let handle = controls.button.root.interaction_handle();
            readings.borrow_mut().push(Reading {
                name,
                disabled: Box::new(move || !handle.is_enabled()),
            });
            Ok(())
        })
        .unwrap();
}
fn settle(scene: &mut Scene, ctx: &mut BuildContext) {
    for _ in 0..64 {
        let generation = ctx.tree.structure_generation();
        let redraw = scene.get_base().get_redraw_signal();
        redraw.set(false);
        settled_semantic_snapshot(scene, ctx, (600., 900.)).unwrap();
        if generation == ctx.tree.structure_generation() && !redraw.get() {
            return;
        }
    }
    panic!("Native fieldset scene did not settle");
}
fn scene(
    ctx: &mut BuildContext,
    theme: Theme,
    own: StateCell<bool>,
    inner: StateCell<bool>,
    outer: StateCell<bool>,
    value: &'static str,
) -> (Box<Scene>, Readings) {
    let readings = Readings::default();
    let mut scene = Scene::build(ctx).unwrap();
    scene
        .root
        .configure(ctx, Default::default(), Default::default())
        .unwrap();
    scene
        .outer
        .configure(&theme, Some(&outer), GroupKind::Default);
    let owner = scene.root.context();
    let output = readings.clone();
    scene
        .outer
        .content
        .handle()
        .push_with::<FieldSet, _>(move |set, _| {
            set.configure(&theme, Some(&inner), GroupKind::Default);
            set.legend.configure(
                &theme,
                FieldTextProps {
                    custom: true,
                    ..Default::default()
                },
                LegendVariant::Legend,
            );
            append_controls(
                set.legend.content.as_ref(),
                owner.clone(),
                theme.clone(),
                own.clone(),
                value,
                "legend",
                output.clone(),
            );
            append_controls(
                set.content.as_ref(),
                owner.clone(),
                theme.clone(),
                own.clone(),
                value,
                "body",
                output.clone(),
            );
            Ok(())
        })
        .unwrap();
    settle(scene.as_mut(), ctx);
    assert_eq!(readings.borrow().len(), 6);
    (scene, readings)
}
#[test]
fn native_control_fixture_has_all_source_states_and_hash_verified_sources() {
    use sha2::{Digest, Sha256};
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/field-native-browser.json")).unwrap();
    let reports = fixture["reports"].as_array().unwrap();
    assert_eq!(reports.len(), 8);
    assert_eq!(
        reports
            .iter()
            .map(|r| r["phases"].as_array().unwrap().len())
            .sum::<usize>(),
        72
    );
    let sources = fixture["sources"].as_object().unwrap();
    assert!(sources.contains_key("upstream/base/input.tsx"));
    assert!(sources.contains_key("upstream/base/textarea.tsx"));
    assert!(sources.contains_key("upstream/base/button.tsx"));
    for (path, expected) in sources {
        let bytes =
            std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(bytes)),
            expected.as_str().unwrap(),
            "{path}"
        );
    }
}
#[test]
fn native_controls_match_official_own_inherited_and_first_legend_disablements() {
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/field-native-browser.json")).unwrap();
    for report in fixture["reports"].as_array().unwrap() {
        with_build_context(|ctx| {
            let theme = Theme::default();
            theme.style.set(if report["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            });
            theme.set_mode(if report["mode"] == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            });
            let own = StateCell::new(false);
            let inner = StateCell::new(false);
            let outer = StateCell::new(false);
            let value = if report["name"] == "filled" {
                "Alpha"
            } else {
                ""
            };
            let (mut scene, readings) =
                scene(ctx, theme, own.clone(), inner.clone(), outer.clone(), value);
            for phase in report["phases"].as_array().unwrap() {
                let expected = &phase["state"];
                own.set(expected["state"]["own"].as_bool().unwrap());
                inner.set(expected["state"]["fieldset"].as_bool().unwrap());
                outer.set(expected["state"]["outer"].as_bool().unwrap());
                settle(scene.as_mut(), ctx);
                let owner = scene.root.context();
                assert_eq!(
                    serde_json::to_value(owner.data(ctx).unwrap().entries).unwrap(),
                    expected["form"]["entries"],
                    "{}/{}/{} FormData",
                    report["style"],
                    report["name"],
                    phase["op"]
                );
                assert_eq!(
                    owner.check_validity(ctx).unwrap(),
                    expected["form"]["valid"].as_bool().unwrap(),
                    "{}/{}/{} validity",
                    report["style"],
                    report["name"],
                    phase["op"]
                );
                for reading in readings.borrow().iter() {
                    let control = expected["controls"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|c| c["name"] == reading.name)
                        .unwrap();
                    assert_eq!(
                        (reading.disabled)(),
                        control["effectiveDisabled"].as_bool().unwrap(),
                        "{} {}",
                        phase["op"],
                        reading.name
                    );
                }
                assert_eq!(
                    own.get_val(),
                    expected["state"]["own"].as_bool().unwrap(),
                    "Inherited state must not mutate authored disabled"
                );
            }
        });
    }
}
#[test]
fn fieldset_changes_reach_form_entries_and_validation_before_another_frame() {
    with_build_context(|ctx| {
        let own = StateCell::new(false);
        let inner = StateCell::new(false);
        let outer = StateCell::new(false);
        let (scene, _) = scene(
            ctx,
            Theme::default(),
            own.clone(),
            inner.clone(),
            outer.clone(),
            "",
        );
        let owner = scene.root.context();
        assert_eq!(owner.data(ctx).unwrap().entries.len(), 4);
        assert!(!owner.check_validity(ctx).unwrap());
        inner.set(true);
        assert_eq!(
            owner.data(ctx).unwrap().entries.len(),
            2,
            "First legend remains successful; the body must be omitted immediately"
        );
        outer.set(true);
        assert!(owner.data(ctx).unwrap().entries.is_empty());
        assert!(owner.check_validity(ctx).unwrap());
        assert!(!own.get_val());
        inner.set(false);
        assert!(
            owner.data(ctx).unwrap().entries.is_empty(),
            "An enabled nested fieldset cannot override a disabled ancestor"
        );
        outer.set(false);
        assert_eq!(owner.data(ctx).unwrap().entries.len(), 4);
        assert!(!owner.check_validity(ctx).unwrap());
    });
}
