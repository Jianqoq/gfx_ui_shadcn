//! Form participation follows the current retained editor, including reconfiguration and reset.
use super::TextControl;
use crate::form::{Control, FieldSnapshot, FormControl, ValidationError};
use gfx_ui::build::{BuildContext, Widget};
impl FormControl for TextControl {
    fn form_control(&self, ctx: &BuildContext) -> anyhow::Result<Control> {
        anyhow::ensure!(
            self.window.as_ref() == Some(ctx.tree.scope()),
            "Input belongs to another window"
        );
        let current = self.current.clone();
        let reset = current.clone();
        let target = self.id();
        let single = current
            .borrow()
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Input is not configured"))?
            .mode
            == super::Mode::SingleLine;
        Ok(Control::new(ctx, move |name| {
            let editor = current
                .borrow()
                .upgrade()
                .filter(|m| m.active.get_val())
                .ok_or_else(|| anyhow::anyhow!("Input has retired"))?;
            let value = editor.display.get_ref().clone();
            let disabled = editor.state.disabled.get_val();
            let missing = !disabled
                && !editor.state.read_only.get_val()
                && editor.state.required.get_val()
                && value.is_empty();
            let error = if missing {
                Some(ValidationError::ValueMissing)
            } else if !disabled && !editor.state.read_only.get_val() && !editor.accepts(&value) {
                Some(ValidationError::Custom(
                    "The value does not match the input pattern".into(),
                ))
            } else {
                None
            };
            Ok(FieldSnapshot {
                entries: name
                    .filter(|name| !disabled && !name.is_empty())
                    .map_or_else(Vec::new, |name| vec![(name.to_owned(), value)]),
                error,
                focus_target: Some(target),
            })
        })
        .blocks_implicit_submission(single)
        .with_reset(move || {
            let editor = reset
                .borrow()
                .upgrade()
                .filter(|m| m.active.get_val())
                .ok_or_else(|| anyhow::anyhow!("Input has retired"))?;
            let value = editor.mode.source(&editor.state.default_value.get_ref());
            editor.state.value.set(value);
            Ok(())
        }))
    }
}
