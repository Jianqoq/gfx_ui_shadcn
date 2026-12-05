//! Root hidden inputs and triggers have independent physical HTML FieldSet ancestry.
#[path = "support/context.rs"]
mod font_context;
#[path = "support/frames.rs"]
mod frames;
use font_context::with_fonts as with_build_context;
use gfx_ui_shadcn::{
    field::{FieldSet, GroupKind},
    form::{FieldProps, Form},
    gfx_ui::{
        build::{BuildContext, InteractionHandle, Widget},
        elements::Rect,
        macros::component,
        var::StateCell,
    },
    select::{
        Select, SelectContext, SelectEvents, SelectSelection, SelectState, SelectTrigger,
        SelectTriggerProps,
    },
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc};
#[component(hierarchy:root {form {outside outer}})]
struct Host {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    outside: Select,
    #[child]
    outer: FieldSet,
}
fn setup(ctx: &mut BuildContext, disabled: &StateCell<bool>) -> Box<Host> {
    let mut host = Host::build(ctx).unwrap();
    host.form
        .configure(ctx, Default::default(), Default::default())
        .unwrap();
    host.outer
        .configure(&Theme::default(), Some(disabled), GroupKind::Default);
    host
}
#[test]
fn select_hidden_input_inherits_disabled_fieldset_without_overwriting_root_state() {
    with_build_context(|ctx| {
        let inherited = StateCell::new(false);
        let mut host = setup(ctx, &inherited);
        let state =
            SelectState::single_with(Some("b".to_owned()), |value: &String| value.to_uppercase());
        state.required.set(true);
        let source = state.clone();
        let form = host.form.context();
        let owner = form.clone();
        let saved = Rc::new(RefCell::new(None::<SelectContext>));
        let reader = saved.clone();
        host.outer
            .content
            .handle()
            .push_with::<Select, _>(move |root, ctx| {
                root.configure(ctx, &source, SelectEvents::default())?;
                owner.bind(
                    ctx,
                    root.as_ref(),
                    FieldProps {
                        name: Some("fruit"),
                    },
                )?;
                reader.replace(Some(root.context()));
                Ok(())
            })
            .unwrap();
        frames::idle(host.as_mut(), ctx, (600., 540.)).unwrap();
        assert_eq!(
            form.data(ctx).unwrap().entries,
            [("fruit".into(), "b".into())]
        );
        inherited.set(true);
        frames::idle(host.as_mut(), ctx, (600., 540.)).unwrap();
        assert!(!state.disabled.get_val());
        assert!(form.data(ctx).unwrap().entries.is_empty());
        state.value.set(SelectSelection::Single(None));
        assert!(form.check_validity(ctx).unwrap());
        assert!(
            !saved
                .borrow()
                .as_ref()
                .unwrap()
                .form_snapshot(Some("fruit"))
                .unwrap()
                .will_validate
        );
        inherited.set(false);
        frames::idle(host.as_mut(), ctx, (600., 540.)).unwrap();
        assert!(!form.check_validity(ctx).unwrap());
    });
}
#[test]
fn a_trigger_can_be_native_disabled_while_its_root_input_remains_successful() {
    with_build_context(|ctx| {
        let inherited = StateCell::new(true);
        let mut host = setup(ctx, &inherited);
        let state =
            SelectState::single_with(Some("b".to_owned()), |value: &String| value.to_uppercase());
        host.outside
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let owner = host.outside.context();
        let form = host.form.context();
        form.bind(
            ctx,
            host.outside.as_ref(),
            FieldProps {
                name: Some("fruit"),
            },
        )
        .unwrap();
        let handle = Rc::new(RefCell::new(None::<InteractionHandle>));
        let output = handle.clone();
        host.outer
            .content
            .handle()
            .push_with::<SelectTrigger, _>(move |trigger, ctx| {
                trigger.configure(
                    ctx,
                    &Theme::default(),
                    &owner,
                    SelectTriggerProps::default(),
                )?;
                output.replace(Some(trigger.interaction_handle()));
                Ok(())
            })
            .unwrap();
        frames::idle(host.as_mut(), ctx, (600., 540.)).unwrap();
        assert!(!handle.borrow().as_ref().unwrap().is_enabled());
        assert_eq!(
            form.data(ctx).unwrap().entries,
            [("fruit".into(), "b".into())]
        );
        assert!(!state.disabled.get_val());
        inherited.set(false);
        frames::idle(host.as_mut(), ctx, (600., 540.)).unwrap();
        assert!(handle.borrow().as_ref().unwrap().is_enabled());
    });
}

#[component(hierarchy:root {check})]
struct Probe {
    #[child]
    root: Rect,
    #[child]
    check: gfx_ui_shadcn::checkbox::Checkbox,
}
#[test]
fn a_checkbox_in_select_portal_does_not_inherit_the_select_owners_fieldset() {
    with_build_context(|ctx| {
        let inherited = StateCell::new(true);
        let mut host = setup(ctx, &inherited);
        let state =
            SelectState::single_with(Some("b".to_owned()), |value: &String| value.to_uppercase());
        state.open.set(true);
        let saved = Rc::new(RefCell::new(
            None::<gfx_ui_shadcn::checkable::CheckableContext>,
        ));
        let output = saved.clone();
        host.outer
            .content
            .handle()
            .push_with::<Select, _>(move |select, ctx| {
                select.configure(ctx, &state, SelectEvents::default())?;
                let output = output.clone();
                select.set_content::<Probe, _>(
                    ctx,
                    &Theme::default(),
                    gfx_ui_shadcn::select::SelectContentProps {
                        viewport: Some(StateCell::new((600., 540.))),
                        ..Default::default()
                    },
                    move |popup, ctx, _| {
                        popup.body_mut().check.configure(
                            ctx,
                            &Theme::default(),
                            &gfx_ui_shadcn::checkable::CheckableState::default(),
                            gfx_ui_shadcn::checkbox::CheckboxProps {
                                accessible_name: "Portal probe",
                                ..Default::default()
                            },
                            Default::default(),
                        )?;
                        output.replace(Some(popup.body_mut().check.context()));
                        Ok(())
                    },
                )?;
                Ok(())
            })
            .unwrap();
        frames::idle(host.as_mut(), ctx, (600., 540.)).unwrap();
        let context = saved
            .borrow()
            .clone()
            .expect("the real lazy native content was mounted");
        assert!(
            !context.snapshot().unwrap().input_disabled,
            "a portal changes physical DOM ancestry, not logical ownership"
        );
    });
}

