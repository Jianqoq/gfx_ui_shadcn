use super::*;
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    motion::binding::{BindingId, BindingState, property::Keyframe},
    prelude::px,
};

const VIEWPORT: (f32, f32) = (280.0, 200.0);
const SHORT: Duration = Duration::from_secs(2);
const LONG: Duration = Duration::from_secs(4);

fn setup(
    ctx: &mut BuildContext,
    state: &CollapsibleState,
    hidden_until_found: bool,
) -> Box<Disclosure> {
    let mut ui = Disclosure::build(ctx).unwrap();
    ui.root.configure(ctx, state, Default::default()).unwrap();
    ui.panel.root.width(px(160.0));
    ui.panel
        .root
        .configure::<Rect, _>(
            ctx,
            &ui.root.context(),
            CollapsibleContentProps {
                hidden_until_found,
                ..Default::default()
            },
            |body, _| {
                body.height(px(60.0));
                Ok(())
            },
        )
        .unwrap();
    ui
}

fn binding(
    ctx: &mut BuildContext,
    owner: ElementId,
    duration: Duration,
    values: [f32; 3],
    output: &StateCell<f32>,
) -> BindingId {
    let output = output.clone();
    ctx.motion_manager
        .binding(owner, duration)
        .easing(Ease::Linear)
        .property(
            [0.0, 0.5, 1.0]
                .into_iter()
                .zip(values)
                .map(|(time, value)| Keyframe {
                    time,
                    value: value.into(),
                }),
            move |value| output.set_if_changed(value),
        )
        .build()
}

fn idle(ui: &mut Disclosure, ctx: &mut BuildContext) {
    crate::test_frames::idle(ui, ctx, VIEWPORT).unwrap();
}

fn seek(ctx: &mut BuildContext, id: BindingId, time: Duration, finish: bool) {
    if !finish {
        ctx.motion_manager.pause_animation(id);
    }
    ctx.motion_manager.get_mut(id).unwrap().seek(time);
    if finish {
        ctx.motion_manager.resume_animation(id);
    }
    ctx.motion_manager.update_animations().unwrap();
}

#[test]
fn authored_keyframes_hold_the_panel_until_the_last_track_finishes() {
    with_build_context(|ctx| {
        let state = CollapsibleState::new(true);
        let mut ui = setup(ctx, &state, false);
        let id = ui.panel.id();
        let panel = ui.panel.root.context();
        let policy = StateCell::new(MotionPolicy::Animated(SHORT));
        let opacity = StateCell::new(1.0);
        let offset = StateCell::new(0.0);
        let enter = binding(ctx, id, SHORT, [0.2, 0.6, 1.0], &opacity);
        let fade = binding(ctx, id, SHORT, [1.0, 0.4, 0.0], &opacity);
        let slide = binding(ctx, id, LONG, [0.0, 8.0, 24.0], &offset);
        ui.panel.root.surface_mut().opacity(&opacity);
        let base_opacity = opacity.clone();
        let base_offset = offset.clone();
        panel
            .configure_keyframes(
                ctx,
                &policy,
                CollapsiblePanelKeyframes {
                    enter: &[enter],
                    exit: &[fade, slide],
                },
                move |_| {
                    base_opacity.set_if_changed(1.0);
                    base_offset.set_if_changed(0.0);
                },
            )
            .unwrap();
        idle(ui.as_mut(), ctx);
        let body = panel.body_id().unwrap();
        let index = Reading::new(ctx, Rc::downgrade(&ui.get_base().get_redraw_signal()));
        assert_eq!(
            ctx.motion_manager.get(enter).unwrap().state(),
            BindingState::Pending
        );
        state.open.set(false);
        assert!(ctx.tree.has_node(body));
        idle(ui.as_mut(), ctx);
        seek(ctx, slide, LONG / 2, false);
        seek(ctx, fade, SHORT, true);
        idle(ui.as_mut(), ctx);
        assert_eq!(opacity.get_val(), 0.0);
        assert_eq!(offset.get_val(), 8.0);
        assert!(index.contains(ctx, id, "ending-style"));
        assert_eq!(panel.status(), CollapsibleContentStatus::Exiting);
        assert_eq!(panel.body_id(), Some(body));
        seek(ctx, slide, LONG, true);
        idle(ui.as_mut(), ctx);
        assert!(!ctx.tree.has_node(body));
        assert!(!index.is_mounted(ctx, id));
        assert_eq!(opacity.get_val(), 1.0);
        assert_eq!(offset.get_val(), 0.0);
    });
}

