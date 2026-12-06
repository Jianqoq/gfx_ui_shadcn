use super::*;
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    motion::binding::{BindingId, property::Keyframe},
    prelude::px,
    props::BorderWidths,
    var::{DerivedCell, VariableCell},
};

const VIEWPORT: (f32, f32) = (320.0, 200.0);
const DURATION: Duration = Duration::from_secs(4);

fn height_binding(
    ctx: &mut BuildContext,
    owner: ElementId,
    from: VariableCell<f32>,
    to: VariableCell<f32>,
    height: &StateCell<Dimension>,
) -> BindingId {
    let height = height.clone();
    ctx.motion_manager
        .binding(owner, DURATION)
        .easing(Ease::Linear)
        .property(
            [
                Keyframe {
                    time: 0.0,
                    value: from,
                },
                Keyframe {
                    time: 1.0,
                    value: to,
                },
            ],
            move |value| height.set_if_changed(Dimension::length(value)),
        )
        .build()
}

fn settle(ui: &mut Disclosure, ctx: &mut BuildContext) {
    crate::test_frames::idle(ui, ctx, VIEWPORT).unwrap();
}

fn sample(ui: &mut Disclosure, ctx: &mut BuildContext, id: BindingId, finish: bool) {
    if !finish {
        ctx.motion_manager.pause_animation(id);
    }
    ctx.motion_manager
        .get_mut(id)
        .unwrap()
        .seek(if finish { DURATION } else { DURATION / 2 });
    if finish {
        ctx.motion_manager.resume_animation(id);
    }
    ctx.motion_manager.update_animations().unwrap();
    settle(ui, ctx);
}

#[test]
fn authored_dimension_keyframes_take_a_fresh_scroll_snapshot_per_direction() {
    with_build_context(|ctx| {
        let mut ui = Disclosure::build(ctx).unwrap();
        let state = CollapsibleState::default();
        ui.root.configure(ctx, &state, Default::default()).unwrap();
        let panel = ui.panel.root.context();
        let measured = panel.keyframe_dimensions_source().unwrap();
        let width = StateCell::new(Dimension::length(176.0));
        let height = StateCell::new(Dimension::auto());
        let body_height = StateCell::new(Dimension::length(32.0));
        ui.panel
            .root
            .surface_mut()
            .border_widths(BorderWidths::all(2.0));
        ui.panel.root.pad(px(8.0)).width(&width).height(&height);
        let body_source = body_height.clone();
        ui.panel
            .root
            .configure::<Rect, _>(
                ctx,
                &ui.root.context(),
                CollapsibleContentProps {
                    keep_mounted: true,
                    ..Default::default()
                },
                move |body, _| {
                    body.height(&body_source);
                    Ok(())
                },
            )
            .unwrap();
        let extent = DerivedCell::computed_eq([measured.dependency()], {
            let measured = measured.clone();
            move || measured.get_val().map_or(0.0, |size| size.height + 4.0)
        });
        let id = ui.panel.id();
        let entry = height_binding(ctx, id, 0.0.into(), (&extent).into(), &height);
        let exit = height_binding(ctx, id, (&extent).into(), 0.0.into(), &height);
        panel
            .configure_keyframes(
                ctx,
                &StateCell::new(MotionPolicy::Animated(DURATION)),
                CollapsiblePanelKeyframes {
                    enter: &[entry],
                    exit: &[exit],
                },
                move |_| height.set_if_changed(Dimension::auto()),
            )
            .unwrap();
        let check = |ctx: &BuildContext, dims, resolved| {
            assert_eq!(measured.get_val(), dims);
            assert_eq!(panel.transition_dimensions(), dims);
            assert_eq!(ctx.tree.size(id).unwrap().1, resolved);
        };
        settle(ui.as_mut(), ctx);
        check(ctx, None, 0.0);
        state.open.set(true);
        settle(ui.as_mut(), ctx);
        assert_eq!(
            ctx.tree.size(id).unwrap().1,
            20.0,
            "First frame must use the keyframe sample, not the expanded measurement"
        );
        sample(ui.as_mut(), ctx, entry, false);
        let entry_dims = Some(CollapsibleContentDimensions {
            width: 172.0,
            height: 48.0,
        });
        check(ctx, entry_dims, 26.0);
        width.set(Dimension::length(196.0));
        body_height.set(Dimension::length(65.0));
        settle(ui.as_mut(), ctx);
        check(ctx, entry_dims, 26.0);
        sample(ui.as_mut(), ctx, entry, true);
        check(ctx, None, 85.0);
        state.open.set(false);
        settle(ui.as_mut(), ctx);
        sample(ui.as_mut(), ctx, exit, false);
        let exit_dims = Some(CollapsibleContentDimensions {
            width: 192.0,
            height: 81.0,
        });
        check(ctx, exit_dims, 42.5);
        body_height.set(Dimension::length(78.0));
        settle(ui.as_mut(), ctx);
        check(ctx, exit_dims, 42.5);
        sample(ui.as_mut(), ctx, exit, true);
        check(ctx, None, 0.0);
    });
}

