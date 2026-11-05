//! Typed selection serializes separately from its editable search query.
use super::{ComboboxContext, ComboboxSelection};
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
            let revisions = [
                state.value.revision(),
                state.disabled.revision(),
                state.read_only.revision(),
                state.required.revision(),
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
            let disabled = state.disabled.get_val();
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
}
