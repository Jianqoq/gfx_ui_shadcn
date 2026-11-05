//! Shared Combobox policy around one native Input editor; no duplicated editing/history route.
use super::{ComboboxChangeReason, ComboboxContext};
use crate::{
    bindings::Bindings,
    input::{Input, InputEvents, InputProps, InputState},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    semantics::{SemanticPopup, SemanticRole},
};
use std::rc::Rc;
pub(super) fn configure<T: Clone + PartialEq + 'static>(
    ctx: &mut BuildContext,
    input: &mut Box<Input>,
    theme: &Theme,
    context: &ComboboxContext<T>,
    props: InputProps<'_>,
    bindings: &Bindings,
    chips: &super::chips::reading::Reading<T>,
) -> gfx_ui::errors::Result<()> {
    let model = context.model()?;
    model.validate_part(ctx, input.as_ref())?;
    let state = model.config()?.state;
    let disabled = state.disabled.clone();
    let retired = model.0.view.disabled.clone();
    let disabled = bindings.cell([disabled.dependency(), retired.dependency()], move || {
        disabled.get_val() || retired.get_val()
    });
    let input_state = InputState {
        value: state.input_value.clone(),
        default_value: state.input_value.clone(),
        disabled: disabled.as_state().clone(),
        read_only: state.read_only.clone(),
        required: state.required.clone(),
        invalid: state.invalid.clone(),
    };
    let c = context.clone();
    let key = context.clone();
    let reading = chips.clone();
    input.configure(
        ctx,
        theme,
        &input_state,
        props,
        InputEvents {
            on_change: Some(Rc::new(move |event| {
                let Ok(model) = c.model() else {
                    event.cancel();
                    return Ok(());
                };
                if !model.editor_input(event.value)? {
                    event.cancel();
                }
                Ok(())
            })),
            on_key_down: Some(Rc::new(move |event| {
                if reading.key(&event)? {
                    return Ok(true);
                }
                key.model().map_or(Ok(false), |model| model.key(event))
            })),
            ..Default::default()
        },
    )?;
    input
        .root
        .root
        .semantic_role(SemanticRole::EditableComboBox)
        .semantic_has_popup(SemanticPopup::ListBox)
        .semantic_expanded(&model.0.view.open)
        .semantic_controls(model.control_targets())
        .semantic_active_descendant(model.active_descendant());
    let reading = chips.clone();
    input.root.root.on_keyboard_input(ctx, move |event, _| {
        if event.event.state == gfx_ui::input::ElementState::Pressed
            && let Some(Some(target)) = reading.focus(event.focused_element())?
        {
            event.request_focus(target);
        }
        Ok(())
    });
    let c = context.clone();
    input
        .root
        .root
        .on_clicked(ctx, gfx_ui::input::MouseButton::Left, move |_| {
            let model = c.model()?;
            if model.config()?.state.open_on_input_click.get_val() {
                model.request_open(true, ComboboxChangeReason::InputPress, None)?;
            }
            Ok(())
        });
    Ok(())
}

/// A ref is attached to the actual native editor lifetime, not just to its first layout.
pub(super) fn register<T: Clone + PartialEq + 'static>(
    ctx: &BuildContext,
    context: &ComboboxContext<T>,
    input: &Input,
    bindings: &Bindings,
) -> anyhow::Result<()> {
    let model = context.model()?;
    model.validate_part(ctx, input)?;
    let id = input.id();
    model.0.input.set(Some(id));
    model.0.editor.replace(Some((id, input.root.editor_ref())));
    let context = context.clone();
    bindings.on_retire(move || {
        if let Ok(model) = context.model()
            && model.0.input.get() == Some(id)
        {
            // Root cause: a stored numeric editor ID outlived its native owner. Clearing
            // only this registration also protects a newer editor from older cleanup.
            model.0.input.set(None);
            model.0.editor.take();
            model.0.anchor.set_if_changed(None);
        }
    });
    Ok(())
}
pub(super) fn measure<T: Clone + PartialEq + 'static>(
    context: Option<&ComboboxContext<T>>,
    input: &impl Widget,
    visible: bool,
) {
    if let Some(context) = context
        && let Ok(model) = context.model()
        && model.0.input.get() == Some(input.id())
    {
        let anchor = visible.then(|| {
            let bounds = input.get_base().world_bounds();
            crate::anchored::AnchorRect {
                x: bounds.x0,
                y: bounds.y0,
                width: bounds.width(),
                height: bounds.height(),
            }
        });
        model.0.anchor.set_if_changed(anchor);
    }
}