#[test]
fn authored_keyframes_restart_on_reversal_and_skip_find_and_reduced_motion() {
    with_build_context(|ctx| {
        let state = CollapsibleState::default();
        let mut ui = setup(ctx, &state, true);
        let id = ui.panel.id();
        let panel = ui.panel.root.context();
        let policy = StateCell::new(MotionPolicy::Animated(SHORT));
        let opacity = StateCell::new(1.0);
        let enter = binding(ctx, id, SHORT, [0.2, 0.6, 1.0], &opacity);
        let exit = binding(ctx, id, LONG, [1.0, 0.4, 0.0], &opacity);
        let base = opacity.clone();
        panel
            .configure_keyframes(
                ctx,
                &policy,
                CollapsiblePanelKeyframes {
                    enter: &[enter],
                    exit: &[exit],
                },
                move |_| {
                    base.set_if_changed(1.0);
                },
            )
            .unwrap();
        idle(ui.as_mut(), ctx);
        let body = panel.body_id().unwrap();
        assert!(panel.reveal().unwrap());
        idle(ui.as_mut(), ctx);
        assert_eq!(
            ctx.motion_manager.get(enter).unwrap().state(),
            BindingState::Pending
        );
        assert_eq!(opacity.get_val(), 1.0);
        state.open.set(false);
        idle(ui.as_mut(), ctx);
        seek(ctx, exit, LONG / 2, false);
        assert_eq!(opacity.get_val(), 0.4);
        state.open.set(true);
        idle(ui.as_mut(), ctx);
        assert_eq!(
            ctx.motion_manager.get(exit).unwrap().state(),
            BindingState::Pending
        );
        seek(ctx, enter, Duration::ZERO, false);
        assert_eq!(opacity.get_val(), 0.2);
        assert_eq!(panel.body_id(), Some(body));
        policy.set(MotionPolicy::Instant);
        idle(ui.as_mut(), ctx);
        assert_eq!(
            ctx.motion_manager.get(enter).unwrap().state(),
            BindingState::Pending
        );
        assert_eq!(opacity.get_val(), 1.0);
        state.open.set(false);
        idle(ui.as_mut(), ctx);
        assert_eq!(
            ctx.motion_manager.get(exit).unwrap().state(),
            BindingState::Pending
        );
        assert_eq!(panel.status(), CollapsibleContentStatus::Retained);
        assert_eq!(panel.body_id(), Some(body));
    });
}

