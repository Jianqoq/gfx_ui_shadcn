//! Listbox notifications compare the last user-selection baseline, not focus or value alone.
use super::*;
impl Model {
    fn notification_selection(&self) -> Vec<bool> {
        let order = self.0.list_order.borrow();
        let indices = self.0.list_indices.borrow();
        let mut reading = vec![false; order.len()];
        for option in &self.0.selection.borrow().options {
            if let Some(index) = indices.get(&option.key) {
                reading[*index] = option.selected;
            }
        }
        let mut index = 0;
        reading.retain(|_| {
            let live = self.live_list_item(order[index]);
            index += 1;
            live
        });
        reading
    }
    pub(super) fn remember_notification_selection(&self) {
        self.0
            .notification_selection
            .replace(self.notification_selection());
    }
    pub(super) fn clear_notification_selection(&self) {
        self.0.notification_selection.borrow_mut().clear();
    }
    pub(super) fn notification_flags(&self, changed: bool) -> (bool, bool) {
        if !self.0.selection.borrow().multiple {
            return (changed, changed);
        }
        let current = self.notification_selection();
        let mut previous = self.0.notification_selection.borrow_mut();
        // Empty/invalidated native listbox history emits change only and remains uninitialized.
        // A pointer/keyboard transaction initializes it; focus alone never does.
        if previous.is_empty() || previous.len() != current.len() {
            return (false, true);
        }
        let changed = *previous != current;
        *previous = current;
        (changed, changed)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_select::NativeSelectOptionProps;
    use gfx_ui::{
        elements::Rect,
        input::{Key, ModifiersState, NamedKey},
        testing::with_build_context,
    };
    fn with_multiple(test: impl FnOnce(&Model, &[ElementId], &Rc<RefCell<Vec<&'static str>>>)) {
        with_build_context(|ctx| {
            let root = Rect::build(ctx).unwrap();
            let model = Model::new(ctx, root.as_ref()).unwrap();
            let log = Rc::new(RefCell::new(Vec::new()));
            let input = log.clone();
            let change = log.clone();
            model
                .configure(
                    ctx,
                    &NativeSelectState::multiple(vec!["a".into(), "c".into()]),
                    NativeSelectEvents {
                        on_input: Some(Rc::new(move |_| {
                            input.borrow_mut().push("input");
                            Ok(())
                        })),
                        on_change: Some(Rc::new(move |_| {
                            change.borrow_mut().push("change");
                            Ok(())
                        })),
                    },
                )
                .unwrap();
            let mut parts = Vec::new();
            let mut leases = Vec::new();
            let mut ids = Vec::new();
            for (value, text) in [("a", "Apple"), ("b", "Banana"), ("c", "Cherry")] {
                let mut part = Rect::build(ctx).unwrap();
                ctx.add_child(root.id(), part.id()).unwrap();
                leases.push(
                    Node::new(
                        ctx,
                        part.as_mut(),
                        &model,
                        NativeSelectOptionProps::new(value, text),
                    )
                    .unwrap(),
                );
                ids.push(part.id());
                parts.push(part);
            }
            model.prepare(ctx).unwrap();
            test(&model, &ids, &log);
        });
    }
    #[test]
    fn listbox_select_all_is_one_transaction_with_the_cursor_at_the_end() {
        with_multiple(|model, ids, log| {
            let select_all = Key::Character("a".into());
            model.key(&select_all, ModifiersState::CONTROL).unwrap();
            assert_eq!(model.snapshot().selected_values, ["a", "b", "c"]);
            assert_eq!(model.0.listbox.cursor.get(), Some(ids[2]));
            model.key(&select_all, ModifiersState::CONTROL).unwrap();
            assert_eq!(&*log.borrow(), &["input", "change"]);
            model
                .key(&Key::Named(NamedKey::ArrowUp), ModifiersState::empty())
                .unwrap();
            assert_eq!(model.snapshot().selected_values, ["b"]);
        });
    }
    #[test]
    fn listbox_enter_and_plain_space_do_not_collapse_an_initial_selection() {
        for key in [NamedKey::Enter, NamedKey::Space] {
            with_multiple(|model, _, log| {
                model
                    .key(&Key::Named(key), ModifiersState::empty())
                    .unwrap();
                assert_eq!(model.snapshot().selected_values, ["a", "c"]);
                assert!(log.borrow().is_empty());
            });
        }
    }
    #[test]
    fn listbox_space_toggles_only_the_control_navigation_cursor_until_normal_navigation() {
        with_multiple(|model, _, log| {
            model
                .key(&Key::Named(NamedKey::ArrowDown), ModifiersState::CONTROL)
                .unwrap();
            assert!(log.borrow().is_empty());
            let plain = |key| {
                model
                    .key(&Key::Named(key), ModifiersState::empty())
                    .unwrap()
            };
            plain(NamedKey::Space);
            assert_eq!(model.snapshot().selected_values, ["a", "b", "c"]);
            plain(NamedKey::Space);
            assert_eq!(model.snapshot().selected_values, ["a", "c"]);
            plain(NamedKey::ArrowUp);
            plain(NamedKey::Space);
            assert_eq!(model.snapshot().selected_values, ["a"]);
            assert_eq!(&*log.borrow(), &["input", "change"].repeat(3));
        });
    }
    #[test]
    fn listbox_first_shift_uses_the_initial_selected_option_as_the_range_anchor() {
        with_multiple(|model, _, log| {
            for (key, expected) in [
                (NamedKey::ArrowDown, vec!["a", "b"]),
                (NamedKey::End, vec!["a", "b", "c"]),
                (NamedKey::Home, vec!["a"]),
            ] {
                model.key(&Key::Named(key), ModifiersState::SHIFT).unwrap();
                assert_eq!(model.snapshot().selected_values, expected);
            }
            assert_eq!(&*log.borrow(), &["input", "change"].repeat(3));
        });
    }
    #[test]
    fn listbox_history_is_armed_by_user_selection_not_by_focus_and_cleared_on_blur() {
        with_multiple(|model, ids, log| {
            model.view().focused.set(true);
            model.choose_accessibility(ids[1]).unwrap();
            assert_eq!(&*log.borrow(), &["change"]);
            model
                .key(&Key::Named(NamedKey::ArrowDown), ModifiersState::empty())
                .unwrap();
            log.borrow_mut().clear();
            model.choose_accessibility(ids[0]).unwrap();
            assert_eq!(&*log.borrow(), &["input", "change"]);
            model.blur().unwrap();
            model.view().focused.set(true);
            log.borrow_mut().clear();
            model.choose_accessibility(ids[1]).unwrap();
            assert_eq!(&*log.borrow(), &["change"]);
        });
    }
    #[test]
    fn restoring_last_notified_selection_after_a_dom_setter_does_not_dispatch_again() {
        with_multiple(|model, ids, log| {
            model
                .key(&Key::Named(NamedKey::ArrowDown), ModifiersState::empty())
                .unwrap();
            assert_eq!(model.snapshot().value, "b");
            log.borrow_mut().clear();
            model.context().set_value("missing").unwrap();
            model.choose_accessibility(ids[1]).unwrap();
            assert!(
                log.borrow().is_empty(),
                "actual value changed, but the native notification baseline was restored"
            );
        });
    }
}
