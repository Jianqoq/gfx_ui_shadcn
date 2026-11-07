use super::*;
use gfx_ui::input::{ElementState, Key, ModifiersState, NamedKey};

impl Model {
    pub(in crate::questionnaire) fn key(
        &self,
        ctx: &BuildContext,
        target: ElementId,
        key: &Key,
        modifiers: ModifiersState,
        repeat: bool,
    ) -> anyhow::Result<bool> {
        self.prepare(ctx)?;
        let Some(name) = self.current_name() else {
            return Ok(false);
        };
        let Some(item) = self
            .ordered()
            .into_iter()
            .find(|item| item.name == name && item.view.get_val().active)
        else {
            return Ok(false);
        };
        let primary = modifiers.control_key() || modifiers.super_key();
        let enter = *key == Key::Named(NamedKey::Enter);
        if enter && primary && !modifiers.alt_key() && !modifiers.shift_key() {
            if !repeat {
                self.act(ctx, Action::Confirm)?;
            }
            return Ok(true);
        }
        if primary || modifiers.alt_key() {
            return Ok(false);
        }
        let answers = item.enabled();
        let focused = answers.iter().position(|answer| answer.id == target);
        let answer = focused.map(|i| &answers[i]);
        let text = answer.is_some_and(|answer| answer.value.is_input());
        let radio = answer.is_some_and(|answer| !answer.value.is_input() && !item.multiple());
        let forward = matches!(key, Key::Named(NamedKey::ArrowRight | NamedKey::ArrowDown));
        match key {
            Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown) => {
                if answers.is_empty()
                    || (focused.is_none() && target != item.id)
                    || answer.is_some_and(|a| a.value.input_filled())
                {
                    return Ok(false);
                }
                let next = if let Some(index) = focused {
                    if forward {
                        (index + 1) % answers.len()
                    } else {
                        (index + answers.len() - 1) % answers.len()
                    }
                } else {
                    answers
                        .iter()
                        .position(|a| self.filled(&item, a))
                        .unwrap_or(if forward { 0 } else { answers.len() - 1 })
                };
                let next = &answers[next];
                if next.id == target {
                    return Ok(false);
                }
                self.queue_focus(&name, FocusTarget::Answer(next.id), Some(target));
                if !item.multiple() && !next.value.is_input() {
                    next.activate()?;
                }
                Ok(true)
            }
            Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowRight) if radio => {
                let Some(index) = focused else {
                    return Ok(false);
                };
                let next = (1..answers.len())
                    .map(|offset| {
                        if forward {
                            (index + offset) % answers.len()
                        } else {
                            (index + answers.len() - offset) % answers.len()
                        }
                    })
                    .map(|i| &answers[i])
                    .find(|a| !a.value.is_input());
                if let Some(next) = next {
                    self.queue_focus(&name, FocusTarget::Answer(next.id), Some(target));
                    next.activate()?;
                }
                Ok(true)
            }
            Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowRight) if !text => {
                if !repeat {
                    if !forward {
                        self.act(ctx, Action::Previous)?;
                    } else if item.status() != QuestionnaireStatus::Unanswered {
                        self.act(ctx, Action::Next)?;
                    }
                }
                Ok(true)
            }
            Key::Named(NamedKey::Enter) if answer.is_some() => {
                if !repeat && answer.is_some_and(|a| self.filled(&item, a)) {
                    self.act(ctx, Action::Confirm)?;
                }
                Ok(true)
            }
            Key::Character(key) if !text => {
                let mut letters = key.chars();
                let Some(first) = letters.next().filter(|_| letters.next().is_none()) else {
                    return Ok(false);
                };
                let Some(answer) = answers.iter().find(|answer| {
                    answer.view.get_val().shortcut == Some(first.to_ascii_uppercase())
                }) else {
                    return Ok(false);
                };
                if !repeat {
                    self.queue_focus(&name, FocusTarget::Answer(answer.id), Some(target));
                    answer.activate()?;
                }
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn filled(&self, item: &Item, answer: &super::super::answer::Answer) -> bool {
        if answer.value.is_input() {
            item.selected(answer.id) && answer.value.input_filled()
        } else {
            answer.view.get_val().selected
        }
    }
}

pub(in crate::questionnaire) fn install(
    root: &mut impl Widget,
    ctx: &mut BuildContext,
    model: &Rc<Model>,
    button: bool,
) {
    let id = root.id();
    let model = Rc::downgrade(model);
    root.on_keyboard_input(ctx, move |event, modifiers| {
        if event.event.state != ElementState::Pressed {
            return Ok(());
        }
        let Some(model) = model.upgrade().filter(|model| model.alive.get()) else {
            return Ok(());
        };
        let key = event.event.logical_key.clone();
        let repeat = event.event.repeat;
        let handled = model.key(&event.build_context()?, id, &key, modifiers, repeat)?;
        if button
            && !handled
            && !repeat
            && key == Key::Named(NamedKey::Enter)
            && !modifiers.control_key()
            && !modifiers.super_key()
            && !modifiers.alt_key()
        {
            event.request_activation(id);
        }
        Ok(())
    });
}
