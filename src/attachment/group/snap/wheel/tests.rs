use super::*;
use crate::attachment::group::snap::{Area, Geometry};
use gfx_ui::{build::Widget, elements::Rect, lib::taffy::Direction, testing::with_build_context};

fn geometry(direction: Direction, middle: f32, maximum: f32) -> Geometry {
    Geometry {
        direction,
        maximum,
        areas: [0., middle, 552.]
            .into_iter()
            .enumerate()
            .map(|(index, start)| Area::new(ElementId::new(index as u64 + 1), start, 264., 340.))
            .collect(),
    }
}

fn seek(ctx: &mut BuildContext, model: &Scroll, millis: f64) -> f32 {
    model
        .wheel_motion
        .borrow()
        .as_ref()
        .unwrap()
        .seek(millis)
        .unwrap();
    ctx.motion_manager.update_animations().unwrap();
    model.offset.get_val()
}

#[test]
fn wheel_moves_immediately_and_eases_from_the_raw_offset_in_both_directions() {
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        for direction in [Direction::Ltr, Direction::Rtl] {
            let model = Rc::new(Scroll::default());
            model.update_geometry(&mut geometry(direction, 276., 476.));
            let sign = if direction.is_rtl() { 1. } else { -1. };
            assert!(
                model
                    .apply_wheel(ctx, owner.id(), model.relative_to(sign * 230.))
                    .unwrap()
            );
            assert_eq!(model.offset.get_val(), 230.);
            let quarter = seek(ctx, &model, 50.);
            assert!((234. ..236.).contains(&quarter), "{quarter}");
            assert!((seek(ctx, &model, 100.) - 251.).abs() < 0.001);
            assert_eq!(seek(ctx, &model, 200.), 272.);
            assert!(model.wheel_motion.borrow().is_none());
            assert!(
                model
                    .apply_wheel(ctx, owner.id(), model.relative_to(sign * 600.))
                    .unwrap()
            );
            assert_eq!(model.offset.get_val(), 476.);
            assert!(model.wheel_motion.borrow().is_none());
            assert!(
                !model
                    .apply_wheel(ctx, owner.id(), model.relative_to(sign * 10.))
                    .unwrap()
            );
            assert_eq!(model.offset.get_val(), 476.);
        }
    });
}

#[test]
fn wheel_burst_uses_the_current_sample_and_keyboard_and_programmatic_scroll_retire_playback() {
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let model = Rc::new(Scroll::default());
        model.update_geometry(&mut geometry(Direction::Ltr, 276., 476.));
        assert!(model.apply_wheel(ctx, owner.id(), 70.).unwrap());
        let first = seek(ctx, &model, 50.);
        assert!((60. ..62.).contains(&first), "{first}");
        let first_control = model.wheel_motion.borrow().as_ref().unwrap().clone();
        assert!(
            model
                .apply_wheel(ctx, owner.id(), model.relative_to(-70.))
                .unwrap()
        );
        assert!(!first_control.is_alive());
        assert!((model.offset.get_val() - first - 70.).abs() < 0.001);
        let second = seek(ctx, &model, 50.);
        assert!((113. ..116.).contains(&second), "{second}");
        assert!(
            model
                .apply_wheel(ctx, owner.id(), model.relative_to(-70.))
                .unwrap()
        );
        assert!((model.offset.get_val() - second - 70.).abs() < 0.001);
        assert_eq!(seek(ctx, &model, 200.), 272.);

        assert!(model.apply_wheel(ctx, owner.id(), 360.).unwrap());
        assert!(model.key_step(true));
        assert_eq!(model.offset.get_val(), 476.);
        ctx.motion_manager.update_animations().unwrap();
        assert_eq!(model.offset.get_val(), 476.);

        assert!(model.apply_wheel(ctx, owner.id(), 360.).unwrap());
        model.snap_to(0.);
        ctx.motion_manager.update_animations().unwrap();
        assert_eq!(model.offset.get_val(), 0.);
    });
}

#[test]
fn reflow_preserves_the_wheel_trajectory_and_focus_and_unmount_replace_it() {
    with_build_context(|ctx| {
        let mut owner = Rect::build(ctx).unwrap();
        let model = Rc::new(Scroll::default());
        model.update_geometry(&mut geometry(Direction::Ltr, 276., 476.));
        assert!(model.apply_wheel(ctx, owner.id(), 230.).unwrap());
        let pre_resize = seek(ctx, &model, 50.);
        assert!(model.update_geometry(&mut geometry(Direction::Ltr, 276., 526.)));
        assert_eq!(model.offset.get_val(), pre_resize);
        assert!((seek(ctx, &model, 100.) - 251.).abs() < 0.001);
        assert!(model.update_geometry(&mut geometry(Direction::Ltr, 200., 400.)));
        let soon = seek(ctx, &model, 150.);
        assert!((265. ..268.).contains(&soon), "{soon}");
        assert_eq!(seek(ctx, &model, 200.), 196.);
        assert!(model.wheel_motion.borrow().is_none());

        assert!(model.apply_wheel(ctx, owner.id(), 240.).unwrap());
        assert!(model.reveal_focus(580., 610., 340.));
        ctx.motion_manager.update_animations().unwrap();
        assert_eq!(model.offset.get_val(), 400.);

        assert!(model.apply_wheel(ctx, owner.id(), 240.).unwrap());
        let handle = model.wheel_motion.borrow().as_ref().unwrap().clone();
        owner.drop_widget(ctx).unwrap();
        ctx.motion_manager.update_animations().unwrap();
        assert!(!handle.is_alive());
    });
}

#[test]
fn reflow_clamps_in_flight_samples_to_the_new_scroll_range() {
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let model = Rc::new(Scroll::default());
        model.update_geometry(&mut geometry(Direction::Ltr, 276., 476.));
        assert!(model.apply_wheel(ctx, owner.id(), 230.).unwrap());
        assert!(model.update_geometry(&mut geometry(Direction::Ltr, 276., 116.)));
        assert_eq!(model.offset.get_val(), 116.);
        assert_eq!(seek(ctx, &model, 100.), 116.);
        assert_eq!(seek(ctx, &model, 200.), 116.);
        assert!(model.wheel_motion.borrow().is_none());
    });
}

#[test]
fn wheel_snap_duration_is_bounded_and_tiny_corrections_remain_instant() {
    assert_eq!(settle_duration(0.1), None);
    for (distance, duration) in [
        (0.11, 200.),
        (120., 200.),
        (300., 150.),
        (480., 100.),
        (700., 100.),
    ] {
        assert_eq!(settle_duration(distance), Some(duration));
    }
}
