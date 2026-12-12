#[path = "support/context.rs"]
mod fonts;
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        macros::component,
        semantics::AutomationValue,
        var::{State, StateCell},
    },
    input::InputType,
    questionnaire::{
        Questionnaire, QuestionnaireChoice, QuestionnaireChoiceProps, QuestionnaireEvents,
        QuestionnaireInput, QuestionnaireInputProps, QuestionnaireItem, QuestionnaireItemProps,
        QuestionnaireProps,
    },
    theme::Theme,
};
use std::rc::Rc;

#[component(hierarchy:root {item {fixed answer}})]
struct Scene {
    #[child]
    root: Questionnaire,
    #[child]
    item: QuestionnaireItem,
    #[child]
    fixed: QuestionnaireChoice,
    #[child]
    answer: QuestionnaireInput,
}

impl Scene {
    fn contact(ctx: &mut BuildContext, checked: &StateCell<bool>) -> Box<Self> {
        let mut scene = Self::build(ctx).unwrap();
        let theme = Theme::default();
        scene
            .root
            .configure(
                ctx,
                &theme,
                QuestionnaireProps {
                    native_validation: true,
                    ..Default::default()
                },
                QuestionnaireEvents::default(),
            )
            .unwrap();
        scene
            .item
            .configure(
                ctx,
                &theme,
                &scene.root.context(),
                QuestionnaireItemProps {
                    name: "contact",
                    required: StateCell::new(true),
                    ..Default::default()
                },
            )
            .unwrap();
        scene
            .fixed
            .configure(
                ctx,
                &theme,
                &scene.item.context().unwrap(),
                QuestionnaireChoiceProps {
                    label: "Saved contact",
                    value: "fixed",
                    checked: Some(checked),
                    ..Default::default()
                },
            )
            .unwrap();
        scene
    }

    fn bind(&mut self, ctx: &mut BuildContext, props: QuestionnaireInputProps<'_>) {
        self.answer
            .configure(
                ctx,
                &Theme::default(),
                &self.item.context().unwrap(),
                QuestionnaireInputProps {
                    accessible_name: "Contact",
                    ..props
                },
            )
            .unwrap();
        frames::idle(self, ctx, (520., 320.)).unwrap();
    }
}

fn controlled(value: &State<String>) -> QuestionnaireInputProps<'_> {
    QuestionnaireInputProps {
        value: Some(value),
        ..Default::default()
    }
}

#[test]
fn changing_a_controlled_draft_reselects_it_but_rebinding_the_same_answer_does_not() {
    fonts::with_fonts(|ctx| {
        let checked = StateCell::new(false);
        let mut scene = Scene::contact(ctx, &checked);
        let original = State::new("draft".to_owned());
        let form = scene.root.context();
        scene.bind(ctx, controlled(&original));
        assert_eq!(form.form_data(ctx).unwrap().get("contact"), Some("draft"));
        checked.set(true);
        assert_eq!(form.form_data(ctx).unwrap().get("contact"), Some("fixed"));
        checked.set(false);
        let same = State::new("draft".to_owned());
        scene.bind(ctx, controlled(&same));
        assert!(form.form_data(ctx).unwrap().entries.is_empty());
        let changed = State::new("new draft".to_owned());
        scene.bind(ctx, controlled(&changed));
        same.set("obsolete".into());
        assert_eq!(
            form.form_data(ctx).unwrap().get("contact"),
            Some("new draft")
        );
    });
}

#[test]
fn freeform_selection_uses_ecmascript_whitespace_without_trimming_submitted_text() {
    fonts::with_fonts(|ctx| {
        let mut scene = Scene::contact(ctx, &StateCell::new(false));
        let value = State::new(" \u{feff}\t".to_owned());
        scene.bind(ctx, controlled(&value));
        let form = scene.root.context();
        assert!(!form.submit(ctx).unwrap());
        assert!(!scene.answer.snapshot().unwrap().filled);
        value.set(" \u{85} ".into());
        assert!(form.submit(ctx).unwrap());
        assert_eq!(
            form.form_data(ctx).unwrap().get("contact"),
            Some(" \u{85} ")
        );
        value.set("\u{feff}".into());
        assert!(!form.submit(ctx).unwrap());
    });
}

#[test]
fn replacing_an_answer_releases_the_previous_validator_on_the_same_widget() {
    let retained = fonts::with_fonts(|ctx| {
        let mut scene = Scene::contact(ctx, &StateCell::new(false));
        let captured = Rc::new(String::from("approved"));
        let weak = Rc::downgrade(&captured);
        scene.bind(
            ctx,
            QuestionnaireInputProps {
                default_value: "approved",
                validate: Some(Rc::new(move |text| text == captured.as_str())),
                ..Default::default()
            },
        );
        assert!(weak.upgrade().is_some());
        scene.bind(ctx, QuestionnaireInputProps::default());
        assert!(weak.upgrade().is_none());
        assert!(scene.root.context().submit(ctx).unwrap());
        scene
    });
    assert!(retained.answer.snapshot().is_none());
    assert!(retained.fixed.snapshot().is_none());
}

