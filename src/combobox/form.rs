//! Typed selection serializes separately from its editable search query.
use super::{Combobox, ComboboxContext, ComboboxSelection};
use crate::form::{Control, FieldProps, FormContext, FormControl};
use gfx_ui::build::BuildContext;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComboboxFormSnapshot {
    pub entries: Vec<(String, String)>,
    pub will_validate: bool,
    pub value_missing: bool,
    pub valid: bool,
}
impl<T: Clone + PartialEq + 'static> ComboboxContext<T> {
    pub fn form_snapshot(&self, name: Option<&str>) -> anyhow::Result<ComboboxFormSnapshot> {
        for _ in 0..64 {
            let m = self.model()?;
            let generation = m.generation();
            let state = m.config()?.state;
            let inherited = m.0.fieldset.source();
            let revisions = [
                state.value.revision(),
                state.disabled.revision(),
                state.read_only.revision(),
                state.required.revision(),
                inherited.revision(),
            ];
            let selection = state.value.get_ref().clone();
            let multiple = selection.multiple();
            let values = match &selection {
                ComboboxSelection::Single(value) => {
                    let mut value = value.as_ref().map_or_else(String::new, |v| (state.wire)(v));
                    value.retain(|c| !matches!(c, '\r' | '\n'));
                    vec![value]
                }
                ComboboxSelection::Multiple(values) => {
                    values.iter().map(|v| (state.wire)(v)).collect::<Vec<_>>()
                }
            };
            let disabled = state.disabled.get_val() || inherited.get_val();
            let will_validate = !disabled && !state.read_only.get_val();
            let empty = if multiple {
                values.is_empty()
            } else {
                values[0].is_empty()
            };
            let value_missing = will_validate && state.required.get_val() && empty;
            let entries = if let Some(name) = name.filter(|name| !name.is_empty() && !disabled) {
                values.into_iter().map(|v| (name.to_owned(), v)).collect()
            } else {
                Vec::new()
            };
            if m.valid(generation)
                && revisions
                    == [
                        state.value.revision(),
                        state.disabled.revision(),
                        state.read_only.revision(),
                        state.required.revision(),
                        inherited.revision(),
                    ]
            {
                return Ok(ComboboxFormSnapshot {
                    entries,
                    will_validate,
                    value_missing,
                    valid: !value_missing,
                });
            }
        }
        anyhow::bail!("Combobox form serialization did not stabilize")
    }
}

impl<T: Clone + PartialEq + 'static> Combobox<T> {
    /// Explicitly associate the Root and its editor with this form, including in a Portal.
    pub fn bind_form(
        &self,
        ctx: &mut BuildContext,
        form: &FormContext,
        props: FieldProps<'_>,
    ) -> anyhow::Result<()> {
        let control = self.form_control(ctx)?.with_explicit_editor_owner();
        form.bind_control(ctx, self, props, control)
    }
}

