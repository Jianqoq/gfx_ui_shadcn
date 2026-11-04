//! A radio's hidden input inherits its own HTML FieldSet ancestry, independently of its span.
#[path = "support/context.rs"]
mod font_context;
#[path = "support/frames.rs"]
mod frames;
use font_context::with_fonts as with_build_context;
use gfx_ui_shadcn::{
    field::{FieldSet, FieldTextProps, GroupKind, LegendVariant},
    form::{FieldProps, Form, FormContext},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        macros::component,
        var::StateCell,
    },
    radio_group::{
        RadioGroup, RadioGroupContext, RadioGroupEvents, RadioGroupItem, RadioGroupItemProps,
        RadioGroupItemState, RadioGroupProps, RadioGroupState,
    },
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc};
#[component(hierarchy:root {form {set}})]
struct Host {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    set: FieldSet,
}
fn item(
    group: &RadioGroupContext,
    value: &'static str,
    parent: gfx_ui_shadcn::gfx_ui::elements::DynChildrenHandle,
) {
    let group = group.clone();
    parent
        .push_with::<RadioGroupItem, _>(move |item, ctx| {
            item.configure(
                ctx,
                &Theme::default(),
                &RadioGroupItemState::default(),
                RadioGroupItemProps {
                    group: Some(&group),
                    ..RadioGroupItemProps::new(value.to_owned())
                },
            )
        })
        .unwrap();
}
fn bind(group: &RadioGroup, ctx: &mut BuildContext, form: &FormContext) {
    form.bind(
        ctx,
        group,
        FieldProps {
            name: Some("account"),
        },
    )
    .unwrap();
}
#[test]
fn a_disabled_fieldset_excludes_radio_inputs_without_changing_the_authored_group() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        host.form
            .configure(ctx, Default::default(), Default::default())
            .unwrap();
        let inherited = StateCell::new(false);
        host.set
            .configure(&Theme::default(), Some(&inherited), GroupKind::Default);
        let state = RadioGroupState::new(Some("b".to_owned()));
        state.required.set(true);
        let source = state.clone();
        let form = host.form.context();
        let target = form.clone();
        let saved = Rc::new(RefCell::new(None));
        let group = saved.clone();
        host.set
            .content
            .handle()
            .push_with::<RadioGroup, _>(move |root, ctx| {
                root.configure(
                    ctx,
                    &Theme::default(),
                    &source,
                    RadioGroupProps {
                        name: Some("account"),
                        ..Default::default()
                    },
                    RadioGroupEvents::default(),
                )?;
                let owner = root.context();
                item(&owner, "a", root.handle());
                item(&owner, "b", root.handle());
                bind(root, ctx, &target);
                group.replace(Some(owner));
                Ok(())
            })
            .unwrap();
        frames::idle(host.as_mut(), ctx, (400., 300.)).unwrap();
        assert_eq!(
            form.data(ctx).unwrap().entries,
            [("account".into(), "b".into())]
        );
        inherited.set(true);
        frames::idle(host.as_mut(), ctx, (400., 300.)).unwrap();
        assert!(
            !state.disabled.get_val(),
            "HTML inheritance must not write the application-owned property"
        );
        assert!(form.data(ctx).unwrap().entries.is_empty());
        assert!(saved.borrow().as_ref().unwrap().submission().is_none());
        state.value.set(None);
        assert!(
            form.check_validity(ctx).unwrap(),
            "inherited disabled inputs are barred from validation"
        );
        inherited.set(false);
        frames::idle(host.as_mut(), ctx, (400., 300.)).unwrap();
        assert!(!form.check_validity(ctx).unwrap());
    });
}