#[test]
fn authored_dimension_snapshot_includes_scroll_overflow_and_the_client_viewport() {
    with_build_context(|ctx| {
        let mut ui = Disclosure::build(ctx).unwrap();
        let state = CollapsibleState::new(true);
        ui.root.configure(ctx, &state, Default::default()).unwrap();
        let panel = ui.panel.root.context();
        let measured = panel.keyframe_dimensions_source().unwrap();
        ui.panel
            .root
            .surface_mut()
            .border_widths(BorderWidths::all(2.0));
        ui.panel
            .root
            .pad(px(8.0))
            .width(px(100.0))
            .height(px(100.0));
        ui.panel
            .root
            .configure::<Rect, _>(ctx, &ui.root.context(), Default::default(), |body, _| {
                body.width(px(164.0)).height(px(50.0));
                Ok(())
            })
            .unwrap();
        let id = ui.panel.id();
        let track = ctx
            .motion_manager
            .binding(id, DURATION)
            .property(
                [
                    Keyframe {
                        time: 0.0,
                        value: 1.0.into(),
                    },
                    Keyframe {
                        time: 1.0,
                        value: 0.0.into(),
                    },
                ],
                |_| {},
            )
            .build();
        panel
            .configure_keyframes(
                ctx,
                &StateCell::new(MotionPolicy::Animated(DURATION)),
                CollapsiblePanelKeyframes {
                    enter: &[],
                    exit: &[track],
                },
                |_| {},
            )
            .unwrap();
        settle(ui.as_mut(), ctx);
        assert_eq!(measured.get_val(), None);
        state.open.set(false);
        settle(ui.as_mut(), ctx);
        assert_eq!(
            measured.get_val(),
            Some(CollapsibleContentDimensions {
                width: 180.0,
                height: 96.0
            })
        );
        ui.drop_widget(ctx).unwrap();
        assert_eq!(measured.get_val(), None);
        assert!(panel.keyframe_dimensions_source().is_err());
    });
}

#[test]
fn zero_duration_exit_releases_its_measurement_before_the_frame_is_presented() {
    with_build_context(|ctx| {
        let mut ui = Disclosure::build(ctx).unwrap();
        let state = CollapsibleState::new(true);
        ui.root.configure(ctx, &state, Default::default()).unwrap();
        let panel = ui.panel.root.context();
        let measured = panel.keyframe_dimensions_source().unwrap();
        ui.panel.root.width(px(120.0)).automation_id("panel");
        ui.panel
            .root
            .configure::<Rect, _>(ctx, &ui.root.context(), Default::default(), |body, _| {
                body.height(px(48.0));
                Ok(())
            })
            .unwrap();
        let exit = ctx
            .motion_manager
            .binding(ui.panel.id(), Duration::ZERO)
            .property(
                [
                    Keyframe {
                        time: 0.0,
                        value: 1.0.into(),
                    },
                    Keyframe {
                        time: 1.0,
                        value: 0.0.into(),
                    },
                ],
                |_| {},
            )
            .build();
        panel
            .configure_keyframes(
                ctx,
                &StateCell::new(MotionPolicy::Animated(DURATION)),
                CollapsiblePanelKeyframes {
                    enter: &[],
                    exit: &[exit],
                },
                |_| {},
            )
            .unwrap();
        settle(ui.as_mut(), ctx);
        state.open.set(false);
        let snapshot = settled_semantic_snapshot(ui.as_mut(), ctx, VIEWPORT).unwrap();
        assert!(
            snapshot
                .unique_node_by_automation_id("panel")
                .is_none_or(|node| !node.visible)
        );
        assert_eq!(measured.get_val(), None);
    });
}
