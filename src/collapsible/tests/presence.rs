use super::*;
use gfx_ui::{
    build::BuildContext,
    elements::DynSlot,
    ids::ElementId,
    motion::binding::BindingState,
    prelude::{align_start, flex_row, px},
};
use std::cell::Cell;

const VIEWPORT: (f32, f32) = (320.0, 180.0);
const DURATION: Duration = Duration::from_secs(2);

struct Owner(Rc<Cell<u32>>);
impl Drop for Owner {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

#[component(hierarchy:slot)]
struct Surface {
    #[child]
    slot: DynSlot,
    #[default(None)]
    resource: Option<Owner>,
}

impl CollapsiblePanelSurface for Surface {
    fn collapsible_slot_mut(&mut self) -> &mut DynSlot {
        &mut self.slot
    }
}

#[component(hierarchy:root { trigger sibling })]
struct Fixture {
    #[child]
    root: CollapsibleRender<CollapsibleContentPresence>,
    #[child]
    trigger: CollapsibleTrigger,
    #[child]
    sibling: Rect,
}

fn fixture(ctx: &mut BuildContext, state: &CollapsibleState) -> Box<Fixture> {
    let mut fixture = Fixture::build(ctx).unwrap();
    fixture
        .root
        .root
        .flex_direction(flex_row())
        .align_items(align_start())
        .gap(px(8.0));
    fixture
        .root
        .configure(ctx, state, Default::default(), None)
        .unwrap();
    fixture
        .trigger
        .width(px(80.0))
        .height(px(32.0))
        .automation_id("trigger");
    fixture
        .trigger
        .configure(ctx, &fixture.root.context(), Default::default())
        .unwrap();
    fixture.sibling.width(px(24.0)).height(px(24.0));
    fixture
}

fn configure(
    fixture: &mut Fixture,
    ctx: &mut BuildContext,
    props: CollapsibleContentProps<'_>,
    animate: bool,
) -> (Rc<Cell<u32>>, Rc<Cell<u32>>) {
    let root = fixture.root.context();
    let mounts = Rc::new(Cell::new(0));
    let drops = Rc::new(Cell::new(0));
    let count = mounts.clone();
    let release = drops.clone();
    fixture
        .root
        .root
        .configure::<Surface, Rect>(
            ctx,
            &root,
            CollapsibleContentRenderProps {
                panel: props,
                attributes: None,
            },
            move |panel, ctx| {
                count.set(count.get() + 1);
                let surface = panel.content_mut();
                surface.resource = Some(Owner(release.clone()));
                surface
                    .slot
                    .width(px(160.0))
                    .pad(px(8.0))
                    .automation_id("mounted-panel");
                if animate {
                    panel.configure_height_transition(
                        ctx,
                        &StateCell::new(MotionPolicy::Animated(DURATION)),
                        DURATION,
                        Ease::Linear,
                    )?;
                }
                Ok(())
            },
            |body, _| {
                body.height(px(48.0));
                Ok(())
            },
        )
        .unwrap();
    (mounts, drops)
}

fn settle(fixture: &mut Fixture, ctx: &mut BuildContext) -> gfx_ui::semantics::AutomationSnapshot {
    crate::test_frames::idle(fixture, ctx, VIEWPORT).unwrap()
}

fn panel_id(fixture: &Fixture) -> ElementId {
    fixture.root.root.panel_id().unwrap()
}

#[test]
fn authored_presence_unmounts_the_actual_surface_and_remounts_at_the_same_position() {
    with_build_context(|ctx| {
        let state = CollapsibleState::default();
        let mut fixture = fixture(ctx, &state);
        let (mounts, drops) = configure(fixture.as_mut(), ctx, Default::default(), false);
        let root = fixture.id();
        let peers = [fixture.trigger.id(), fixture.sibling.id()];
        settle(fixture.as_mut(), ctx);
        assert_eq!(ctx.tree.children(root).unwrap(), peers);
        assert_eq!(mounts.get(), 0);
        state.open.set(true);
        let open = settle(fixture.as_mut(), ctx);
        let first = panel_id(&fixture);
        let context = fixture.root.root.context().unwrap();
        let child = context.body_id().unwrap();
        assert_eq!(
            ctx.tree.children(root).unwrap(),
            [peers[0], peers[1], first]
        );
        assert_eq!(ctx.tree.children(first).unwrap(), [child]);
        let panel = open.unique_node_by_automation_id("mounted-panel").unwrap();
        assert_eq!(
            open.unique_node_by_automation_id("trigger")
                .unwrap()
                .controls,
            [panel.id]
        );
        assert_eq!(mounts.get(), 1);
        state.open.set(false);
        let closed = settle(fixture.as_mut(), ctx);
        assert!(
            closed
                .unique_node_by_automation_id("trigger")
                .unwrap()
                .controls
                .is_empty()
        );
        assert_eq!(ctx.tree.children(root).unwrap(), peers);
        assert_eq!(fixture.root.root.panel_id(), None);
        assert!(!ctx.tree.has_node(first) && !ctx.tree.has_node(child));
        assert_eq!(context.body_id(), None);
        assert_eq!(drops.get(), 1);
        state.open.set(true);
        let reopened = settle(fixture.as_mut(), ctx);
        let second = panel_id(&fixture);
        assert_ne!(second, first);
        assert_eq!(
            ctx.tree.children(root).unwrap(),
            [peers[0], peers[1], second]
        );
        assert_eq!(
            reopened
                .unique_node_by_automation_id("mounted-panel")
                .unwrap()
                .bounds,
            panel.bounds
        );
        assert_eq!(mounts.get(), 2);
    });
}

#[test]
fn authored_presence_respects_live_retention_and_disclosure_search() {
    with_build_context(|ctx| {
        let state = CollapsibleState::default();
        let mut fixture = fixture(ctx, &state);
        let keep = StateCell::new(true);
        let found = StateCell::new(false);
        let (mounts, drops) = configure(
            fixture.as_mut(),
            ctx,
            CollapsibleContentProps {
                keep_mounted_source: Some(&keep),
                hidden_until_found_source: Some(&found),
                ..Default::default()
            },
            false,
        );
        settle(fixture.as_mut(), ctx);
        let first = panel_id(&fixture);
        assert!(!ctx.tree.get_visible(first).unwrap());
        state.open.set(true);
        settle(fixture.as_mut(), ctx);
        state.open.set(false);
        settle(fixture.as_mut(), ctx);
        assert_eq!(panel_id(&fixture), first);
        assert_eq!(drops.get(), 0);
        keep.set(false);
        settle(fixture.as_mut(), ctx);
        assert!(!ctx.tree.has_node(first));
        assert_eq!(drops.get(), 1);
        found.set(true);
        settle(fixture.as_mut(), ctx);
        let found_id = panel_id(&fixture);
        let context = fixture.root.root.context().unwrap();
        assert_eq!(ctx.tree.size(found_id).unwrap().1, 16.0);
        assert!(!ctx.tree.get_visible(context.body_id().unwrap()).unwrap());
        assert!(context.reveal().unwrap());
        settle(fixture.as_mut(), ctx);
        assert_eq!(panel_id(&fixture), found_id);
        assert_eq!(ctx.tree.size(found_id).unwrap().1, 64.0);
        assert_eq!(mounts.get(), 2);
    });
}

#[test]
fn authored_presence_holds_the_surface_through_exit_and_animates_a_fresh_open() {
    with_build_context(|ctx| {
        let state = CollapsibleState::new(true);
        let mut fixture = fixture(ctx, &state);
        let (mounts, drops) = configure(fixture.as_mut(), ctx, Default::default(), true);
        settle(fixture.as_mut(), ctx);
        let first = panel_id(&fixture);
        let track = ctx.motion_manager.get_component_animations(&first)[0];
        let seek = |fixture: &mut Fixture, ctx: &mut BuildContext, id, time| {
            ctx.motion_manager.update_animations().unwrap();
            ctx.motion_manager.pause_animation(id);
            ctx.motion_manager.get_mut(id).unwrap().seek(time);
            ctx.motion_manager.update_animations().unwrap();
            settle(fixture, ctx);
        };
        state.open.set(false);
        settle(fixture.as_mut(), ctx);
        seek(fixture.as_mut(), ctx, track, DURATION / 2);
        assert_eq!(ctx.tree.size(first).unwrap().1, 32.0);
        assert_eq!(panel_id(&fixture), first);
        assert_eq!(drops.get(), 0);
        state.open.set(true);
        settle(fixture.as_mut(), ctx);
        assert_eq!(panel_id(&fixture), first);
        assert_eq!(mounts.get(), 1);
        seek(fixture.as_mut(), ctx, track, DURATION);
        state.open.set(false);
        settle(fixture.as_mut(), ctx);
        seek(fixture.as_mut(), ctx, track, DURATION);
        settle(fixture.as_mut(), ctx);
        assert_eq!(fixture.root.root.panel_id(), None);
        assert_eq!(drops.get(), 1);
        state.open.set(true);
        settle(fixture.as_mut(), ctx);
        let fresh = panel_id(&fixture);
        assert_ne!(fresh, first);
        assert_eq!(mounts.get(), 2);
        let entry = ctx.motion_manager.get_component_animations(&fresh)[0];
        ctx.motion_manager.update_animations().unwrap();
        assert_eq!(
            ctx.motion_manager.get(entry).unwrap().state(),
            BindingState::Running
        );
        seek(fixture.as_mut(), ctx, entry, DURATION / 2);
        assert_eq!(ctx.tree.size(fresh).unwrap().1, 32.0);
    });
}

#[test]
fn rejected_authored_presence_factory_never_publishes_the_candidate_as_the_panel() {
    with_build_context(|ctx| {
        let state = CollapsibleState::new(true);
        let mut fixture = fixture(ctx, &state);
        let root = fixture.root.context();
        fixture
            .root
            .root
            .configure::<Surface, Rect>(
                ctx,
                &root,
                Default::default(),
                |_, _| Err(anyhow::anyhow!("Rejected authored surface").into()),
                |_, _| Ok(()),
            )
            .unwrap();
        let result = crate::test_frames::idle(fixture.as_mut(), ctx, VIEWPORT);
        assert!(result.is_err());
        assert_eq!(root.snapshot().unwrap().panel, None);
        assert_eq!(fixture.root.root.panel_id(), None);
        configure(fixture.as_mut(), ctx, Default::default(), false);
        settle(fixture.as_mut(), ctx);
        assert_eq!(root.snapshot().unwrap().panel, Some(panel_id(&fixture)));
    });
}

#[test]
fn rejected_authored_replacement_preserves_the_committed_panel_and_recipe() {
    with_build_context(|ctx| {
        let state = CollapsibleState::new(true);
        let mut fixture = fixture(ctx, &state);
        let (mounts, drops) = configure(fixture.as_mut(), ctx, Default::default(), false);
        settle(fixture.as_mut(), ctx);
        let root = fixture.root.context();
        let original = panel_id(&fixture);
        let body = fixture.root.root.context().unwrap().body_id().unwrap();
        fixture
            .root
            .root
            .configure::<Surface, Rect>(
                ctx,
                &root,
                Default::default(),
                |_, _| Err(anyhow::anyhow!("Rejected replacement").into()),
                |_, _| Ok(()),
            )
            .unwrap();

        assert!(crate::test_frames::idle(fixture.as_mut(), ctx, VIEWPORT).is_err());
        settle(fixture.as_mut(), ctx);
        assert_eq!(root.snapshot().unwrap().panel, Some(original));
        assert_eq!(panel_id(&fixture), original);
        assert_eq!(fixture.root.root.context().unwrap().body_id(), Some(body));
        assert!(ctx.tree.has_node(body));
        assert_eq!(drops.get(), 0);

        state.open.set(false);
        settle(fixture.as_mut(), ctx);
        assert_eq!(drops.get(), 1);
        state.open.set(true);
        settle(fixture.as_mut(), ctx);
        assert_eq!(mounts.get(), 2);
        assert_ne!(panel_id(&fixture), original);
    });
}

#[test]
fn closing_in_the_surface_factory_does_not_publish_or_mount_a_stale_panel() {
    with_build_context(|ctx| {
        let state = CollapsibleState::new(true);
        let mut fixture = fixture(ctx, &state);
        let root = fixture.root.context();
        let body_mounts = Rc::new(Cell::new(0));
        let observe_body = body_mounts.clone();
        let close = state.open.clone();
        let first_setup = Cell::new(true);
        fixture
            .root
            .root
            .configure::<Surface, Rect>(
                ctx,
                &root,
                Default::default(),
                move |panel, _| {
                    panel.content_mut().slot.width(px(120.0));
                    if first_setup.replace(false) {
                        close.set(false);
                    }
                    Ok(())
                },
                move |body, _| {
                    observe_body.set(observe_body.get() + 1);
                    body.height(px(32.0));
                    Ok(())
                },
            )
            .unwrap();
        settle(fixture.as_mut(), ctx);
        assert!(!root.snapshot().unwrap().open);
        assert_eq!(root.snapshot().unwrap().panel, None);
        assert_eq!(fixture.root.root.panel_id(), None);
        assert_eq!(body_mounts.get(), 0);
        state.open.set(true);
        settle(fixture.as_mut(), ctx);
        assert_eq!(root.snapshot().unwrap().panel, Some(panel_id(&fixture)));
        assert_eq!(body_mounts.get(), 1);
    });
}

#[test]
fn replacing_the_hosted_recipe_retires_its_old_surface_and_control_lease() {
    with_build_context(|ctx| {
        let state = CollapsibleState::new(true);
        let mut fixture = fixture(ctx, &state);
        let (_, first_drop) = configure(fixture.as_mut(), ctx, Default::default(), false);
        settle(fixture.as_mut(), ctx);
        let first = panel_id(&fixture);
        let original = fixture.root.root.context().unwrap();
        let (mounts, second_drop) = configure(fixture.as_mut(), ctx, Default::default(), false);
        settle(fixture.as_mut(), ctx);
        let second = panel_id(&fixture);
        assert_ne!(second, first);
        assert!(!ctx.tree.has_node(first));
        assert_eq!(original.body_id(), None);
        assert_eq!(first_drop.get(), 1);
        assert_eq!(second_drop.get(), 0);
        assert_eq!(mounts.get(), 1);
        assert_eq!(
            fixture.root.context().snapshot().unwrap().panel,
            Some(second)
        );
    });
}
