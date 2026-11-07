//! Provider-local stack and expiry. Animation completion belongs to the mounted row.
#[cfg(test)]
mod tests;
use super::{
    ToastEntry, ToastId, ToastKind, ToastPhase, ToastSwipe, ToastUpdate,
    manager::{Operation, Subscription, ToastManager},
    state::{Data, Stack},
};
use crate::owner::Owner;
use gfx_ui::{
    build::FrameCallbackTrigger,
    build::{BuildContext, Widget},
    ids::ElementId,
    var::{State, StateCell},
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
struct Expiry {
    total: Duration,
    remaining: Duration,
    running_since: Option<Instant>,
}
impl Expiry {
    fn new(duration: Duration, paused: bool, now: Instant) -> Self {
        Self {
            total: duration,
            remaining: duration,
            running_since: (!paused).then_some(now),
        }
    }
    fn pause(&mut self, now: Instant) {
        if let Some(start) = self.running_since.take() {
            self.remaining = self
                .remaining
                .saturating_sub(now.saturating_duration_since(start));
        }
    }
    fn resume(&mut self, now: Instant) {
        if self.running_since.is_none() {
            if self.remaining.is_zero() {
                self.remaining = self.total;
            }
            self.running_since = Some(now);
        }
    }
    fn deadline(self) -> Option<Instant> {
        self.running_since?.checked_add(self.remaining)
    }
}

pub(super) struct Record {
    pub id: ToastId,
    pub key: u64,
    token: Cell<u64>,
    data: RefCell<Data>,
    pub entry: State<ToastEntry>,
    pub stack: StateCell<Stack>,
    height: Cell<f32>,
    phase: Cell<ToastPhase>,
    limited: Cell<bool>,
    swipe: Cell<Option<ToastSwipe>>,
    update_key: Cell<u64>,
    expiry: Cell<Option<Expiry>>,
    pub owner: Cell<Option<ElementId>>,
    pub title: Cell<Option<ElementId>>,
    pub description: Cell<Option<ElementId>>,
    pub swipe_ignored: RefCell<Vec<ElementId>>,
}
impl Record {
    fn new(id: ToastId, token: u64, data: Data) -> Rc<Self> {
        let entry = ToastEntry {
            id: id.clone(),
            title: data.title.clone(),
            description: data.description.clone(),
            action_label: data.action.as_ref().map(|action| action.label.clone()),
            action_disabled: data.action.as_ref().is_some_and(|action| action.disabled),
            kind: data.kind,
            priority: data.priority,
            phase: ToastPhase::Starting,
            limited: false,
            update_key: 0,
        };
        Rc::new(Self {
            id,
            key: token,
            token: Cell::new(token),
            data: RefCell::new(data),
            entry: State::new(entry),
            stack: StateCell::new(Stack::default()),
            height: Cell::new(0.0),
            phase: Cell::new(ToastPhase::Starting),
            limited: Cell::new(false),
            swipe: Cell::new(None),
            update_key: Cell::new(0),
            expiry: Cell::new(None),
            owner: Cell::new(None),
            title: Cell::new(None),
            description: Cell::new(None),
            swipe_ignored: RefCell::new(Vec::new()),
        })
    }
    fn publish(&self, stack: Stack) {
        let data = self.data.borrow();
        let entry = ToastEntry {
            id: self.id.clone(),
            title: data.title.clone(),
            description: data.description.clone(),
            action_label: data.action.as_ref().map(|action| action.label.clone()),
            action_disabled: data.action.as_ref().is_some_and(|action| action.disabled),
            kind: data.kind,
            priority: data.priority,
            phase: stack.phase,
            limited: stack.limited,
            update_key: self.update_key.get(),
        };
        drop(data);
        self.stack.set_if_changed(stack);
        self.entry.set_if_changed(entry);
    }
    pub fn action(&self) -> Option<super::ToastActionSpec> {
        self.data.borrow().action.clone()
    }
    pub fn natural_height(&self) -> f32 {
        self.height.get()
    }
    fn deadline(&self) -> Option<Instant> {
        self.expiry.get()?.deadline()
    }
    fn open(&self) -> bool {
        self.phase.get() != ToastPhase::Ending
    }
    pub fn interactive(&self) -> bool {
        self.open() && !self.limited.get()
    }
}

pub(super) struct Store {
    pub owner: Owner,
    live: Cell<bool>,
    entries: RefCell<Vec<Rc<Record>>>,
    pub revision: StateCell<u64>,
    pub expanded: StateCell<bool>,
    hover: Cell<bool>,
    focus: Cell<bool>,
    pub focused_record: Cell<Option<u64>>,
    pub restore_focus: Cell<bool>,
    timeout: Cell<Duration>,
    limit: Cell<usize>,
    timer: RefCell<Option<FrameCallbackTrigger>>,
    armed: Cell<Option<Instant>>,
    pub manager: ToastManager,
    local: RefCell<Option<Subscription>>,
    external: RefCell<Option<Subscription>>,
}
impl Store {
    pub fn new(ctx: &mut BuildContext, root: &impl Widget) -> gfx_ui::errors::Result<Rc<Self>> {
        let store = Rc::new(Self {
            owner: Owner::new(ctx, root, "ToastProvider")?,
            live: Cell::new(true),
            entries: RefCell::default(),
            revision: StateCell::new(0),
            expanded: StateCell::new(false),
            hover: Cell::new(false),
            focus: Cell::new(false),
            focused_record: Cell::new(None),
            restore_focus: Cell::new(false),
            timeout: Cell::new(Duration::from_secs(5)),
            limit: Cell::new(3),
            timer: RefCell::default(),
            armed: Cell::new(None),
            manager: ToastManager::default(),
            local: RefCell::default(),
            external: RefCell::default(),
        });
        let weak = Rc::downgrade(&store);
        let timer = ctx.frame_callback(root.id(), move || {
            if let Some(store) = weak.upgrade().filter(|store| store.live()) {
                store.armed.set(None);
                store.expire(Instant::now());
            }
            Ok(())
        })?;
        store.timer.replace(Some(timer));
        store.local.replace(Some(store.manager.subscribe(&store)));
        let lease = StoreLease(Rc::downgrade(&store));
        ctx.on_unmount(root.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(store)
    }

    pub fn live(&self) -> bool {
        self.live.get()
    }
    pub fn configure(
        self: &Rc<Self>,
        timeout: Duration,
        limit: usize,
        manager: Option<&ToastManager>,
    ) {
        self.timeout.set(timeout);
        self.limit.set(limit);
        self.external.replace(
            manager
                .filter(|external| !external.same(&self.manager))
                .map(|external| external.subscribe(self)),
        );
        self.publish();
    }
    pub fn entries(&self) -> Vec<Rc<Record>> {
        self.entries.borrow().clone()
    }
    pub fn record(&self, id: &ToastId) -> Option<Rc<Record>> {
        self.entries
            .borrow()
            .iter()
            .find(|item| &item.id == id)
            .cloned()
    }
    pub fn is_current(&self, record: &Record) -> bool {
        self.live()
            && self
                .record(&record.id)
                .is_some_and(|current| current.key == record.key)
    }
    pub fn accept(&self, operation: Operation) {
        if !self.live() {
            return;
        }
        let now = Instant::now();
        match operation {
            Operation::Add(id, patch, token) => self.add(id, patch, token, now),
            Operation::Update(id, patch, expected) => {
                if let Some(record) = self.record(&id).filter(|record| {
                    record.open() && expected.is_none_or(|token| record.token.get() == token)
                }) {
                    self.update(&record, patch, false, now);
                }
            }
            Operation::Close(id) => {
                self.close_where(|record| id.as_ref().is_none_or(|id| record.id == *id), None)
            }
        }
    }
    fn add(&self, id: ToastId, patch: ToastUpdate, token: u64, now: Instant) {
        if let Some(previous) = self.record(&id) {
            if previous.open() {
                previous.token.set(token);
                self.update(&previous, patch, true, now);
                return;
            }
            // Replacement of an exiting ID retires its incarnation without a second remove hook.
            self.entries
                .borrow_mut()
                .retain(|item| item.key != previous.key);
        }
        let mut data = Data::default();
        data.apply(patch);
        let record = Record::new(id, token, data);
        self.set_expiry(&record, now);
        self.entries.borrow_mut().insert(0, record);
        self.list_changed();
        self.arm(now);
    }
    fn update(&self, record: &Record, patch: ToastUpdate, restart: bool, now: Instant) {
        let timeout_present = patch.timeout.is_some();
        let (was_loading, old_timeout, kind, timeout) = {
            let mut data = record.data.borrow_mut();
            let was_loading = data.kind == ToastKind::Loading;
            let old_timeout = data.timeout.resolve(self.timeout.get());
            data.apply(patch);
            (
                was_loading,
                old_timeout,
                data.kind,
                data.timeout.resolve(self.timeout.get()),
            )
        };
        record
            .update_key
            .set(record.update_key.get().wrapping_add(1));
        if kind == ToastKind::Loading || timeout.is_zero() {
            record.expiry.set(None);
        } else if was_loading
            || old_timeout != timeout
            || timeout_present
            || restart
            || record.expiry.get().is_none()
        {
            record
                .expiry
                .set(Some(Expiry::new(timeout, self.expanded.get_val(), now)));
        }
        self.publish();
        self.arm(now);
    }
    fn set_expiry(&self, record: &Record, now: Instant) {
        let data = record.data.borrow();
        let timeout = data.timeout.resolve(self.timeout.get());
        record.expiry.set(
            (data.kind != ToastKind::Loading && !timeout.is_zero())
                .then(|| Expiry::new(timeout, self.expanded.get_val(), now)),
        );
    }
    pub fn close(&self, record: &Record, swipe: Option<ToastSwipe>) {
        self.close_where(|item| item.key == record.key, swipe)
    }
    fn close_where(&self, predicate: impl Fn(&Record) -> bool, swipe: Option<ToastSwipe>) {
        let mut callbacks = Vec::new();
        let mut changed = false;
        for record in self.entries() {
            if record.open() && predicate(&record) {
                record.phase.set(ToastPhase::Ending);
                record.swipe.set(swipe);
                record.expiry.set(None);
                changed = true;
                if self.focused_record.get() == Some(record.key) {
                    self.restore_focus.set(true);
                }
                if let Some(callback) = record.data.borrow().on_close.clone() {
                    callbacks.push(callback);
                }
            }
        }
        if !changed {
            return;
        }
        if !self.entries.borrow().iter().any(|record| record.open()) {
            self.hover.set(false);
            self.focus.set(false);
            self.expanded.set_if_changed(false);
        }
        self.publish();
        self.arm(Instant::now());
        for callback in callbacks {
            callback();
        }
    }
    pub fn complete_open(&self, record: &Record) {
        if record.phase.get() == ToastPhase::Starting && self.is_current(record) {
            record.phase.set(ToastPhase::Open);
            self.publish();
        }
    }
    pub fn complete_exit(&self, record: &Record) {
        if record.open() || !self.is_current(record) {
            return;
        }
        self.entries
            .borrow_mut()
            .retain(|item| item.key != record.key);
        self.list_changed();
        let callback = record.data.borrow().on_remove.clone();
        if let Some(callback) = callback {
            callback();
        }
    }
    pub fn measure(&self, record: &Record, height: f32) {
        if height.is_finite()
            && height >= 0.0
            && record.height.replace(height) != height
            && self.is_current(record)
        {
            self.publish();
        }
    }
    pub fn set_hover(&self, value: bool) {
        if self.hover.replace(value) != value {
            self.activity(Instant::now());
        }
    }
    pub fn set_focus(&self, value: bool) {
        if self.focus.replace(value) != value {
            self.activity(Instant::now());
        }
    }
    fn activity(&self, now: Instant) {
        let expanded = (self.hover.get() || self.focus.get())
            && self.entries.borrow().iter().any(|record| record.open());
        if self.expanded.get_val() == expanded {
            return;
        }
        self.expanded.set(expanded);
        for record in self.entries() {
            if let Some(mut expiry) = record.expiry.get() {
                if expanded {
                    expiry.pause(now);
                } else {
                    expiry.resume(now);
                }
                record.expiry.set(Some(expiry));
            }
        }
        self.publish();
        self.arm(now);
    }
    fn expire(&self, now: Instant) {
        self.close_where(
            |record| record.deadline().is_some_and(|deadline| deadline <= now),
            None,
        );
        self.arm(now);
    }
    fn arm(&self, now: Instant) {
        let deadline = self
            .entries
            .borrow()
            .iter()
            .filter_map(|record| record.deadline())
            .min();
        if self.armed.get() == deadline {
            return;
        }
        let timer = self.timer.borrow();
        let Some(timer) = timer.as_ref() else {
            return;
        };
        if let Some(deadline) = deadline {
            if timer.request_after(deadline.saturating_duration_since(now)) {
                self.armed.set(Some(deadline));
            }
        } else {
            timer.cancel();
            self.armed.set(None);
        }
    }
    fn list_changed(&self) {
        self.publish();
        self.revision.set(self.revision.get_val().wrapping_add(1));
    }
    fn publish(&self) {
        let entries = self.entries();
        let front_height = entries
            .iter()
            .find(|record| record.open())
            .map_or(0.0, |record| record.height.get());
        let mut index = 0;
        let mut offset = 0.0;
        for (dom_index, record) in entries.iter().enumerate() {
            let open = record.open();
            if open {
                record.limited.set(index >= self.limit.get());
            }
            record.publish(Stack {
                index: if open { index } else { dom_index },
                offset,
                front_height,
                expanded: self.expanded.get_val(),
                limited: record.limited.get(),
                phase: record.phase.get(),
                swipe: record.swipe.get(),
            });
            if open {
                offset += record.height.get();
                index += 1;
            }
        }
    }
}
struct StoreLease(Weak<Store>);
impl Drop for StoreLease {
    fn drop(&mut self) {
        if let Some(store) = self.0.upgrade() {
            store.live.set(false);
            if let Some(timer) = store.timer.take() {
                timer.cancel();
            }
            store.external.take();
            store.local.take();
            store.entries.borrow_mut().clear();
        }
    }
}
