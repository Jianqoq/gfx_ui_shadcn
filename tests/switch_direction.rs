//! Checked physical translation follows the installed RTL variant and actual inline layout.
use gfx_ui_shadcn::{
    checkable::{CheckableEvents, CheckableState},
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        semantics::AutomationNodeId,
        testing::{settled_semantic_snapshot, with_build_context},
        var::StateCell,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    switch::{Switch, SwitchProps, SwitchSize},
    theme::Theme,
};
use std::time::Duration;

#[component(hierarchy:root { inline { context { primary nested { small } } } })]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    inline: LayoutDirectionProvider<Rect>,
    #[child]
    context: DirectionProvider<Rect>,
    #[child]
    primary: Switch,
    #[child]
    nested: LayoutDirectionProvider<Rect>,
    #[child]
    small: Switch,
}

fn prepare(
    ctx: &mut BuildContext,
    inline: &StateCell<LayoutDirection>,
    context: &StateCell<Direction>,
    theme: &Theme,
    state: &CheckableState,
) -> Box<Scene> {
    let mut scene = Scene::build(ctx).unwrap();
    scene.root.width(px(240.)).height(px(110.));
    scene
        .inline
        .width(pct(100.))
        .height(pct(100.))
        .configure(ctx, inline)
        .unwrap();
    scene
        .context
        .width(pct(100.))
        .height(pct(100.))
        .configure(ctx, Some(context))
        .unwrap();
    scene
        .nested
        .position(absolute())
        .inset_left(px(112.))
        .inset_top(px(40.))
        .width(px(50.))
        .height(px(30.))
        .configure(ctx, LayoutDirection::Ltr)
        .unwrap();
    for (switch, size, left, top, id, thumb) in [
        (
            &mut scene.primary,
            SwitchSize::Default,
            40.,
            40.,
            "primary",
            "primary-thumb",
        ),
        (
            &mut scene.small,
            SwitchSize::Sm,
            0.,
            0.,
            "small",
            "small-thumb",
        ),
    ] {
        switch
            .configure(
                ctx,
                theme,
                state,
                SwitchProps {
                    accessible_name: id,
                    size,
                },
                CheckableEvents::default(),
            )
            .unwrap();
        switch
            .position(absolute())
            .inset_left(px(left))
            .inset_top(px(top))
            .automation_id(id);
        switch.thumb.automation_id(thumb);
    }
    scene
}

fn measure(scene: &mut Scene, ctx: &mut BuildContext) -> ([f32; 2], [AutomationNodeId; 4]) {
    let snapshot = settled_semantic_snapshot(scene, ctx, (240., 110.)).unwrap();
    let [primary, thumb, small, small_thumb] = ["primary", "primary-thumb", "small", "small-thumb"]
        .map(|id| snapshot.unique_node_by_automation_id(id).unwrap());
    (
        [
            thumb.bounds.x - primary.bounds.x,
            small_thumb.bounds.x - small.bounds.x,
        ],
        [primary.id, thumb.id, small.id, small_thumb.id],
    )
}

#[test]
fn both_sizes_follow_source_layout_and_the_installed_rtl_variant_independently() {
    with_build_context(|ctx| {
        let authored = StateCell::new(LayoutDirection::Ltr);
        let context = StateCell::new(Direction::Ltr);
        let state = CheckableState::new(true);
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let mut scene = prepare(ctx, &authored, &context, &theme, &state);
        let (initial, identities) = measure(scene.as_mut(), ctx);
        assert_eq!(initial, [15., 11.]);
        context.set(Direction::Rtl);
        assert_eq!(measure(scene.as_mut(), ctx), (initial, identities));

        authored.set(LayoutDirection::Rtl);
        assert_eq!(measure(scene.as_mut(), ctx), ([1., -9.], identities));
        state.checked.set(false);
        assert_eq!(measure(scene.as_mut(), ctx), ([15., 1.], identities));
        authored.set(LayoutDirection::Ltr);
        assert_eq!(measure(scene.as_mut(), ctx), ([1., 1.], identities));
        state.checked.set(true);
        assert_eq!(measure(scene.as_mut(), ctx), (initial, identities));
    });
}

#[test]
fn a_live_direction_change_reanchors_layout_and_transitions_the_existing_thumb() {
    with_build_context(|ctx| {
        let authored = StateCell::new(LayoutDirection::Ltr);
        let context = StateCell::new(Direction::Ltr);
        let state = CheckableState::new(true);
        let mut scene = prepare(ctx, &authored, &context, &Theme::default(), &state);
        let (_, identities) = measure(scene.as_mut(), ctx);
        authored.set(LayoutDirection::Rtl);
        // Real inline layout snaps to its new start; the physical translate transitions from
        // +travel to -travel, independently of the layout and the retained checked state.
        assert_eq!(measure(scene.as_mut(), ctx), ([29., 11.], identities));
        ctx.motion_manager.update_animations().unwrap();
        for switch in [scene.primary.id(), scene.small.id()] {
            for id in ctx
                .motion_manager
                .get_component_animations(&switch)
                .to_vec()
            {
                ctx.motion_manager.pause_animation(id);
                ctx.motion_manager
                    .get_mut(id)
                    .unwrap()
                    .seek(Duration::from_millis(75));
            }
        }
        ctx.motion_manager.update_animations().unwrap();
        let (middle, same) = measure(scene.as_mut(), ctx);
        assert_eq!(same, identities);
        assert!((middle[0] - (7.2842865)).abs() < 0.002, "{middle:?}");
        assert!((middle[1] + 4.5112305).abs() < 0.002, "{middle:?}");
        assert!(state.checked.get_val());
    });
}
