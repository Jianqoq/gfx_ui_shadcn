//! Radio successful entries depend on native checkedness, independently of rendered selection.
use super::RadioGroup;
use crate::form::{Control, FieldSnapshot, FormControl, ValidationError};
use gfx_ui::build::BuildContext;
impl<T: Clone + PartialEq + 'static> RadioGroup<T> {
    pub fn form_control_with(
        &self,
        ctx: &BuildContext,
        serialize: impl Fn(&T) -> String + 'static,
    ) -> anyhow::Result<Control> {
        self.model.validate(ctx)?;
        let owner = self.context();
        let reset = owner.clone();
        Ok(Control::new(ctx, move |name| {
            for _ in 0..64 {
                let model = owner.model()?;
                let state = model.state();
                let generation = model.0.generation.get();
                let revision = state.value.revision();
                let member_key = |item: &super::member::Member<T>| (item.id(), item.generation());
                let members = model.ordered();
                let checked = model.checked_input(&members, &state);
                let selection = checked.map(member_key);
                let wire = name
                    .filter(|name| !name.is_empty())
                    .zip(
                        checked
                            .filter(|item| !item.flags().input_disabled)
                            .and_then(|item| item.value()),
                    )
                    .map(|(name, value)| (name.to_owned(), serialize(&value)));
                let current = owner.model()?;
                if current.0.generation.get() != generation || state.value.revision() != revision {
                    continue;
                }
                // Root cause fix: serializers may disable/remove an item without changing value.
                // Read participation, checkedness and validity after that user callback.
                let members = current.ordered();
                let selected = current.checked_input(&members, &state);
                if selected.map(member_key) != selection {
                    continue;
                }
                let checked = selected.is_some();
                let disabled =
                    state.disabled.get_val() || selected.is_some_and(|m| m.flags().input_disabled);
                let entries = wire.filter(|_| !disabled && checked).into_iter().collect();
                // Native radios need a nonempty grouping name; readOnly radios are barred
                // from constraint validation. Required alone is not a form-level error.
                let error = (name.is_some_and(|name| !name.is_empty())
                    && !state.disabled.get_val()
                    && !checked
                    && members.iter().any(|m| {
                        let f = m.flags();
                        f.required && !f.input_disabled && !f.read_only
                    }))
                .then_some(ValidationError::ValueMissing);
                let target = selected
                    .filter(|m| !m.flags().input_disabled)
                    .or_else(|| members.iter().find(|m| !m.flags().input_disabled))
                    .map(|m| m.id());
                return Ok(FieldSnapshot {
                    entries,
                    error,
                    focus_target: target,
                });
            }
            anyhow::bail!("RadioGroup form serialization did not stabilize")
        })
        .with_reset(move || {
            reset.model()?.reset_inputs();
            Ok(())
        }))
    }
}
impl<T: Clone + PartialEq + ToString + 'static> FormControl for RadioGroup<T> {
    fn form_control(&self, ctx: &BuildContext) -> anyhow::Result<Control> {
        self.form_control_with(ctx, T::to_string)
    }
}
