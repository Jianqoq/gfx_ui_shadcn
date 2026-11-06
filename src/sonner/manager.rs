use super::{
    CloseReason, SonnerEntry, SonnerId, SonnerKind, SonnerOptions, SonnerPromise, SwipeDirection,
    model::Model,
    state::{CustomContent, Notice, merge_options},
};
use gfx_ui::build::{BuildContext, FrameWidget};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, VecDeque},
    future::Future,
    rc::{Rc, Weak},
};

thread_local! {
    static GLOBAL: SonnerManager = SonnerManager::default();
}

struct History {
    notice: Rc<Notice>,
    closed: Option<CloseReason>,
}
#[derive(Default)]
struct Registry {
    rows: Vec<History>,
    indexes: HashMap<SonnerId, usize>,
    next_id: i64,
}

#[derive(Clone)]
pub(super) struct Dismissal {
    pub notice: Rc<Notice>,
    pub swipe: Option<(SwipeDirection, (f32, f32))>,
}
#[derive(Clone)]
pub(super) enum Message {
    Upsert(Rc<Notice>),
    Dismiss(Dismissal),
}

struct Listener {
    model: Weak<Model>,
    alive: Cell<bool>,
}
pub(super) struct Subscription(Rc<Listener>);
impl Drop for Subscription {
    fn drop(&mut self) {
        self.0.alive.set(false);
    }
}
#[derive(Default)]
struct Bus {
    registry: RefCell<Registry>,
    serial: Cell<u64>,
    listeners: RefCell<Vec<Weak<Listener>>>,
    queue: RefCell<VecDeque<Message>>,
    delivering: Cell<bool>,
}
struct Delivery<'a>(&'a Cell<bool>);
impl Drop for Delivery<'_> {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

#[derive(Clone, Default)]
pub struct SonnerManager(Rc<Bus>);

pub fn toast() -> SonnerManager {
    GLOBAL.with(Clone::clone)
}

