use super::{
    ToastId, ToastKind, ToastOptions, ToastPromise, ToastTimeout, ToastUpdate, store::Store,
};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    future::Future,
    rc::{Rc, Weak},
};

thread_local! {
    static NEXT: Cell<u64> = const { Cell::new(0) };
    static TOAST: ToastManager = ToastManager::default();
}
fn sequence() -> u64 {
    NEXT.with(|cell| {
        let next = cell
            .get()
            .checked_add(1)
            .expect("Toast identities exhausted");
        cell.set(next);
        next
    })
}

#[derive(Clone)]
pub(super) enum Operation {
    Add(ToastId, ToastUpdate, u64),
    Update(ToastId, ToastUpdate, Option<u64>),
    Close(Option<ToastId>),
}
struct Listener {
    store: Weak<Store>,
    active: Cell<bool>,
}
pub(super) struct Subscription(Rc<Listener>);
impl Drop for Subscription {
    fn drop(&mut self) {
        self.0.active.set(false);
    }
}
#[derive(Default)]
struct Bus {
    listeners: RefCell<Vec<Weak<Listener>>>,
    operations: RefCell<VecDeque<Operation>>,
    delivering: Cell<bool>,
}
#[derive(Clone, Default)]
pub struct ToastManager(Rc<Bus>);

pub fn create_toast_manager() -> ToastManager {
    ToastManager::default()
}
pub fn toast() -> ToastManager {
    TOAST.with(Clone::clone)
}

impl ToastManager {
    pub(super) fn subscribe(&self, store: &Rc<Store>) -> Subscription {
        let listener = Rc::new(Listener {
            store: Rc::downgrade(store),
            active: Cell::new(true),
        });
        let mut listeners = self.0.listeners.borrow_mut();
        listeners.retain(|entry| entry.strong_count() > 0);
        listeners.push(Rc::downgrade(&listener));
        Subscription(listener)
    }
    pub(super) fn same(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
    fn emit(&self, operation: Operation) {
        self.0.operations.borrow_mut().push_back(operation);
        if self.0.delivering.replace(true) {
            return;
        }
        // Every listener sees the same order even when a close callback publishes another toast.
        loop {
            let Some(operation) = self.0.operations.borrow_mut().pop_front() else {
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
                if listener.active.get()
                    && let Some(store) = listener.store.upgrade()
                {
                    store.accept(operation.clone());
                }
            }
        }
        self.0.delivering.set(false);
    }
    fn add_with_token(&self, options: ToastOptions) -> (ToastId, u64) {
        let token = sequence();
        let id = options
            .id
            .filter(|id| !id.as_str().is_empty())
            .unwrap_or_else(|| ToastId::new(format!("toast-{token}")));
        self.emit(Operation::Add(id.clone(), options.content, token));
        (id, token)
    }
    pub fn add(&self, options: ToastOptions) -> ToastId {
        self.add_with_token(options).0
    }
    pub fn update(&self, id: &ToastId, patch: ToastUpdate) {
        self.emit(Operation::Update(id.clone(), patch, None));
    }
    pub fn close(&self, id: &ToastId) {
        self.emit(Operation::Close(Some(id.clone())));
    }
    pub fn close_all(&self) {
        self.emit(Operation::Close(None));
    }

    /// Adds loading immediately. Poll the returned future on the UI thread. Its resolution
    /// can only update the request that created it, even when the same toast ID is reused.
    pub fn promise<T, E, F>(
        &self,
        future: F,
        mut options: ToastPromise<T, E>,
    ) -> (ToastId, impl Future<Output = Result<T, E>> + use<T, E, F>)
    where
        F: Future<Output = Result<T, E>>,
    {
        options.loading.content.kind = Some(ToastKind::Loading);
        let (id, token) = self.add_with_token(options.loading);
        let target = id.clone();
        let manager = self.clone();
        let task = async move {
            let result = future.await;
            let mut patch = match &result {
                Ok(value) => (options.success)(value),
                Err(error) => (options.error)(error),
            };
            patch.kind = Some(if result.is_ok() {
                ToastKind::Success
            } else {
                ToastKind::Error
            });
            patch.timeout.get_or_insert(ToastTimeout::Default);
            manager.emit(Operation::Update(target, patch, Some(token)));
            result
        };
        (id, task)
    }
}
