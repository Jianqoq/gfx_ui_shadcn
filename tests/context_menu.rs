use gfx_ui_shadcn::{
    context_menu::*,
    dropdown_menu::{DropdownMenu, DropdownMenuProps, DropdownMenuState},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        semantics::SemanticRole,
        testing::with_build_context,
        var::StateCell,
    },
    theme::Theme,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

type MeasuredPlacement = Rc<RefCell<Option<StateCell<Option<Placement>>>>>;

#[path = "support/frames.rs"]
mod frames;

#[component(hierarchy:root {menu region outside})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    menu: ContextMenu,
    #[child]
    region: ContextMenuTrigger<Text>,
    #[child]
    outside: Rect,
}

fn body(
    popup: &mut Box<ContextMenuContent<Text>>,
    _: &mut BuildContext,
    _: &ContextMenuContext,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    popup.surface_mut().automation_id("menu");
    popup
        .body_mut()
        .text("Action".to_owned())
        .font_size(14.0)
        .line_height(20.0);
    Ok(())
}

fn placement_factory(
    measured: &MeasuredPlacement,
) -> impl for<'a> Fn(
    &mut Box<ContextMenuContent<Text>>,
    &mut BuildContext<'a>,
    &ContextMenuContext,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()>
+ 'static {
    let output = measured.clone();
    move |popup, ctx, menu| {
        output.replace(Some(popup.placement()));
        body(popup, ctx, menu)
    }
}

fn position_at(measured: &MeasuredPlacement) -> (f64, f64) {
    // Headless snapshots resolve placement without dispatching native mount or motion events.
    let position = measured.borrow().as_ref().unwrap().get_val().unwrap();
    (position.x, position.y)
}

#[test]
fn the_virtual_reference_is_root_owned_and_controlled_open_keeps_the_latest_point() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene
            .outside
            .automation_id("outside")
            .width(px(80.0))
            .height(px(30.0));
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let open = StateCell::new(false);
        let state = ContextMenuState::controlled(open.clone());
        let position = StateCell::new(ContextMenuProps::default().position);
        let measured = MeasuredPlacement::default();
        let offsets = gfx_ui_shadcn::gfx_ui::var::State::new(PositionOffsets::default());
        scene
            .menu
            .configure(
                ctx,
                &theme,
                &state,
                ContextMenuProps {
                    position_source: Some(&position),
                    offsets: Some(&offsets),
                    ..Default::default()
                },
                Default::default(),
                placement_factory(&measured),
            )
            .unwrap();
        scene
            .region
            .configure(ctx, &scene.menu.context(), Default::default())
            .unwrap();
        assert!(scene.region.open_at((105.0, 64.0)).unwrap());
        assert!(scene.region.open_at((142.0, 83.0)).unwrap());
        assert!(!open.get_val());
        assert!(
            frames::idle(scene.as_mut(), ctx, (640.0, 420.0))
                .unwrap()
                .unique_node_by_automation_id("menu")
                .is_none()
        );
        open.set(true);
        let shown = frames::idle(scene.as_mut(), ctx, (640.0, 420.0)).unwrap();
        let menu = shown.unique_node_by_automation_id("menu").unwrap();
        assert_eq!(menu.role, SemanticRole::Menu);
        assert_eq!(position_at(&measured), (142.0, 87.0));
        let id = menu.id;
        offsets.set(PositionOffsets::default().with_side(|geometry| {
            assert_eq!(
                geometry.anchor,
                OffsetSize {
                    width: 0.0,
                    height: 0.0
                }
            );
            12.0
        }));
        let moved = frames::idle(scene.as_mut(), ctx, (640.0, 420.0)).unwrap();
        assert_eq!(position_at(&measured), (154.0, 87.0));
        assert_eq!(moved.unique_node_by_automation_id("menu").unwrap().id, id);
        offsets.set(PositionOffsets::default());
        let mut other = ContextMenu::build(ctx).unwrap();
        other
            .configure(
                ctx,
                &theme,
                &ContextMenuState::default(),
                Default::default(),
                Default::default(),
                body,
            )
            .unwrap();
        scene
            .region
            .configure(ctx, &other.context(), Default::default())
            .unwrap();
        position.set(Position {
            align_offset: 12.0,
            ..position.get_val()
        });
        let relocated = frames::idle(scene.as_mut(), ctx, (640.0, 420.0)).unwrap();
        let menu = relocated.unique_node_by_automation_id("menu").unwrap();
        assert_eq!(menu.id, id);
        assert_eq!(position_at(&measured), (142.0, 95.0));
        open.set(false);
        let closed = frames::idle(scene.as_mut(), ctx, (640.0, 420.0)).unwrap();
        assert!(closed.unique_node_by_automation_id("menu").is_none());
        assert!(closed.unique_node_by_automation_id("outside").is_some());
    });
}