impl SonnerManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub(super) fn subscribe(&self, model: &Rc<Model>) -> Subscription {
        let listener = Rc::new(Listener {
            model: Rc::downgrade(model),
            alive: Cell::new(true),
        });
        let mut listeners = self.0.listeners.borrow_mut();
        listeners.retain(|listener| listener.strong_count() != 0);
        listeners.push(Rc::downgrade(&listener));
        Subscription(listener)
    }

    pub(super) fn same(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    fn emit(&self, message: Message) {
        self.0.queue.borrow_mut().push_back(message);
        if self.0.delivering.replace(true) {
            return;
        }
        let _delivery = Delivery(&self.0.delivering);
        loop {
            let Some(message) = self.0.queue.borrow_mut().pop_front() else {
                break;
            };
            let listeners: Vec<_> = self
                .0
                .listeners
                .borrow()
                .iter()
                .filter_map(Weak::upgrade)
                .collect();
            for listener in listeners {
                if listener.alive.get()
                    && let Some(model) = listener.model.upgrade()
                {
                    model.accept(&message);
                }
            }
        }
    }

    fn add(
        &self,
        title: String,
        kind: SonnerKind,
        mut patch: SonnerOptions,
        custom: Option<CustomContent>,
    ) -> Rc<Notice> {
        let serial = self
            .0
            .serial
            .get()
            .checked_add(1)
            .expect("Sonner identities exhausted");
        self.0.serial.set(serial);
        let mut registry = self.0.registry.borrow_mut();
        let id = patch
            .id
            .take()
            .filter(|id| !matches!(id, SonnerId::Text(text) if text.is_empty()))
            .unwrap_or_else(|| {
                loop {
                    registry.next_id = registry
                        .next_id
                        .checked_add(1)
                        .expect("Sonner numeric IDs exhausted");
                    let id = SonnerId::Number(registry.next_id);
                    if !registry.indexes.contains_key(&id) {
                        break id;
                    }
                }
            });
        let existing = registry.indexes.get(&id).copied();
        let options = existing.map_or_else(SonnerOptions::default, |index| {
            registry.rows[index].notice.options.clone()
        });
        let notice = Rc::new(Notice {
            serial,
            id: id.clone(),
            kind,
            title,
            options: merge_options(options, patch),
            custom,
        });
        let record = History {
            notice: notice.clone(),
            closed: None,
        };
        if let Some(index) = existing {
            registry.rows[index] = record;
        } else {
            let index = registry.rows.len();
            registry.indexes.insert(id, index);
            registry.rows.push(record);
        }
        drop(registry);
        self.emit(Message::Upsert(notice.clone()));
        notice
    }

    pub fn show(
        &self,
        title: impl Into<String>,
        kind: SonnerKind,
        options: SonnerOptions,
    ) -> SonnerId {
        self.add(title.into(), kind, options, None).id.clone()
    }

    pub fn message(&self, title: impl Into<String>, options: SonnerOptions) -> SonnerId {
        self.show(title, SonnerKind::Default, options)
    }
    pub fn success(&self, title: impl Into<String>, options: SonnerOptions) -> SonnerId {
        self.show(title, SonnerKind::Success, options)
    }
    pub fn info(&self, title: impl Into<String>, options: SonnerOptions) -> SonnerId {
        self.show(title, SonnerKind::Info, options)
    }
    pub fn warning(&self, title: impl Into<String>, options: SonnerOptions) -> SonnerId {
        self.show(title, SonnerKind::Warning, options)
    }
    pub fn error(&self, title: impl Into<String>, options: SonnerOptions) -> SonnerId {
        self.show(title, SonnerKind::Error, options)
    }
    pub fn loading(&self, title: impl Into<String>, options: SonnerOptions) -> SonnerId {
        self.show(title, SonnerKind::Loading, options)
    }

    /// Publish a notification whose title content is provided by a native widget.
    /// The accessibility title describes that content to clients and history.
    pub fn custom<W: FrameWidget + 'static>(
        &self,
        accessibility_title: impl Into<String>,
        options: SonnerOptions,
        setup: impl Fn(&mut Box<W>, &mut BuildContext) -> gfx_ui::errors::Result<()> + 'static,
    ) -> SonnerId {
        let setup = Rc::new(setup);
        let custom = CustomContent(Rc::new(move |batch| {
            let setup = setup.clone();
            Ok(batch.push_with::<W, _>(move |widget, ctx| setup(widget, ctx))?)
        }));
        self.add(
            accessibility_title.into(),
            SonnerKind::Default,
            options,
            Some(custom),
        )
        .id
        .clone()
    }

    pub fn get_history(&self) -> Vec<SonnerEntry> {
        self.0
            .registry
            .borrow()
            .rows
            .iter()
            .map(|row| row.notice.snapshot(row.closed))
            .collect()
    }

    pub fn get_toasts(&self) -> Vec<SonnerEntry> {
        self.0
            .registry
            .borrow()
            .rows
            .iter()
            .filter(|row| row.closed.is_none())
            .map(|row| row.notice.snapshot(None))
            .collect()
    }

    fn current(&self, id: &SonnerId) -> Option<Rc<Notice>> {
        let registry = self.0.registry.borrow();
        let index = *registry.indexes.get(id)?;
        let row = &registry.rows[index];
        row.closed.is_none().then(|| row.notice.clone())
    }

    pub fn dismiss(&self, id: &SonnerId) -> bool {
        self.current(id)
            .is_some_and(|notice| self.finish(&notice, CloseReason::Dismissed, None))
    }

    pub fn dismiss_all(&self) {
        let active: Vec<_> = self
            .0
            .registry
            .borrow()
            .rows
            .iter()
            .filter(|row| row.closed.is_none())
            .map(|row| row.notice.clone())
            .collect();
        for notice in active {
            self.finish(&notice, CloseReason::Dismissed, None);
        }
    }

    pub(super) fn finish(
        &self,
        notice: &Rc<Notice>,
        reason: CloseReason,
        swipe: Option<(SwipeDirection, (f32, f32))>,
    ) -> bool {
        let mut registry = self.0.registry.borrow_mut();
        let Some(&index) = registry.indexes.get(&notice.id) else {
            return false;
        };
        let current = &mut registry.rows[index];
        if current.closed.is_some() || current.notice.serial != notice.serial {
            return false;
        }
        current.closed = Some(reason);
        drop(registry);
        self.emit(Message::Dismiss(Dismissal {
            notice: notice.clone(),
            swipe,
        }));
        let callback = match reason {
            CloseReason::Dismissed => notice.options.on_dismiss.as_ref(),
            CloseReason::Timeout => notice.options.on_auto_close.as_ref(),
            CloseReason::Action | CloseReason::Cancel => None,
        };
        if let Some(callback) = callback {
            callback(&notice.snapshot(Some(reason)));
        }
        true
    }

    /// Poll the returned task on the UI thread. A replaced or dismissed loading ID cannot
    /// receive the old task's result.
    pub fn promise<T, E, F>(
        &self,
        future: F,
        options: SonnerPromise<T, E>,
    ) -> (
        Option<SonnerId>,
        impl Future<Output = Result<T, E>> + use<T, E, F>,
    )
    where
        F: Future<Output = Result<T, E>>,
    {
        let loading = options.loading.as_ref().map(|title| {
            self.add(
                title.clone(),
                SonnerKind::Loading,
                options.options.clone(),
                None,
            )
        });
        let id = loading.as_ref().map(|loading| loading.id.clone());
        let manager = self.clone();
        let task = async move {
            let result = future.await;
            if loading.as_ref().is_none_or(|loading| {
                manager
                    .current(&loading.id)
                    .is_some_and(|current| current.serial == loading.serial)
            }) {
                let ((title, patch), kind) = match &result {
                    Ok(value) => ((options.success)(value), SonnerKind::Success),
                    Err(error) => ((options.error)(error), SonnerKind::Error),
                };
                let mut options = merge_options(options.options, patch);
                if let Some(loading) = loading {
                    options.id = Some(loading.id.clone());
                }
                manager.add(title, kind, options, None);
            }
            if let Some(finally) = options.finally {
                finally();
            }
            result
        };
        (id, task)
    }
}
