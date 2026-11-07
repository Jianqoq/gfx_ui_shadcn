//! Navigation moves virtual highlight. Enter dispatches the same command as activation.
use super::model::{CommandContext, Model};
use gfx_ui::{
    build::{BuildContext, Widget},
    input::{ElementState, Key, ModifiersState, NamedKey},
};
use std::rc::Rc;

enum Action {
    Step(isize),
    Edge(bool),
    Execute,
}
impl Model {
    pub(super) fn key(
        &self,
        ctx: &BuildContext,
        key: &Key,
        modifiers: ModifiersState,
        composing: bool,
    ) -> anyhow::Result<bool> {
        if composing {
            return Ok(false);
        }
        let config = self.config()?;
        let action = match key {
            Key::Named(NamedKey::ArrowDown) => Action::Step(1),
            Key::Named(NamedKey::ArrowUp) => Action::Step(-1),
            Key::Named(NamedKey::Home) => Action::Edge(false),
            Key::Named(NamedKey::End) => Action::Edge(true),
            Key::Named(NamedKey::Enter) => Action::Execute,
            Key::Character(key)
                if modifiers.control_key() && config.state.vim_bindings.get_val() =>
            {
                match key.as_str() {
                    "j" | "n" => Action::Step(1),
                    "k" | "p" => Action::Step(-1),
                    _ => return Ok(false),
                }
            }
            _ => return Ok(false),
        };
        let before = self.0.prepared.get();
        self.prepare(ctx)?;
        self.0.initializing.set(false);
        let (item, execute) = {
            let collection = self.0.collection.borrow();
            let enabled =
                |part: &&Rc<super::model::Part>| part.item().is_some_and(|i| !i.disabled.get_val());
            let items: Vec<_> = collection.visible_items.iter().filter(enabled).collect();
            let current = self.active_id();
            let index = current.and_then(|id| items.iter().position(|p| p.id == id));
            let find = |i: isize| -> Option<_> {
                let looping = config.state.loop_navigation.get_val();
                // An unmatched value has index -1. Up wraps to the last item even
                // when the attempted index is two positions below zero.
                if looping && i < 0 {
                    items.last().copied()
                } else if looping && i >= items.len() as isize {
                    items.first().copied()
                } else {
                    usize::try_from(i).ok().and_then(|i| items.get(i)).copied()
                }
            };
            let item = match action {
                Action::Execute => index.and_then(|i| items.get(i)).copied(),
                Action::Edge(last) => if last { items.last() } else { items.first() }.copied(),
                Action::Step(step) if modifiers.super_key() => if step > 0 {
                    items.last()
                } else {
                    items.first()
                }
                .copied(),
                Action::Step(step) => {
                    let group_target = if modifiers.alt_key() {
                        current
                            .and_then(|id| collection.group(id))
                            .and_then(|group| {
                                let list = collection.list.as_ref()?;
                                let groups = collection.ordered.get(&list.id)?;
                                let at = groups.iter().position(|p| p.id == group)?;
                                let candidate = |p: &Rc<super::model::Part>| {
                                    if p.visible.get_val() {
                                        collection.ordered.get(&p.id)?.iter().find(enabled)
                                    } else {
                                        None
                                    }
                                };
                                if step > 0 {
                                    groups[at + 1..].iter().find_map(candidate)
                                } else {
                                    groups[..at].iter().rev().find_map(candidate)
                                }
                            })
                    } else {
                        None
                    };
                    group_target.or_else(|| find(index.map_or(-1, |i| i as isize) + step))
                }
            };
            (item.cloned(), matches!(action, Action::Execute))
        };
        if let Some(item) = item {
            if execute {
                self.select_item(&item, true)?;
            } else {
                self.request_value(Some(item.item().unwrap().value.clone()), true)?;
                if self.0.prepared.get() == before {
                    self.reveal(ctx.tree)?;
                }
            }
        }
        Ok(true)
    }
}

pub(super) fn install_focus_keys(
    ctx: &mut BuildContext,
    widget: &mut impl Widget,
    context: impl Fn() -> Option<CommandContext> + 'static,
    root: bool,
) {
    let id = widget.id();
    widget.on_keyboard_input(ctx, move |e, modifiers| {
        if e.event.state != ElementState::Pressed || e.focused_element() != Some(id) {
            return Ok(());
        }
        let Some(model) = context().and_then(|c| c.model().ok()) else {
            return Ok(());
        };
        let key = e.event.logical_key.clone();
        let handled = {
            let ctx = e.build_context()?;
            model.key(&ctx, &key, modifiers, false)?
        };
        if handled
            && root
            && let Some(input) = model.0.input.get().or_else(|| model.0.list.get_val())
        {
            e.request_focus(input);
        }
        Ok(())
    });
}
