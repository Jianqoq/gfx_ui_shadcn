//! Source hidden checkbox participation uses the retained model, not its visual root's hit gate.
use super::Model;
use crate::form::{Control, FieldSnapshot, ValidationError};
use gfx_ui::build::BuildContext;
impl Model {
    pub fn form_control(&self, ctx: &BuildContext) -> anyhow::Result<Control> {
        self.validate(ctx)?;
        // Reject an unconfigured candidate before Form commits ownership; deferring this
        // failure to the reader allowed a broken candidate to enter an otherwise valid form.
        self.context().state()?;
        let context = self.context();
        let reset = context.clone();
        let validation = context.clone();
        let target = self.owner();
        Ok(Control::new(ctx, move |name| {
            let input = context.form_snapshot(name)?;
            Ok(FieldSnapshot {
                entries: input.entries,
                error: input
                    .will_validate
                    .then(|| {
                        input
                            .custom_validity
                            .map(ValidationError::Custom)
                            .or(input.value_missing.then_some(ValidationError::ValueMissing))
                    })
                    .flatten(),
                focus_target: Some(target),
            })
        })
        .with_reset(move || reset.reset_input())
        .with_logical_validation_owner(move || validation.logical_validation_owner()))
    }
}