#[path = "../examples/support/select_fieldset_fixture.rs"]
mod fixture;
use serde_json::{Value, json};
#[test]
fn official_select_fieldset_fixture_is_complete_and_hash_verified() {
    use sha2::{Digest, Sha256};
    let source: Value =
        serde_json::from_str(include_str!("fixtures/select-fieldset-browser.json")).unwrap();
    let reports = source["reports"].as_array().unwrap();
    assert_eq!(reports.len(), 96);
    assert_eq!(
        reports
            .iter()
            .map(|r| r["phases"].as_array().unwrap().len())
            .sum::<usize>(),
        1344
    );
    for (path, hash) in source["sources"].as_object().unwrap() {
        let content =
            std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(content)),
            hash.as_str().unwrap(),
            "{path}"
        );
    }
}
#[test]
fn native_select_matches_independent_root_trigger_and_portal_fieldset_scopes() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/select-fieldset-browser.json")).unwrap();
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/select-fieldset-cases.json")).unwrap();
    for report in source["reports"].as_array().unwrap() {
        with_build_context(|ctx| {
            let theme = Theme::new(
                if report["mode"] == "dark" {
                    gfx_ui_shadcn::theme::Mode::Dark
                } else {
                    gfx_ui_shadcn::theme::Mode::Light
                },
                if report["style"] == "vega" {
                    gfx_ui_shadcn::style::Style::Vega
                } else {
                    gfx_ui_shadcn::style::Style::Nova
                },
            );
            let spec = cases.iter().find(|s| s["name"] == report["name"]).unwrap();
            let mut host = fixture::Case::build(ctx).unwrap();
            host.configure(ctx, &theme, spec).unwrap();
            for phase in report["phases"].as_array().unwrap() {
                let op = phase["op"].as_str().unwrap();
                host.fixture.apply(op).unwrap();
                let snapshot = frames::idle(host.as_mut(), ctx, (600., 540.)).unwrap();
                let s = &phase["state"];
                let native_disabled = s["trigger"]["nativeDisabled"].as_bool().unwrap();
                let aria_disabled = s["trigger"]["ariaDisabled"].as_bool().unwrap();
                let trigger = snapshot.unique_node_by_automation_id("trigger").unwrap();
                assert_eq!(trigger.disabled, native_disabled || aria_disabled);
                assert_eq!(
                    trigger.focusable, !native_disabled,
                    "{}/{}/{}/{} programmatic focus",
                    report["style"], report["mode"], report["name"], op
                );
                let expected = json!({"disabled":s["input"]["disabled"],"inputDisabled":s["input"]["inputDisabled"],
                    "snapshot":{"entries":s["form"]["entries"],"willValidate":s["input"]["willValidate"],"valueMissing":s["input"]["valueMissing"],"valid":s["input"]["valid"]},
                    "triggerEnabled":!native_disabled,"probe":s["probe"],"form":s["form"]});
                assert_eq!(
                    host.fixture.read(ctx, &host.form.context()).unwrap(),
                    expected,
                    "{}/{}/{}/{}",
                    report["style"],
                    report["mode"],
                    report["name"],
                    op
                );
                assert_eq!(
                    host.fixture.state.disabled.get_val(),
                    s["state"]["own"].as_bool().unwrap()
                );
            }
        });
    }
}

#[test]
fn serialization_cannot_return_an_entry_after_disabling_its_native_input_scope() {
    with_build_context(|ctx| {
        let inherited = StateCell::new(false);
        let disabled = inherited.clone();
        let mut host = setup(ctx, &inherited);
        let armed = Rc::new(std::cell::Cell::new(false));
        let callback = armed.clone();
        let state =
            SelectState::single_with(Some("b".to_owned()), |value: &String| value.to_uppercase())
                .with_submission(move |value| {
                    if callback.replace(false) {
                        disabled.set(true);
                    }
                    value.clone()
                });
        let original = state.clone();
        let form = host.form.context();
        let owner = form.clone();
        host.outer
            .content
            .handle()
            .push_with::<Select, _>(move |select, ctx| {
                select.configure(ctx, &state, SelectEvents::default())?;
                owner.bind(
                    ctx,
                    select.as_ref(),
                    FieldProps {
                        name: Some("fruit"),
                    },
                )?;
                Ok(())
            })
            .unwrap();
        frames::idle(host.as_mut(), ctx, (600., 540.)).unwrap();
        armed.set(true);
        assert!(form.data(ctx).unwrap().entries.is_empty());
        assert!(inherited.get_val());
        assert!(!original.disabled.get_val());
    });
}
