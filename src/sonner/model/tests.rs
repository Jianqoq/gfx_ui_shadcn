use super::*;
use crate::sonner::{SonnerDuration, SonnerId, SonnerOptions, SonnerPromise};
use gfx_ui::{elements::Rect, testing::with_build_context};
use std::{
    future::{Future, ready},
    pin::pin,
    task::{Context, Poll, Waker},
};

fn host(
    ctx: &mut BuildContext,
    manager: &SonnerManager,
    props: ToasterProps,
) -> (Box<Rect>, Rc<Model>) {
    let root = Rect::build(ctx).unwrap();
    let model = Model::new(ctx, root.as_ref()).unwrap();
    model.configure(props, manager.clone()).unwrap();
    model.size((820.0, 560.0));
    (root, model)
}

fn persistent(id: &str) -> SonnerOptions {
    SonnerOptions {
        id: Some(id.into()),
        duration: Some(SonnerDuration::Persistent),
        ..Default::default()
    }
}

#[test]
fn named_stacks_retain_identity_on_update_and_reject_stale_close() {
    with_build_context(|ctx| {
        let bus = SonnerManager::new();
        let (_root, first) = host(ctx, &bus, ToasterProps::default());
        let (_named_root, second) = host(
            ctx,
            &bus,
            ToasterProps {
                id: Some("status".into()),
                ..Default::default()
            },
        );
        let a = bus.success("Saved", persistent("a"));
        let b = bus.info("New", persistent("b"));
        let c = bus.warning(
            "Later",
            SonnerOptions {
                toaster_id: Some("status".into()),
                ..persistent("c")
            },
        );
        assert_eq!(
            first
                .entries
                .get_ref()
                .iter()
                .map(|row| &row.id)
                .collect::<Vec<_>>(),
            [&b, &a]
        );
        assert_eq!(second.entries.get_ref()[0].id, c);
        let before = first.rows()[1].clone();
        let stale = before.notice.get_ref().clone();
        bus.success(
            "Saved again",
            SonnerOptions {
                description: Some("One change".into()),
                ..persistent("a")
            },
        );
        assert!(Rc::ptr_eq(&first.rows()[1], &before));
        assert_eq!(first.entries.get_ref()[1].description, "One change");
        assert!(!bus.finish(&stale, CloseReason::Action, None));
        assert!(bus.dismiss(&a));
        assert!(!bus.dismiss(&a));
        assert_eq!(bus.get_toasts().len(), 2);
        assert_eq!(bus.get_history()[0].closed, Some(CloseReason::Dismissed));
        bus.success("Saved again", persistent("a"));
        assert!(!Rc::ptr_eq(&first.rows()[0], &before));
        assert_eq!(bus.get_history().len(), 3);
    });
}

#[test]
fn a_public_state_watcher_can_publish_during_manager_reconfiguration() {
    with_build_context(|ctx| {
        let original = SonnerManager::new();
        let (_root, model) = host(ctx, &original, ToasterProps::default());
        original.success("Old manager", persistent("old"));
        let replacement = SonnerManager::new();
        let entries = model.entries.clone();
        let fresh = replacement.clone();
        let _watch = model.entries.watch(move || {
            if entries.get_ref().is_empty() {
                fresh.info("New manager", persistent("new"));
            }
        });
        model
            .configure(ToasterProps::default(), replacement)
            .unwrap();
        assert_eq!(model.entries.get_ref()[0].id, SonnerId::from("new"));
        assert_eq!(model.rows().len(), 1);
    });
}