#[test]
fn radio_inputs_in_one_group_obey_each_items_first_legend_and_outer_fieldset() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        host.form
            .configure(ctx, Default::default(), Default::default())
            .unwrap();
        let outer = StateCell::new(false);
        host.set
            .configure(&Theme::default(), Some(&outer), GroupKind::Default);
        let inner = StateCell::new(true);
        let inherited = inner.clone();
        let state = RadioGroupState::new(Some("b".to_owned()));
        state.required.set(true);
        let source = state.clone();
        let form = host.form.context();
        let target = form.clone();
        host.set
            .content
            .handle()
            .push_with::<RadioGroup, _>(move |root, ctx| {
                root.configure(
                    ctx,
                    &Theme::default(),
                    &source,
                    RadioGroupProps {
                        name: Some("account"),
                        ..Default::default()
                    },
                    RadioGroupEvents::default(),
                )?;
                let owner = root.context();
                let group = owner.clone();
                let disabled = inherited.clone();
                root.handle()
                    .push_with::<FieldSet, _>(move |set, _| {
                        set.configure(&Theme::default(), Some(&disabled), GroupKind::Default);
                        set.legend.configure(
                            &Theme::default(),
                            FieldTextProps {
                                custom: true,
                                ..Default::default()
                            },
                            LegendVariant::Legend,
                        );
                        item(&group, "a", set.legend.content.handle());
                        item(&group, "b", set.content.handle());
                        Ok(())
                    })
                    .map_err(anyhow::Error::new)?;
                item(&owner, "c", root.handle());
                bind(root, ctx, &target);
                Ok(())
            })
            .unwrap();
        frames::idle(host.as_mut(), ctx, (400., 300.)).unwrap();
        assert!(
            form.data(ctx).unwrap().entries.is_empty(),
            "the selected b input is in the disabled body"
        );
        state.value.set(Some("a".into()));
        assert_eq!(
            form.data(ctx).unwrap().entries,
            [("account".into(), "a".into())]
        );
        state.value.set(Some("c".into()));
        assert_eq!(
            form.data(ctx).unwrap().entries,
            [("account".into(), "c".into())]
        );
        outer.set(true);
        frames::idle(host.as_mut(), ctx, (400., 300.)).unwrap();
        assert!(
            form.data(ctx).unwrap().entries.is_empty(),
            "the outer fieldset covers even the inner first legend"
        );
        state.value.set(Some("a".into()));
        assert!(form.data(ctx).unwrap().entries.is_empty());
        outer.set(false);
        inner.set(false);
        state.value.set(Some("b".into()));
        frames::idle(host.as_mut(), ctx, (400., 300.)).unwrap();
        assert_eq!(
            form.data(ctx).unwrap().entries,
            [("account".into(), "b".into())]
        );
    });
}

#[path = "../examples/support/radio_fieldset_fixture.rs"]
mod fixture;
use serde_json::{Value, json};
#[test]
fn official_radio_fieldset_fixture_is_complete_and_hash_verified() {
    use sha2::{Digest, Sha256};
    let source: Value =
        serde_json::from_str(include_str!("fixtures/radio-fieldset-browser.json")).unwrap();
    let reports = source["reports"].as_array().unwrap();
    assert_eq!(reports.len(), 88);
    assert_eq!(
        reports
            .iter()
            .map(|r| r["phases"].as_array().unwrap().len())
            .sum::<usize>(),
        1224
    );
    for (path, expected) in source["sources"].as_object().unwrap() {
        let content =
            std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(content)),
            expected.as_str().unwrap(),
            "{path}"
        );
    }
}
#[test]
fn native_radio_inputs_match_all_official_fieldset_scope_states_and_form_constraints() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/radio-fieldset-browser.json")).unwrap();
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/radio-fieldset-cases.json")).unwrap();
    for report in source["reports"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["kind"] == "scope")
    {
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
                frames::idle(host.as_mut(), ctx, (400., 300.)).unwrap();
                let expected = &phase["state"];
                let controls=expected["controls"].as_array().unwrap().iter().map(|c|json!({
                    "value":c["value"],"checked":c["checked"],"disabled":c["input"]["disabled"],
                    "inputDisabled":c["input"]["inputDisabled"],"nativeDisabled":c["nativeDisabled"],
                    "rootEnabled":!c["nativeDisabled"].as_bool().unwrap(),"required":c["input"]["required"],"readOnly":c["input"]["readOnly"]})).collect::<Vec<_>>();
                let actual = host.fixture.read(ctx, &host.form.context()).unwrap();
                assert_eq!(
                    actual,
                    json!({"controls":controls,"events":expected["events"],"form":expected["form"]}),
                    "{}/{}/{}/{}",
                    report["style"],
                    report["mode"],
                    report["name"],
                    op
                );
                let submission = host
                    .fixture
                    .group
                    .borrow()
                    .as_ref()
                    .unwrap()
                    .submission()
                    .map(|s| (s.name, s.value));
                let entries: Vec<(String, String)> =
                    serde_json::from_value(actual["form"]["entries"].clone()).unwrap();
                assert_eq!(
                    submission.into_iter().collect::<Vec<_>>(),
                    entries,
                    "typed submission {}/{}",
                    report["name"],
                    op
                );
                assert_eq!(
                    host.fixture.state.disabled.get_val(),
                    expected["state"]["group"].as_bool().unwrap()
                );
            }
        });
    }
}

