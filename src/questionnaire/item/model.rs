use super::*;
use crate::bindings::Bindings;
use crate::questionnaire::{QuestionnaireAnswerSnapshot, QuestionnaireStatus};
use gfx_ui::var::State;
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::questionnaire) enum TextPart {
    Title,
    Description,
    Error,
}

pub(in crate::questionnaire) struct Item {
    pub owner: Owner,
    pub id: ElementId,
    pub name: String,
    pub model: Weak<Model>,
    pub view: StateCell<QuestionnaireItemSnapshot>,
    pub title: State<Vec<ElementId>>,
    pub descriptions: State<Vec<ElementId>>,
    pub has_description: StateCell<bool>,
    on_status_change: RefCell<Option<QuestionnaireStatusHandler>>,
    disabled: StateCell<bool>,
    invalid: StateCell<bool>,
    required: StateCell<bool>,
    multiple: StateCell<bool>,
    answers: RefCell<HashMap<ElementId, Weak<Answer>>>,
    text: RefCell<HashMap<ElementId, (TextPart, Weak<()>)>>,
    order: RefCell<Vec<ElementId>>,
    selected: RefCell<HashSet<ElementId>>,
    skipped: Cell<bool>,
    attempted: Cell<bool>,
    resetting: Cell<bool>,
    alive: Cell<bool>,
    sources: Bindings,
}
impl Item {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        model: &Rc<Model>,
        name: &str,
    ) -> gfx_ui::errors::Result<Rc<Self>> {
        let item = Rc::new(Self {
            owner: Owner::new(ctx, root, "QuestionnaireItem")?,
            id: root.id(),
            model: Rc::downgrade(model),
            name: name.to_owned(),
            view: StateCell::new(QuestionnaireItemSnapshot::default()),
            title: State::default(),
            descriptions: State::default(),
            has_description: StateCell::new(false),
            on_status_change: RefCell::default(),
            disabled: StateCell::new(false),
            invalid: StateCell::new(false),
            required: StateCell::new(false),
            multiple: StateCell::new(false),
            answers: RefCell::default(),
            text: RefCell::default(),
            order: RefCell::default(),
            selected: RefCell::default(),
            skipped: Cell::new(false),
            attempted: Cell::new(false),
            resetting: Cell::new(false),
            alive: Cell::new(true),
            sources: Bindings::default(),
        });
        let lease = ItemLease(Rc::downgrade(&item));
        ctx.on_unmount(root.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(item)
    }

    pub fn live(&self) -> bool {
        self.alive.get()
    }
    pub fn disabled(&self) -> bool {
        self.disabled.get_val()
    }
    pub fn required(&self) -> bool {
        self.required.get_val()
    }
    pub fn multiple(&self) -> bool {
        self.multiple.get_val()
    }

    pub fn configure(self: &Rc<Self>, props: QuestionnaireItemProps<'_>) {
        self.sources.clear();
        let before = self.multiple();
        self.on_status_change.replace(props.on_status_change);
        let pairs = [
            (props.disabled, self.disabled.clone(), false),
            (props.invalid, self.invalid.clone(), false),
            (props.required, self.required.clone(), false),
            (props.multiple, self.multiple.clone(), true),
        ];
        for (source, target, _) in &pairs {
            target.set_if_changed(source.get_val());
        }
        if before && !self.multiple() {
            self.keep_one();
        }
        for (source, target, mode) in pairs {
            let weak = Rc::downgrade(self);
            self.sources.watch(&source, move |next| {
                let Some(item) = weak.upgrade().filter(|item| item.live()) else {
                    return;
                };
                if target.get_val() != next {
                    target.set(next);
                    if mode && !next {
                        item.keep_one();
                    }
                    item.changed();
                }
            });
        }
        self.changed();
    }

    fn keep_one(&self) {
        let first = self
            .enabled()
            .iter()
            .find(|answer| self.selected(answer.id))
            .map(|answer| answer.id);
        self.selected.borrow_mut().retain(|id| Some(*id) == first);
    }

    pub fn retire(&self) {
        if self.alive.replace(false) {
            self.sources.clear();
            if let Some(model) = self.model.upgrade() {
                model.remove_item(self);
            }
        }
    }

    pub fn owns(&self, answer: &Answer) -> bool {
        self.live()
            && self
                .answers
                .borrow()
                .get(&answer.id)
                .and_then(Weak::upgrade)
                .is_some_and(|current| std::ptr::eq(current.as_ref(), answer))
    }
    pub fn register(
        self: &Rc<Self>,
        ctx: &BuildContext,
        answer: &Rc<Answer>,
        bindings: &Bindings,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        ctx.validate_owner(answer.id)?;
        let previous = self
            .answers
            .borrow_mut()
            .insert(answer.id, Rc::downgrade(answer))
            .and_then(|entry| entry.upgrade());
        // The widget's bindings already own one unmount hook. Retaining each old answer
        // there separately kept all its callbacks alive. Swap owners before retiring
        // bindings so reconfiguring the same answer preserves its selection.
        bindings.clear();
        let lease = answer.clone();
        bindings.on_retire(move || lease.retire());
        if let Some(checked) = answer
            .value
            .controlled_update(previous.as_ref().map(|a| &a.value))
        {
            self.update_selected(answer.id, checked, checked);
        } else if previous.is_none()
            && answer.value.default_selected()
            && (self.multiple() || self.selected.borrow().is_empty())
        {
            self.selected.borrow_mut().insert(answer.id);
        }
        if let Some(model) = self.model.upgrade() {
            model.invalidate_order();
        }
        answer.listen();
        Ok(())
    }
    pub fn remove_answer(&self, answer: &Answer) {
        if self.owns(answer) {
            self.answers.borrow_mut().remove(&answer.id);
            self.selected.borrow_mut().remove(&answer.id);
            if let Some(model) = self.model.upgrade() {
                model.invalidate_order();
            }
        }
    }
    pub fn register_text(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        id: ElementId,
        kind: TextPart,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        ctx.validate_owner(id)?;
        let token = Rc::new(());
        let lease = TextLease {
            owner: Rc::downgrade(self),
            id,
            token: token.clone(),
        };
        ctx.on_unmount(id, move |_| {
            drop(lease);
            Ok(())
        })?;
        self.text
            .borrow_mut()
            .insert(id, (kind, Rc::downgrade(&token)));
        if let Some(model) = self.model.upgrade() {
            model.invalidate_order();
        }
        Ok(())
    }
    pub fn set_order(&self, order: Vec<ElementId>) {
        self.order.replace(order);
    }
    pub fn owns_part(&self, id: ElementId) -> bool {
        self.answers.borrow().contains_key(&id) || self.text.borrow().contains_key(&id)
    }
    pub fn answers(&self) -> Vec<Rc<Answer>> {
        let registry = self.answers.borrow();
        self.order
            .borrow()
            .iter()
            .filter_map(|id| registry.get(id).and_then(Weak::upgrade))
            .collect()
    }
    pub fn enabled(&self) -> Vec<Rc<Answer>> {
        if self.disabled() {
            return Vec::new();
        }
        self.answers()
            .into_iter()
            .filter(|answer| !answer.disabled.get_val())
            .collect()
    }
    pub fn selected(&self, id: ElementId) -> bool {
        self.selected.borrow().contains(&id)
    }
    fn update_selected(&self, id: ElementId, selected: bool, clear_skip: bool) {
        if clear_skip {
            self.skipped.set(false);
        }
        let mut ids = self.selected.borrow_mut();
        if selected {
            if !self.multiple() {
                ids.clear();
            }
            ids.insert(id);
        } else {
            ids.remove(&id);
        }
    }
    pub fn select(&self, id: ElementId, selected: bool, clear_skip: bool) {
        if !self.resetting.get() {
            self.update_selected(id, selected, clear_skip);
            self.changed();
        }
    }
    pub fn status(&self) -> QuestionnaireStatus {
        if self.skipped.get() {
            QuestionnaireStatus::Skipped
        } else if self.enabled().iter().any(|answer| self.selected(answer.id)) {
            QuestionnaireStatus::Answered
        } else {
            QuestionnaireStatus::Unanswered
        }
    }
    fn valid(&self, status: QuestionnaireStatus) -> bool {
        self.disabled()
            || self.intentionally_skipped(status)
            || (!self.invalid.get_val() && status == QuestionnaireStatus::Answered)
    }
    fn intentionally_skipped(&self, status: QuestionnaireStatus) -> bool {
        !self.required() && status == QuestionnaireStatus::Skipped
    }
    pub fn invalid_target(&self) -> ElementId {
        let answers = self.enabled();
        answers
            .iter()
            .find(|a| self.selected(a.id) && a.value.input_marked_filled())
            .or(answers.first())
            .map_or(self.id, |a| a.id)
    }
    pub fn validate(&self, native: bool) -> Result<(), ElementId> {
        self.attempted.set(true);
        let result = if !self.valid(self.status()) {
            Err(self.invalid_target())
        } else if native {
            self.enabled()
                .into_iter()
                .find(|a| {
                    self.selected(a.id) && a.value.input_filled() && !a.value.report_validity()
                })
                .map_or(Ok(()), |a| Err(a.id))
        } else {
            Ok(())
        };
        self.changed();
        result
    }
    pub fn skip(&self) {
        self.selected.borrow_mut().clear();
        self.skipped.set(true);
        self.changed();
    }
    pub fn reset(&self) {
        self.resetting.set(true);
        self.attempted.set(false);
        self.skipped.set(false);
        let attached = self.selected.take();
        let answers = self.answers();
        for answer in &answers {
            answer.value.reset(attached.contains(&answer.id));
            if answer.value.default_selected()
                && (self.multiple() || self.selected.borrow().is_empty())
            {
                self.selected.borrow_mut().insert(answer.id);
            }
        }
        for answer in &answers {
            if let Some(checked) = answer.value.controlled() {
                self.update_selected(answer.id, checked, checked);
            }
        }
        self.resetting.set(false);
    }
    pub fn changed(&self) {
        if let Some(model) = self.model.upgrade() {
            model.refresh();
        }
    }

    pub fn publish(
        &self,
        active: bool,
        first: bool,
        last: bool,
        shortcut: impl Fn(&Answer, usize) -> Option<char>,
    ) {
        let old = self.view.get_val();
        let status = self.status();
        let disabled = self.disabled();
        let required = self.required();
        let multiple = self.multiple();
        let invalid = !disabled
            && !self.intentionally_skipped(status)
            && (self.invalid.get_val() || (self.attempted.get() && !self.valid(status)));
        self.view.set_if_changed(QuestionnaireItemSnapshot {
            active: active && !disabled,
            disabled,
            first: active && first,
            last: active && last,
            invalid,
            required,
            multiple,
            status,
        });
        let enabled = self.enabled();
        let has_input = enabled.iter().any(|answer| answer.value.is_input());
        let tab_radio = (!multiple)
            .then(|| {
                enabled
                    .iter()
                    .find(|answer| !answer.value.is_input() && self.selected(answer.id))
                    .or_else(|| enabled.iter().find(|answer| !answer.value.is_input()))
                    .map(|a| a.id)
            })
            .flatten();
        let mut position = 0;
        for answer in self.answers() {
            let disabled = disabled || answer.disabled.get_val();
            let input = answer.value.is_input();
            let key = if input || disabled {
                None
            } else {
                let key = shortcut(&answer, position);
                position += 1;
                key
            };
            let selected = if !input && status != QuestionnaireStatus::Skipped {
                answer
                    .value
                    .controlled()
                    .unwrap_or_else(|| self.selected(answer.id))
            } else {
                self.selected(answer.id)
            };
            if disabled || !selected || (old.active && !active) {
                answer.value.dismiss_report();
            }
            answer.view.set_if_changed(QuestionnaireAnswerSnapshot {
                disabled,
                invalid,
                selected,
                filled: if input {
                    answer.value.input_marked_filled()
                } else {
                    selected
                },
                multiple,
                shortcut: key,
            });
            answer
                .required
                .set_if_changed(required && !input && !multiple && !has_input);
            answer.tab_stop.set_if_changed(
                active && !disabled && (input || multiple || tab_radio == Some(answer.id)),
            );
        }
        let (titles, descriptions, errors) = self.text_parts();
        self.title.set_if_changed(titles);
        self.has_description
            .set_if_changed(!descriptions.is_empty());
        self.descriptions.set_if_changed(if invalid {
            descriptions.into_iter().chain(errors).collect()
        } else {
            descriptions
        });
        if old.status != status {
            let handler = self.on_status_change.borrow().clone();
            if let Some(handler) = handler {
                handler(status);
            }
        }
    }
    fn text_parts(&self) -> (Vec<ElementId>, Vec<ElementId>, Vec<ElementId>) {
        let parts = self.text.borrow();
        let (mut title, mut description, mut error) = (Vec::new(), Vec::new(), Vec::new());
        for id in self.order.borrow().iter().copied() {
            if let Some((part, token)) = parts.get(&id)
                && token.strong_count() > 0
            {
                match part {
                    TextPart::Title => title.push(id),
                    TextPart::Description => description.push(id),
                    TextPart::Error => error.push(id),
                }
            }
        }
        (title, description, error)
    }
}
struct ItemLease(Weak<Item>);
impl Drop for ItemLease {
    fn drop(&mut self) {
        if let Some(item) = self.0.upgrade() {
            item.retire();
        }
    }
}
struct TextLease {
    owner: Weak<Item>,
    id: ElementId,
    token: Rc<()>,
}
impl Drop for TextLease {
    fn drop(&mut self) {
        if let Some(item) = self.owner.upgrade() {
            let owns = item
                .text
                .borrow()
                .get(&self.id)
                .is_some_and(|(_, token)| token.ptr_eq(&Rc::downgrade(&self.token)));
            if owns {
                item.text.borrow_mut().remove(&self.id);
                if let Some(model) = item.model.upgrade() {
                    model.invalidate_order();
                }
            }
        }
    }
}
