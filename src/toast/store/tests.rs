use super::*;
use crate::toast::{ToastOptions, ToastPriority, ToastPromise, ToastTimeout, create_toast_manager};
use gfx_ui::{elements::Rect, testing::with_build_context};
use std::{
    future::{Future, ready},
    pin::pin,
    task::{Context, Poll, Waker},
};

fn make(ctx: &mut BuildContext) -> (Box<Rect>, Rc<Store>) {
    let root = Rect::build(ctx).unwrap();
    let store = Store::new(ctx, root.as_ref()).unwrap();
    (root, store)
}
fn message(id: &str, title: &str) -> ToastOptions {
    ToastOptions {
        id: Some(ToastId::new(id)),
        content: ToastUpdate {
            title: Some(title.into()),
            timeout: Some(ToastTimeout::Persistent),
            ..Default::default()
        },
    }
}

#[test]
fn limit_keeps_retained_rows_and_replacement_does_not_fire_the_old_remove() {
    with_build_context(|ctx| {
        let (_root, store) = make(ctx);
        store.configure(Duration::from_secs(5), 2, None);
        let closes = Rc::new(Cell::new(0));
        let removals = Rc::new(Cell::new(0));
        let a = store.manager.add(message("a", "A"));
        let b = store.manager.add(message("b", "B"));
        let mut c = message("c", "C");
        let closed = closes.clone();
        c.content.on_close = Some(Some(Rc::new(move || closed.set(closed.get() + 1))));
        let removed = removals.clone();
        c.content.on_remove = Some(Some(Rc::new(move || removed.set(removed.get() + 1))));
        let c = store.manager.add(c);
        assert!(store.record(&a).unwrap().stack.get_val().limited);
        assert!(!store.record(&b).unwrap().stack.get_val().limited);
        let original = store.record(&c).unwrap();
        store.manager.close(&c);
        store.manager.close(&c);
        store.manager.update(&c, ToastUpdate::title("stale"));
        assert!(!store.record(&a).unwrap().stack.get_val().limited);
        assert_eq!(closes.get(), 1);
        assert_eq!(original.entry.get_ref().title, "C");
        store.manager.add(message("c", "New"));
        store.complete_exit(&original);
        assert_eq!(removals.get(), 0);
        assert_ne!(store.record(&c).unwrap().key, original.key);
        assert_eq!(store.record(&c).unwrap().entry.get_ref().title, "New");
    });
}

#[test]
fn pause_uses_remaining_lifetime_and_update_restarts_only_when_specified() {
    with_build_context(|ctx| {
        let (_root, store) = make(ctx);
        let start = Instant::now();
        let id = ToastId::new("expiring");
        let timeout = ToastTimeout::After(Duration::from_secs(2));
        store.add(
            id.clone(),
            ToastUpdate {
                title: Some("A".into()),
                timeout: Some(timeout),
                ..Default::default()
            },
            1,
            start,
        );
        let item = store.record(&id).unwrap();
        store.hover.set(true);
        store.activity(start + Duration::from_millis(1250));
        let resumed = start + Duration::from_secs(20);
        store.expire(resumed);
        assert!(item.open());
        store.hover.set(false);
        store.activity(resumed);
        let due = resumed + Duration::from_millis(750);
        assert_eq!(item.deadline(), Some(due));
        store.update(
            &item,
            ToastUpdate::title("updated without extending"),
            false,
            resumed,
        );
        assert_eq!(item.deadline(), Some(due));
        store.update(
            &item,
            ToastUpdate {
                timeout: Some(timeout),
                ..Default::default()
            },
            false,
            resumed,
        );
        assert_eq!(item.deadline(), Some(resumed + Duration::from_secs(2)));
        store.expire(due);
        assert!(item.open());
        store.expire(resumed + Duration::from_secs(2));
        assert_eq!(item.stack.get_val().phase, ToastPhase::Ending);
    });
}

#[test]
fn promise_loading_is_persistent_and_cannot_overwrite_a_reused_id() {
    with_build_context(|ctx| {
        let (_root, store) = make(ctx);
        let (id, task) = store.manager.promise(
            ready(Ok::<_, &str>(42)),
            ToastPromise {
                loading: message("job", "Working"),
                success: Rc::new(|value| ToastUpdate::title(format!("Ready {value}"))),
                error: Rc::new(|value| ToastUpdate::title(*value)),
            },
        );
        let record = store.record(&id).unwrap();
        assert_eq!(record.entry.get_ref().kind, ToastKind::Loading);
        assert!(record.deadline().is_none());
        assert_eq!(
            pin!(task).poll(&mut Context::from_waker(Waker::noop())),
            Poll::Ready(Ok(42))
        );
        assert_eq!(record.entry.get_ref().title, "Ready 42");
        assert_eq!(record.entry.get_ref().kind, ToastKind::Success);
        assert!(record.deadline().is_some());
        let (_, stale) = store.manager.promise(
            ready(Err::<u32, _>("old error")),
            ToastPromise {
                loading: message("job", "Working again"),
                success: Rc::new(|_| ToastUpdate::default()),
                error: Rc::new(|value| ToastUpdate::title(*value)),
            },
        );
        store.manager.add(message("job", "Replacement"));
        assert_eq!(
            pin!(stale).poll(&mut Context::from_waker(Waker::noop())),
            Poll::Ready(Err("old error"))
        );
        assert_eq!(
            store.record(&id).unwrap().entry.get_ref().title,
            "Replacement"
        );
    });
}

#[test]
fn subscribers_get_the_same_reentrant_order_and_detach_with_the_native_owner() {
    with_build_context(|ctx| {
        let (first, left) = make(ctx);
        let (_second, right) = make(ctx);
        let manager = create_toast_manager();
        left.configure(Duration::from_secs(5), 3, Some(&manager));
        right.configure(Duration::from_secs(5), 3, Some(&manager));
        let nested = manager.clone();
        let mut entry = message("initial", "First");
        entry.content.priority = Some(ToastPriority::High);
        entry.content.on_close = Some(Some(Rc::new(move || {
            nested.add(message("followup", "Second"));
        })));
        let id = manager.add(entry);
        manager.close(&id);
        for store in [&left, &right] {
            let entries = store.entries();
            assert_eq!(entries[0].id.as_str(), "followup");
            assert_eq!(entries[1].id, id);
            assert_eq!(entries[1].stack.get_val().phase, ToastPhase::Ending);
        }
        ctx.remove(first.id()).unwrap();
        let id = manager.add(message("third", "Third"));
        assert!(!left.live());
        assert!(left.record(&id).is_none());
        assert!(right.record(&id).is_some());
    });
}