#[test]
fn keyframe_configuration_rejects_foreign_or_duplicate_tracks_without_retiring_the_previous_exit() {
    with_build_context(|ctx| {
        let state = CollapsibleState::new(true);
        let mut ui = setup(ctx, &state, false);
        let panel = ui.panel.root.context();
        let policy = StateCell::new(MotionPolicy::Animated(SHORT));
        let opacity = StateCell::new(1.0);
        let exit = binding(ctx, ui.panel.id(), LONG, [1.0, 0.4, 0.0], &opacity);
        let foreign = binding(ctx, ui.root.id(), LONG, [1.0, 0.4, 0.0], &opacity);
        panel
            .configure_keyframes(
                ctx,
                &policy,
                CollapsiblePanelKeyframes {
                    enter: &[],
                    exit: &[exit],
                },
                |_| {},
            )
            .unwrap();
        idle(ui.as_mut(), ctx);
        state.open.set(false);
        idle(ui.as_mut(), ctx);
        for ids in [[exit, foreign], [exit, exit]] {
            assert!(
                panel
                    .configure_keyframes(
                        ctx,
                        &policy,
                        CollapsiblePanelKeyframes {
                            enter: &[],
                            exit: &ids
                        },
                        |_| {},
                    )
                    .is_err()
            );
            assert_eq!(
                ctx.motion_manager.get(exit).unwrap().state(),
                BindingState::Running
            );
        }
        panel
            .configure_keyframes(ctx, &policy, Default::default(), |_| {})
            .unwrap();
        idle(ui.as_mut(), ctx);
        assert_eq!(
            ctx.motion_manager.get(exit).unwrap().state(),
            BindingState::Pending
        );
        assert_eq!(panel.status(), CollapsibleContentStatus::Unmounted);
    });
}

#[test]
fn replacing_body_during_authored_exit_does_not_mount_closed_replacement() {
    use gfx_ui::elements::DynChildren;
    use std::cell::Cell;

    with_build_context(|ctx| {
        let state = CollapsibleState::new(true);
        let mut ui = setup(ctx, &state, false);
        let panel = ui.panel.root.context();
        let policy = StateCell::new(MotionPolicy::Animated(SHORT));
        let opacity = StateCell::new(1.0);
        let exit = binding(ctx, ui.panel.id(), LONG, [1.0, 0.4, 0.0], &opacity);
        panel
            .configure_keyframes(
                ctx,
                &policy,
                CollapsiblePanelKeyframes {
                    enter: &[],
                    exit: &[exit],
                },
                |_| {},
            )
            .unwrap();
        idle(ui.as_mut(), ctx);
        let body = panel.body_id().unwrap();
        state.open.set(false);
        idle(ui.as_mut(), ctx);
        assert_eq!(panel.status(), CollapsibleContentStatus::Exiting);
        let mounts = Rc::new(Cell::new(0));
        let counter = mounts.clone();
        ui.panel
            .root
            .configure::<DynChildren, _>(
                ctx,
                &ui.root.context(),
                Default::default(),
                move |_, _| {
                    counter.set(counter.get() + 1);
                    Ok(())
                },
            )
            .unwrap();
        idle(ui.as_mut(), ctx);
        assert_eq!(panel.status(), CollapsibleContentStatus::Unmounted);
        assert!(!ctx.tree.has_node(body));
        assert_eq!(
            ctx.motion_manager.get(exit).unwrap().state(),
            BindingState::Pending
        );
        assert_eq!(mounts.get(), 0);
        state.open.set(true);
        idle(ui.as_mut(), ctx);
        assert_eq!(mounts.get(), 1);
    });
}

#[test]
fn reveal_before_keyframe_configuration_does_not_skip_a_later_normal_open() {
    with_build_context(|ctx| {
        let state = CollapsibleState::default();
        let mut ui = setup(ctx, &state, true);
        let panel = ui.panel.root.context();
        idle(ui.as_mut(), ctx);
        assert!(panel.reveal().unwrap());
        idle(ui.as_mut(), ctx);
        state.open.set(false);
        idle(ui.as_mut(), ctx);
        let opacity = StateCell::new(1.0);
        let enter = binding(ctx, ui.panel.id(), SHORT, [0.2, 0.6, 1.0], &opacity);
        panel
            .configure_keyframes(
                ctx,
                &StateCell::new(MotionPolicy::Animated(SHORT)),
                CollapsiblePanelKeyframes {
                    enter: &[enter],
                    exit: &[],
                },
                |_| {},
            )
            .unwrap();
        state.open.set(true);
        idle(ui.as_mut(), ctx);
        assert_eq!(
            ctx.motion_manager.get(enter).unwrap().state(),
            BindingState::Running
        );
    });
}