#[test]
fn typed_constraints_validate_only_the_selected_entry_and_can_be_disabled() {
    fonts::with_fonts(|ctx| {
        let checked = StateCell::new(false);
        let mut scene = Scene::contact(ctx, &checked);
        let form = scene.root.context();
        let address = State::new("not-an-email".to_owned());
        scene.bind(
            ctx,
            QuestionnaireInputProps {
                kind: InputType::Email { multiple: false },
                value: Some(&address),
                ..Default::default()
            },
        );
        assert!(!form.submit(ctx).unwrap());
        checked.set(true);
        assert!(form.submit(ctx).unwrap());
        assert_eq!(form.form_data(ctx).unwrap().get("contact"), Some("fixed"));
        checked.set(false);
        address.set("  user@example.com  ".into());
        assert!(form.submit(ctx).unwrap());
        assert_eq!(
            form.form_data(ctx).unwrap().get("contact"),
            Some("user@example.com")
        );
        assert_eq!(&*address.get_ref(), "  user@example.com  ");
        address.set("invalid".into());
        scene
            .root
            .configure(
                ctx,
                &Theme::default(),
                QuestionnaireProps::default(),
                QuestionnaireEvents::default(),
            )
            .unwrap();
        assert!(form.submit(ctx).unwrap());
    });
}

#[test]
fn typed_defaults_and_reset_apply_the_same_conversion_as_input() {
    for (kind, value, expected, valid) in [
        (
            InputType::Email { multiple: true },
            " a@b , c@d ",
            "a@b,c@d",
            true,
        ),
        (
            InputType::Email { multiple: false },
            " a@b , c@d ",
            "a@b , c@d",
            false,
        ),
        (
            InputType::Url,
            " https://example.com/ ",
            "https://example.com/",
            true,
        ),
        (InputType::Url, " relative ", "relative", false),
        (InputType::Search, " a b ", " a b ", true),
        (InputType::Telephone, " +12 34 ", " +12 34 ", true),
    ] {
        fonts::with_fonts(|ctx| {
            let mut scene = Scene::contact(ctx, &StateCell::new(false));
            let form = scene.root.context();
            scene.bind(
                ctx,
                QuestionnaireInputProps {
                    kind,
                    default_value: value,
                    ..Default::default()
                },
            );
            assert_eq!(form.form_data(ctx).unwrap().get("contact"), Some(expected));
            assert_eq!(form.submit(ctx).unwrap(), valid, "{kind:?}");
            scene.bind(
                ctx,
                QuestionnaireInputProps {
                    kind,
                    default_value: " next@example.com ",
                    ..Default::default()
                },
            );
            assert_eq!(form.form_data(ctx).unwrap().get("contact"), Some(expected));
            form.reset(ctx).unwrap();
            let reset = match kind {
                InputType::Search | InputType::Telephone => " next@example.com ",
                _ => "next@example.com",
            };
            assert_eq!(form.form_data(ctx).unwrap().get("contact"), Some(reset));
        });
    }
}

#[test]
fn changing_type_sanitizes_the_live_answer_before_applying_custom_constraints() {
    fonts::with_fonts(|ctx| {
        let mut scene = Scene::contact(ctx, &StateCell::new(false));
        let form = scene.root.context();
        scene.bind(
            ctx,
            QuestionnaireInputProps {
                default_value: "  actual@example.com  ",
                ..Default::default()
            },
        );
        scene.bind(
            ctx,
            QuestionnaireInputProps {
                kind: InputType::Email { multiple: false },
                default_value: "replacement@example.com",
                validate: Some(Rc::new(|text| text == "actual@example.com")),
                ..Default::default()
            },
        );
        assert!(form.submit(ctx).unwrap());
        assert_eq!(
            form.form_data(ctx).unwrap().get("contact"),
            Some("actual@example.com")
        );
        form.reset(ctx).unwrap();
        assert!(!form.submit(ctx).unwrap());
    });
}

#[test]
fn obscured_input_keeps_form_data_and_withholds_the_public_value() {
    fonts::with_fonts(|ctx| {
        let mut scene = Scene::contact(ctx, &StateCell::new(false));
        let hidden = StateCell::new(true);
        scene.bind(
            ctx,
            QuestionnaireInputProps {
                default_value: "test value",
                obscured: hidden.clone(),
                ..Default::default()
            },
        );
        scene.answer.automation_id("answer");
        for obscured in [true, false, true] {
            hidden.set(obscured);
            let snapshot = frames::idle(scene.as_mut(), ctx, (520., 320.)).unwrap();
            let node = snapshot.unique_node_by_automation_id("answer").unwrap();
            let expected = if obscured {
                "••••••••••"
            } else {
                "test value"
            };
            assert_eq!(node.value, Some(AutomationValue::Text(expected.into())));
            assert_eq!(
                scene.root.context().form_data(ctx).unwrap().get("contact"),
                Some("test value")
            );
        }
    });
}