#[test]
fn collapsed_and_expanded_positions_keep_hidden_rows_for_promotion() {
    with_build_context(|ctx| {
        let bus = SonnerManager::new();
        let (_root, model) = host(
            ctx,
            &bus,
            ToasterProps {
                visible_toasts: 2,
                ..Default::default()
            },
        );
        let old = bus.message("old", persistent("old"));
        bus.message("middle", persistent("middle"));
        let front = bus.message("front", persistent("front"));
        bus.info(
            "top",
            SonnerOptions {
                position: Some(Position::TopCenter),
                ..persistent("top")
            },
        );
        let rows = model.rows();
        for (record, height) in rows.iter().zip([40.0, 74.0, 60.0, 75.0]) {
            model.measure(record, height);
        }
        let at = |i: usize| rows[i].stack.get_val();
        assert_eq!((at(0).x, at(0).anchor, at(0).width), (232.0, 24.0, 356.0));
        assert_eq!((at(1).x, at(1).anchor, at(1).width), (440.0, 536.0, 356.0));
        assert_eq!(
            (at(2).index, at(2).offset, at(2).target_height()),
            (1, 88.0, 40.0)
        );
        assert!(!at(3).visible);
        model.set_expanded(true);
        assert_eq!(at(2).target_height(), 60.0);
        assert!(bus.dismiss(&front));
        assert!(!at(3).visible, "exit retains its list index until removed");
        let exit = rows[1].exit.get().unwrap().at;
        model.tick(exit);
        assert!(at(3).visible);
        assert_eq!(model.entries.get_ref()[2].id, old);
        model
            .configure(
                ToasterProps {
                    direction: Direction::Rtl,
                    ..Default::default()
                },
                bus,
            )
            .unwrap();
        model.size((360.0, 560.0));
        assert_eq!((at(0).x, at(0).anchor, at(0).width), (48.0, 16.0, 328.0));
        assert_eq!((at(2).x, at(2).anchor, at(2).width), (16.0, 544.0, 328.0));
    });
}

#[test]
fn pause_resumes_remaining_time_and_callbacks_fire_once_per_notice() {
    with_build_context(|ctx| {
        let bus = SonnerManager::new();
        let (_root, model) = host(
            ctx,
            &bus,
            ToasterProps {
                expand: true,
                ..Default::default()
            },
        );
        let seen = Rc::new(Cell::new(0));
        let seen_at_close = seen.clone();
        let id = bus.info(
            "Timed",
            SonnerOptions {
                duration: Some(SonnerDuration::After(Duration::from_secs(2))),
                on_auto_close: Some(Rc::new(move |row| {
                    assert_eq!(row.closed, Some(CloseReason::Timeout));
                    seen_at_close.set(seen_at_close.get() + 1);
                })),
                ..Default::default()
            },
        );
        let row = model.rows()[0].clone();
        let initial = row.lifetime.get().unwrap().started.unwrap();
        model.suspended.set(true);
        model.sync_pause(false, initial + Duration::from_millis(750));
        model.tick(initial + Duration::from_secs(5));
        assert_eq!(seen.get(), 0);
        model.suspended.set(false);
        model.sync_pause(true, initial + Duration::from_secs(5));
        let due = initial + Duration::from_millis(6250);
        assert_eq!(row.lifetime.get().unwrap().deadline(), Some(due));
        model.tick(due);
        model.tick(due);
        assert_eq!(seen.get(), 1);
        assert_eq!(bus.get_history()[0].id, id);
        assert_eq!(bus.get_history()[0].closed, Some(CloseReason::Timeout));
        assert!(model.entries.get_ref().is_empty());
    });
}

#[test]
fn a_stale_promise_never_replaces_a_new_notice_with_the_same_id() {
    with_build_context(|ctx| {
        let bus = SonnerManager::new();
        let (_root, model) = host(ctx, &bus, ToasterProps::default());
        let promise = |id| SonnerPromise {
            loading: Some("Working".into()),
            options: persistent(id),
            success: Rc::new(|_: &u8| ("Finished".into(), SonnerOptions::default())),
            error: Rc::new(|_: &()| ("Failed".into(), SonnerOptions::default())),
            finally: None,
        };
        let (id, task) = bus.promise(ready(Ok(1)), promise("reuse"));
        let id = id.unwrap();
        bus.message("Replacement", persistent("reuse"));
        let cx = &mut Context::from_waker(Waker::noop());
        assert_eq!(pin!(task).poll(cx), Poll::Ready(Ok(1)));
        assert_eq!(model.entries.get_ref()[0].title, "Replacement");
        assert_eq!(model.entries.get_ref()[0].id, id);
        let (_, task) = bus.promise(ready(Ok(2)), promise("normal"));
        assert_eq!(model.entries.get_ref()[0].kind, SonnerKind::Loading);
        assert_eq!(pin!(task).poll(cx), Poll::Ready(Ok(2)));
        assert_eq!(model.entries.get_ref()[0].id, SonnerId::from("normal"));
        assert_eq!(model.entries.get_ref()[0].kind, SonnerKind::Success);
    });
}
