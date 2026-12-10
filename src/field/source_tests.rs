use super::*;
use crate::{
    data::{Attributes, DataAttributes, Reading},
    theme::Theme,
};
use gfx_ui::{build::Widget, macros::component, testing::with_build_context, var::State};
use serde_json::Value;
use std::rc::Rc;

#[component(hierarchy:fieldset {group {field {label title content {description}} separator error}})]
struct SourceParts {
    #[child]
    fieldset: FieldSet,
    #[child]
    group: FieldGroup,
    #[child]
    field: DataAttributes<Field>,
    #[child]
    label: FieldLabel,
    #[child]
    title: FieldTitle,
    #[child]
    content: FieldContent,
    #[child]
    description: FieldDescription,
    #[child]
    separator: FieldSeparator,
    #[child]
    error: FieldError,
}

#[test]
fn field_source_parts_match_live_browser_attributes_and_omitted_children() {
    let report: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/field-slots-browser.json"
    ))
    .unwrap();
    let states = report["states"].as_array().unwrap();
    assert_eq!(states.len(), 3);
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut scene = SourceParts::build(ctx).unwrap();
        scene.fieldset.configure(&theme, None, GroupKind::Default);
        scene
            .group
            .configure(ctx, &theme, GroupKind::Default, false)
            .unwrap();
        let field = scene.field.root.context().clone();
        scene
            .label
            .configure(
                ctx,
                &theme,
                &field,
                FieldLabelProps {
                    text: "Email",
                    ..Default::default()
                },
            )
            .unwrap();
        scene.title.configure(&theme, "Contact", &field);
        scene.content.configure(&theme);
        scene
            .description
            .configure(&theme, "Account updates", DescriptionPosition::Normal);
        let validation = FieldErrorState::default();
        scene.error.configure(ctx, &theme, &validation).unwrap();
        let source = Reading::new(ctx, Rc::downgrade(&scene.get_base().get_redraw_signal()));
        let parts = [
            ("fieldset", scene.fieldset.id()),
            ("legend", scene.fieldset.legend.id()),
            ("group", scene.group.id()),
            ("field", scene.field.id()),
            ("label", scene.label.id()),
            ("title", scene.title.id()),
            ("content", scene.content.id()),
            ("description", scene.description.id()),
            ("separator", scene.separator.id()),
            ("error", scene.error.id()),
            ("separatorContent", scene.separator.content.id()),
        ];
        let state = FieldState::default();
        for (phase, (orientation, expected)) in [
            Orientation::Vertical,
            Orientation::Horizontal,
            Orientation::Responsive,
        ]
        .into_iter()
        .zip(states)
        .enumerate()
        {
            let active = phase == 1;
            scene.field.root.configure(
                &theme,
                &state,
                FieldProps {
                    orientation,
                    ..Default::default()
                },
            );
            state.disabled.set(active);
            state.invalid.set(active);
            if phase != 0 {
                scene.fieldset.legend.configure(
                    &theme,
                    "Access",
                    if active {
                        LegendVariant::Label
                    } else {
                        LegendVariant::Legend
                    },
                );
            }
            scene
                .separator
                .configure(&theme, if active { "Or" } else { "" }, false);
            validation.errors.set(if active {
                vec![Some("Required".into())]
            } else {
                vec![]
            });
            for (name, id) in parts {
                assert_eq!(
                    source.value(ctx, id, "slot").as_deref(),
                    expected["slots"][name].as_str(),
                    "{name} in phase {phase}",
                );
            }
            for (id, key, field) in [
                (scene.field.id(), "orientation", "orientation"),
                (scene.field.id(), "invalid", "invalid"),
                (scene.field.id(), "disabled", "disabled"),
                (scene.fieldset.legend.id(), "variant", "legendVariant"),
                (scene.separator.id(), "content", "separatorContent"),
            ] {
                assert_eq!(
                    source.value(ctx, id, key).as_deref(),
                    expected[field].as_str()
                );
            }
        }

        let authored = State::new(
            Attributes::default()
                .with("slot", "custom-field")
                .without("orientation"),
        );
        scene.field.configure(ctx, &authored).unwrap();
        assert!(source.matches(ctx, scene.field.id(), "slot", "custom-field"));
        assert!(!source.contains(ctx, scene.field.id(), "orientation"));
        authored.set(Attributes::default());
        assert!(source.matches(ctx, scene.field.id(), "orientation", "responsive"));
        assert!(source.matches(ctx, scene.field.id(), "slot", "field"));
    });
}