impl<T: Clone + PartialEq + 'static> FormControl for Combobox<T> {
    fn form_control(&self, ctx: &BuildContext) -> anyhow::Result<Control> {
        let owner = self.context();
        owner.model()?.validate(ctx)?;
        Ok(Control::new(ctx, move |name| {
            let snapshot = owner.form_snapshot(name)?;
            let model = owner.model()?;
            let parts = &model.0;
            // The hidden validation input redirects focus to the source trigger when
            // the editor lives in a popup. A mounted editor can supply that trigger.
            let focus_target = if parts.input_visible.get() {
                if parts.input_inside_popup.get_val() {
                    parts.input_disclosure.get()
                } else {
                    parts.input.get()
                }
            } else {
                None
            }
            .or(parts.trigger.get());
            Ok(crate::form::FieldSnapshot {
                entries: snapshot.entries,
                error: snapshot
                    .value_missing
                    .then_some(crate::form::ValidationError::ValueMissing),
                focus_target,
            })
        })
        .blocks_implicit_submission(true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combobox::{Combobox, ComboboxEvents, ComboboxState};
    use gfx_ui::{build::Widget, testing::with_build_context};
    #[test]
    fn form_entries_use_wire_values_not_query_and_preserve_multiple_empty_values() {
        with_build_context(|ctx| {
            let root = Combobox::build(ctx).unwrap();
            let state = ComboboxState::with_serializers(
                ComboboxSelection::Single(Some("A\r\n".to_owned())),
                |_| "Display".to_owned(),
                Clone::clone,
            );
            state.input_value.set("Search".into());
            state.required.set(true);
            root.configure(ctx, &state, ComboboxEvents::default(), None, Some("en-US"))
                .unwrap();
            let c = root.context();
            let snapshot = c.form_snapshot(Some("fruit")).unwrap();
            assert_eq!(snapshot.entries, [("fruit".into(), "A".into())]);
            assert!(snapshot.valid);
            state
                .value
                .set(ComboboxSelection::Multiple(vec!["".into(), "\n".into()]));
            let snapshot = c.form_snapshot(Some("fruit")).unwrap();
            assert_eq!(
                snapshot.entries,
                [("fruit".into(), "".into()), ("fruit".into(), "\n".into())]
            );
            assert!(snapshot.valid);
            state.value.set(ComboboxSelection::Multiple(Vec::new()));
            assert!(c.form_snapshot(None).unwrap().value_missing);
            state.read_only.set(true);
            assert!(!c.form_snapshot(None).unwrap().will_validate);
            state.disabled.set(true);
            assert!(c.form_snapshot(Some("fruit")).unwrap().entries.is_empty());
        });
    }
    #[test]
    fn reentrant_wire_projection_restarts_without_holding_selection_borrows() {
        with_build_context(|ctx| {
            use std::{cell::RefCell, rc::Rc};
            let source = Rc::new(RefCell::new(
                None::<gfx_ui::var::State<ComboboxSelection<String>>>,
            ));
            let replace = source.clone();
            let state = ComboboxState::with_serializers(
                ComboboxSelection::Single(Some("Old".to_owned())),
                Clone::clone,
                move |value| {
                    let target = replace.borrow().clone().unwrap();
                    if value == "Old" {
                        target.set(ComboboxSelection::Single(Some("Newer".into())));
                    }
                    value.clone()
                },
            );
            source.replace(Some(state.value.clone()));
            let root = Combobox::build(ctx).unwrap();
            root.configure(ctx, &state, ComboboxEvents::default(), None, Some("en-US"))
                .unwrap();
            assert_eq!(
                root.context().form_snapshot(Some("fruit")).unwrap().entries,
                [("fruit".into(), "Newer".into())]
            );
        });
    }

    #[test]
    fn native_form_collects_the_official_combobox_entries_and_fieldset_validity() {
        use crate::{
            field::{FieldSet, GroupKind},
            form::{FieldProps, Form},
            input::{Input, InputState},
            test_frames::idle,
            theme::{FONT_INTER, Theme},
        };
        use gfx_ui::{
            elements::Rect, layout::StyleExt, macros::component, prelude::*, var::StateCell,
        };
        #[component(hierarchy:root {form {notes fieldset}})]
        struct FormScene {
            #[child]
            root: Rect,
            #[child]
            form: Form,
            #[child]
            notes: Input,
            #[child]
            fieldset: FieldSet,
        }
        let profiles: Vec<serde_json::Value> = serde_json::from_str(include_str!(
            "../../tests/fixtures/combobox-form-browser.json"
        ))
        .unwrap();
        for profile in profiles {
            with_build_context(|ctx| {
                let kind = profile["kind"].as_str().unwrap();
                let initial = match kind {
                    "empty" => ComboboxSelection::Single(None),
                    "multiple" => ComboboxSelection::Multiple(vec!["Apple".to_owned()]),
                    _ => ComboboxSelection::Single(Some("Apple".to_owned())),
                };
                let state =
                    ComboboxState::with_serializers(initial, Clone::clone, |v| format!("wire:{v}"));
                state.required.set(true);
                let theme = Theme::default();
                ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
                theme.provide_window_text_style(ctx).unwrap();
                let mut host = FormScene::build(ctx).unwrap();
                host.root.width(px(480.)).height(px(420.));
                host.form
                    .configure(ctx, Default::default(), Default::default())
                    .unwrap();
                host.notes
                    .configure(
                        ctx,
                        &theme,
                        &InputState::new("example"),
                        Default::default(),
                        Default::default(),
                    )
                    .unwrap();
                let form = host.form.context();
                form.bind(
                    ctx,
                    host.notes.as_ref(),
                    FieldProps {
                        name: Some("notes"),
                    },
                )
                .unwrap();
                let inherited = StateCell::new(false);
                host.fieldset
                    .configure(&theme, Some(&inherited), GroupKind::Default);
                let source = state.clone();
                let target = form.clone();
                host.fieldset
                    .content
                    .handle()
                    .push_with::<Combobox, _>(move |combo, ctx| {
                        combo.configure(ctx, &source, Default::default(), None, Some("en-US"))?;
                        target.bind(
                            ctx,
                            combo.as_ref(),
                            FieldProps {
                                name: Some("fruit"),
                            },
                        )?;
                        Ok(())
                    })
                    .unwrap();
                let phases = profile["steps"].as_array().unwrap();
                for (position, phase) in [(0, "initial"), (2, "select"), (4, "fieldset")] {
                    match phase {
                        "select" => state.value.set(if kind == "multiple" {
                            ComboboxSelection::Multiple(vec![
                                "Apple".to_owned(),
                                "Banana".to_owned(),
                            ])
                        } else {
                            ComboboxSelection::Single(Some("Banana".to_owned()))
                        }),
                        "fieldset" => inherited.set(true),
                        _ => {}
                    }
                    idle(host.as_mut(), ctx, (480., 420.)).unwrap();
                    assert_eq!(phases[position]["action"], phase);
                    assert_eq!(
                        serde_json::to_value(form.data(ctx).unwrap().entries).unwrap(),
                        phases[position]["entries"],
                        "{kind} {phase}"
                    );
                    let missing = phases[position]["inputs"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|input| input["valueMissing"] == true);
                    assert_eq!(
                        form.check_validity(ctx).unwrap(),
                        !missing,
                        "{kind} {phase}"
                    );
                    assert!(!state.disabled.get_val());
                }
            });
        }
    }
}

#[cfg(test)]
mod submit_tests;