#[test]
fn nameless_and_empty_name_radios_do_not_create_a_native_required_group() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/radio-fieldset-cases.json")).unwrap();
    for name in ["span-nameless", "span-empty-name"] {
        with_build_context(|ctx| {
            let spec = cases.iter().find(|s| s["name"] == name).unwrap();
            let mut host = fixture::Case::build(ctx).unwrap();
            host.configure(ctx, &Theme::default(), spec).unwrap();
            host.fixture.apply("clear").unwrap();
            frames::idle(host.as_mut(), ctx, (400., 300.)).unwrap();
            assert!(host.form.context().check_validity(ctx).unwrap(), "{name}");
        });
    }
}
#[test]
fn retained_radio_input_contexts_read_current_sources_and_retire_with_the_item() {
    with_build_context(|ctx| {
        let mut radio = RadioGroupItem::<String>::build(ctx).unwrap();
        let context = radio.context();
        assert!(context.snapshot().is_err());
        let first = RadioGroupItemState::default();
        radio
            .configure(
                ctx,
                &Theme::default(),
                &first,
                RadioGroupItemProps::new(String::new()),
            )
            .unwrap();
        assert!(context.snapshot().unwrap().checked);
        first.disabled.set(true);
        let snapshot = context.snapshot().unwrap();
        assert!(snapshot.disabled && snapshot.input_disabled && !snapshot.native_disabled);
        let next = RadioGroupItemState::default();
        radio
            .configure(
                ctx,
                &Theme::default(),
                &next,
                RadioGroupItemProps::new("b".into()),
            )
            .unwrap();
        first.disabled.set(false);
        first.disabled.set(true);
        let snapshot = context.snapshot().unwrap();
        assert_eq!(snapshot.value, "b");
        assert!(!snapshot.checked && !snapshot.disabled && !snapshot.input_disabled);
        drop(radio);
        assert!(
            context.snapshot().is_err(),
            "retained input references must not outlive their native item"
        );
    });
}

#[test]
fn standalone_radio_foreign_reconfiguration_is_rejected_before_replacing_input_state() {
    with_build_context(|ctx| {
        let mut radio = RadioGroupItem::<String>::build(ctx).unwrap();
        let state = RadioGroupItemState::default();
        radio
            .configure(
                ctx,
                &Theme::default(),
                &state,
                RadioGroupItemProps::new("original".into()),
            )
            .unwrap();
        let saved = radio.context();
        with_build_context(|other| {
            let mut occupied = RadioGroupItem::<String>::build(other).unwrap();
            occupied
                .configure(
                    other,
                    &Theme::default(),
                    &RadioGroupItemState::default(),
                    RadioGroupItemProps::new("other".into()),
                )
                .unwrap();
            assert!(
                radio
                    .configure(
                        other,
                        &Theme::default(),
                        &RadioGroupItemState::default(),
                        RadioGroupItemProps::new("replacement".into())
                    )
                    .is_err()
            );
        });
        assert_eq!(saved.snapshot().unwrap().value, "original");
        state.disabled.set(true);
        assert!(saved.snapshot().unwrap().disabled);
    });
}
