use super::*;

#[test]
fn programmatic_motion_stays_silent_until_a_viewport_interaction() {
    let now = Instant::now();
    let mut c = Clock::default();
    c.scroll_event((30., 40.), now);
    assert_eq!(c.state, ScrollActivity::default());
    c.user = true;
    c.scroll_event((30., 60.), now + Duration::from_millis(10));
    // The source remembers the previous user-reported position, not silent programmatic positions.
    assert!(c.state.scrolling_x && c.state.scrolling_y);
    c.expire(now + Duration::from_millis(110));
    assert!(!c.user);
    c.scroll_event((80., 90.), now + Duration::from_millis(120));
    c.expire(now + Duration::from_millis(510));
    assert!(!c.state.scrolling_x && !c.state.scrolling_y);
    assert!(c.next().is_none());
}
#[test]
fn axes_expire_independently_and_repeated_motion_restarts_only_that_axis() {
    let now = Instant::now();
    let mut c = Clock::default();
    c.direct_scroll((20., 0.), now);
    c.direct_scroll((20., 30.), now + Duration::from_millis(100));
    c.direct_scroll((20., 40.), now + Duration::from_millis(400));
    c.expire(now + Duration::from_millis(500));
    assert!(!c.state.scrolling_x && c.state.scrolling_y);
    c.expire(now + Duration::from_millis(899));
    assert!(c.state.scrolling_y);
    c.expire(now + Duration::from_millis(900));
    assert_eq!(c.state, ScrollActivity::default());
    assert!(c.next().is_none());
}
#[test]
fn viewport_input_remains_user_driven_until_one_hundred_ms_without_scroll_events() {
    let now = Instant::now();
    let mut c = Clock {
        user: true,
        ..Default::default()
    };
    for t in [0, 90, 180, 270] {
        let at = now + Duration::from_millis(t);
        c.expire(at);
        assert!(c.user);
        c.scroll_event((0., t as f32 + 1.), at);
    }
    c.expire(now + Duration::from_millis(369));
    assert!(c.user && c.state.scrolling_y);
    c.expire(now + Duration::from_millis(370));
    assert!(!c.user && c.state.scrolling_y);
    c.expire(now + Duration::from_millis(770));
    assert_eq!(c.state, ScrollActivity::default());
}

#[test]
fn synchronous_activity_observers_can_cancel_without_reserving_a_stale_frame() {
    gfx_ui::testing::with_build_context(|ctx| {
        let root = gfx_ui::elements::Rect::build(ctx).unwrap();
        let a = Activity::new(ctx, root.as_ref()).unwrap();
        let weak = Rc::downgrade(&a);
        let _watch = a.state.watch(move |state| {
            if state.scrolling_y {
                weak.upgrade()
                    .unwrap()
                    .end_drag(ScrollOrientation::Vertical)
                    .unwrap();
            }
        });
        a.drag(ScrollOrientation::Vertical).unwrap();
        assert_eq!(a.state.get_val(), ScrollActivity::default());
        assert!(
            a.scheduled.get().is_none(),
            "an application callback cancelled the only scroll deadline"
        );
    });
}