#[test]
fn disabled_and_canceled_regions_do_not_open_and_the_context_rejects_foreign_windows() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let theme = Theme::default();
        let state = ContextMenuState::default();
        let proposals = Rc::new(Cell::new(0));
        let calls = proposals.clone();
        scene
            .menu
            .configure(
                ctx,
                &theme,
                &state,
                Default::default(),
                ContextMenuEvents::new(move |open, event| {
                    assert!(open);
                    assert_eq!(event.reason, ContextMenuChangeReason::TriggerPress);
                    calls.set(calls.get() + 1);
                    event.cancel();
                    Ok(())
                }),
                body,
            )
            .unwrap();
        let menu = scene.menu.context();
        scene
            .region
            .configure(ctx, &menu, Default::default())
            .unwrap();
        assert!(scene.region.open_at((f32::NAN, 7.0)).is_err());
        assert!(!scene.region.open_at((20.0, 30.0)).unwrap());
        assert_eq!(proposals.get(), 1);
        state.disabled.set(true);
        assert!(!scene.region.open_at((20.0, 30.0)).unwrap());
        assert_eq!(proposals.get(), 1);
        assert!(!state.menu.open.get_val());
        with_build_context(|foreign| {
            let mut other = ContextMenuTrigger::<Text>::build(foreign).unwrap();
            assert!(other.configure(foreign, &menu, Default::default()).is_err());
        });
        let mut dropdown = DropdownMenu::build(ctx).unwrap();
        dropdown
            .configure(
                ctx,
                &theme,
                &DropdownMenuState::default(),
                DropdownMenuProps::default(),
                Default::default(),
                body,
            )
            .unwrap();
        assert!(
            scene
                .region
                .configure(ctx, &dropdown.context(), Default::default())
                .is_err()
        );
    });
}

#[test]
fn default_open_without_a_trigger_uses_the_virtual_origin() {
    with_build_context(|ctx| {
        let mut menu = ContextMenu::build(ctx).unwrap();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let measured = MeasuredPlacement::default();
        menu.configure(
            ctx,
            &theme,
            &ContextMenuState::new(true),
            Default::default(),
            Default::default(),
            placement_factory(&measured),
        )
        .unwrap();
        let snapshot = frames::idle(menu.as_mut(), ctx, (640.0, 420.0)).unwrap();
        assert!(snapshot.unique_node_by_automation_id("menu").is_some());
        assert_eq!(position_at(&measured), (6.0, 5.0));
    });
}

#[test]
fn a_retired_root_leaves_the_independent_trigger_inert() {
    with_build_context(|ctx| {
        let mut trigger = ContextMenuTrigger::<Text>::build(ctx).unwrap();
        {
            let mut menu = ContextMenu::build(ctx).unwrap();
            menu.configure(
                ctx,
                &Theme::default(),
                &ContextMenuState::default(),
                Default::default(),
                Default::default(),
                body,
            )
            .unwrap();
            trigger
                .configure(ctx, &menu.context(), Default::default())
                .unwrap();
        }
        assert!(!trigger.open_at((105.0, 64.0)).unwrap());
    });
}
