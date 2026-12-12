//! Trigger keyboard/pointer policy is separate from its native view and lifetime.
use super::*;
use gfx_ui::{
    ids::ElementId,
    input::{ElementState, Key, ModifiersState, MouseButton, NamedKey},
    interaction::component_event::ActivationSource,
};
use std::time::{Duration, Instant};
impl<T: Clone + PartialEq + 'static, W: Widget + StyleExt + WidgetTraceNode + 'static>
    ComboboxTrigger<T, W>
{
    pub(super) fn install_events(
        &mut self,
        ctx: &mut BuildContext,
        context: &ComboboxContext<T>,
        disabled: &StateCell<bool>,
    ) -> gfx_ui::errors::Result<()> {
        let c = context.clone();
        self.inner.root.on_focused(ctx, move |_| {
            if let Ok(m) = c.model()
                && m.config()?.state.available()
                && m.config()?.items.is_none()
            {
                m.0.materialize.set(true);
                m.invalidate();
            }
            Ok(())
        });
        let space = self.space.clone();
        let typing = self.typing.clone();
        let c = context.clone();
        self.inner.root.on_blurred(ctx, move |e| {
            space.set(false);
            if let Ok(m) = c.model()
                && e.focused_element() != m.0.input.get()
            {
                typing.replace(Typeahead::default());
            }
            Ok(())
        });
        let c = context.clone();
        self.inner
            .root
            .on_mouse_down(ctx, MouseButton::Left, move |e| {
                let model = c.model()?;
                if !model.config()?.state.available() {
                    return Ok(());
                }
                change_open(
                    &model,
                    !model.config()?.state.open.get_val(),
                    super::super::ComboboxChangeReason::TriggerPress,
                    ActivationSource::Pointer {
                        x: e.event.x,
                        y: e.event.y,
                        button: MouseButton::Left,
                        modifiers: e.event.modifiers,
                    },
                    e.focused_element(),
                    false,
                )?;
                Ok(())
            });
        let c = context.clone();
        self.inner.root.on_activated(ctx, move |e| {
            if !matches!(e.event.source, ActivationSource::Pointer { .. }) {
                let m = c.model()?;
                change_open(
                    &m,
                    !m.config()?.state.open.get_val(),
                    super::super::ComboboxChangeReason::TriggerPress,
                    e.event.source,
                    e.focused_element(),
                    true,
                )?;
            }
            Ok(())
        });
        let c = context.clone();
        let space = self.space.clone();
        let typing = self.typing.clone();
        let own_disabled = disabled.clone();
        self.inner.root.on_keyboard_input(ctx, move |e, modifiers| {
            let m = c.model()?;
            let state = m.config()?.state;
            if !state.available() || own_disabled.get_val() {
                space.set(false);
                return Ok(());
            }
            if e.event.state == ElementState::Released {
                if e.event.logical_key == Key::Named(NamedKey::Space) && space.replace(false) {
                    change_open(
                        &m,
                        !state.open.get_val(),
                        super::super::ComboboxChangeReason::TriggerPress,
                        ActivationSource::Keyboard,
                        e.focused_element(),
                        true,
                    )?;
                }
                return Ok(());
            }
            if !state.open.get_val()
                && !state.multiple()
                && !modifiers.intersects(
                    ModifiersState::CONTROL | ModifiersState::ALT | ModifiersState::SUPER,
                )
            {
                let character = match &e.event.logical_key {
                    Key::Character(key) if key.encode_utf16().count() == 1 => key.chars().next(),
                    Key::Named(NamedKey::Space) => Some(' '),
                    _ => None,
                };
                let active = {
                    let t = typing.borrow();
                    !t.buffer.is_empty()
                        && t.last
                            .is_some_and(|last| last.elapsed() < Duration::from_millis(750))
                };
                if let Some(character) = character.filter(|key| *key != ' ' || active) {
                    let generation = m.generation();
                    let values = m.0.filtered.get_ref().clone();
                    let labels: Vec<_> = values.iter().map(|v| ((state.label)(v), false)).collect();
                    let selected = values.iter().position(|v| state.selected(v));
                    if !m.valid(generation) {
                        return Ok(());
                    }
                    let mut t = typing.borrow_mut();
                    t.sync(false, selected);
                    let found = t.find(&labels, character, selected, Instant::now());
                    drop(t);
                    if let Some(value) = found.and_then(|i| values.get(i).cloned()) {
                        m.typeahead_choose(value)?;
                    }
                    return Ok(());
                }
            }
            match e.event.logical_key {
                Key::Named(NamedKey::ArrowDown | NamedKey::ArrowUp) => {
                    change_open(
                        &m,
                        true,
                        super::super::ComboboxChangeReason::Keyboard,
                        ActivationSource::Keyboard,
                        e.focused_element(),
                        true,
                    )?;
                }
                Key::Named(NamedKey::Enter) => {
                    change_open(
                        &m,
                        !state.open.get_val(),
                        super::super::ComboboxChangeReason::TriggerPress,
                        ActivationSource::Keyboard,
                        e.focused_element(),
                        true,
                    )?;
                }
                Key::Named(NamedKey::Escape) if state.open.get_val() => {
                    // Escape is already routed by a mounted popup scope. The trigger
                    // still owns the key when the opener and Escape precede that frame.
                    m.request_open(
                        false,
                        super::super::ComboboxChangeReason::EscapeKey,
                        Some(ActivationSource::Keyboard),
                    )?;
                }
                Key::Named(NamedKey::Space) => space.set(true),
                _ => {}
            }
            Ok(())
        });
        Ok(())
    }
}
fn change_open<T: Clone + PartialEq + 'static>(
    model: &super::super::model::Model<T>,
    next: bool,
    reason: super::super::ComboboxChangeReason,
    source: ActivationSource,
    origin: Option<ElementId>,
    visible: bool,
) -> anyhow::Result<()> {
    let generation = model.generation();
    if model.request_open(next, reason, Some(source))? && model.valid(generation) && next {
        // Synthetic button clicks (including a Label) leave an external editor's
        // current focus alone. For a popup editor its entry focus still applies.
        let external_editor =
            model.0.input.get().is_some() && !model.0.input_inside_popup.get_val();
        if !matches!(source, ActivationSource::Programmatic) || !external_editor {
            model.queue_focus(true, origin, visible);
        }
    }
    Ok(())
}
