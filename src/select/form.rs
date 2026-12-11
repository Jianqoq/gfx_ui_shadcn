//! Successful entry projection and the pinned Root's shared text-input constraint semantics.
use super::{SelectContext, SelectSelection, SelectState};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectFormSnapshot {
    /// Ordered entries preserve repeated names and caller-owned multiple-value order.
    pub entries: Vec<(String, String)>,
    pub will_validate: bool,
    pub value_missing: bool,
    /// Validity of the Root's required constraint, independently of external Field errors.
    pub valid: bool,
}
impl<T: Clone + PartialEq + 'static> SelectState<T> {
    fn form_revision(&self) -> [u64; 4] {
        [
            self.value.revision(),
            self.disabled.revision(),
            self.read_only.revision(),
            self.required.revision(),
        ]
    }
    fn project_form(&self, name: Option<&str>, inherited_disabled: bool) -> SelectFormSnapshot {
        let selected = self.value.get_ref().clone();
        let multiple = selected.multiple();
        let values: Vec<_> = match &selected {
            SelectSelection::Single(value) => {
                let mut value = value
                    .as_ref()
                    .map_or_else(String::new, |value| self.serialize_value(value));
                // The shared input is type=text: its value sanitization strips CR/LF. Per-value
                // type=hidden inputs in multiple mode preserve those characters.
                value.retain(|character| !matches!(character, '\r' | '\n'));
                vec![value]
            }
            SelectSelection::Multiple(values) => values
                .iter()
                .map(|value| self.serialize_value(value))
                .collect(),
        };
        let disabled = self.disabled.get_val() || inherited_disabled;
        let will_validate = !disabled && !self.read_only.get_val();
        // Multiple uses one nameless text input plus one hidden entry per value. Its shared
        // required flag is cleared by a nonempty selection, even when an entry serializes to "".
        let empty = if multiple {
            values.is_empty()
        } else {
            values[0].is_empty()
        };
        let value_missing = will_validate && self.required.get_val() && empty;
        let entries = name
            .filter(|name| !disabled && !name.is_empty())
            .map_or_else(Vec::new, |name| {
                values
                    .into_iter()
                    .map(|value| (name.to_owned(), value))
                    .collect()
            });
        SelectFormSnapshot {
            entries,
            will_validate,
            value_missing,
            valid: !value_missing,
        }
    }
}
impl<T: Clone + PartialEq + 'static> SelectContext<T> {
    /// Read this live control's entries/required validity; owning form association remains separate.
    pub fn form_snapshot(&self, name: Option<&str>) -> anyhow::Result<SelectFormSnapshot> {
        // User projections run without internal borrows. Reentrant value/configuration changes
        // must not return entries from a retired or superseded configuration.
        for _ in 0..64 {
            let model = self.model()?;
            let generation = model.generation();
            let state = model.state()?;
            let revision = state.form_revision();
            let scope_revision = model.input_scope_revision();
            let result = state.project_form(name, model.inherited_input_disabled());
            let current = self.model()?;
            if current.generation() == generation
                && state.form_revision() == revision
                && current.input_scope_revision() == scope_revision
            {
                return Ok(result);
            }
        }
        anyhow::bail!("Select form serialization did not stabilize")
    }
}

impl<T: Clone + PartialEq + 'static> crate::form::FormControl for super::Select<T> {
    fn form_control(
        &self,
        ctx: &gfx_ui::build::BuildContext,
    ) -> anyhow::Result<crate::form::Control> {
        let owner = self.context();
        owner.model()?.validate(ctx)?;
        Ok(crate::form::Control::new(ctx, move |name| {
            let snapshot = owner.form_snapshot(name)?;
            let target = owner.model()?.trigger_id();
            Ok(crate::form::FieldSnapshot {
                entries: snapshot.entries,
                error: snapshot
                    .value_missing
                    .then_some(crate::form::ValidationError::ValueMissing),
                focus_target: target,
            })
        })
        .blocks_implicit_submission(true))
    }
}
