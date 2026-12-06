use super::*;
use crate::data::SourceElement;
use gfx_ui::{
    build::BuildContext,
    elements::DynSlot,
    ids::ElementId,
    prelude::{flex_row, px},
    semantics::SemanticRole,
};
use std::cell::Cell;

#[component(hierarchy:root {trigger panel})]
struct Authored {
    #[child]
    root: Collapsible,
    #[child]
    trigger: CollapsibleTriggerRender<Rect>,
    #[child]
    panel: CollapsibleContent,
}

#[component(hierarchy:slot)]
struct PanelSurface {
    #[child]
    slot: DynSlot,
}

impl CollapsiblePanelSurface for PanelSurface {
    fn collapsible_slot_mut(&mut self) -> &mut DynSlot {
        &mut self.slot
    }
}

#[component(hierarchy:outer {slot})]
struct WrappedPanelSlot {
    #[child]
    outer: Rect,
    #[child]
    slot: DynSlot,
}

thread_local! {
    static REJECTED_PANEL: Cell<Option<ElementId>> = const { Cell::new(None) };
}

impl CollapsiblePanelSurface for WrappedPanelSlot {
    fn collapsible_slot_mut(&mut self) -> &mut DynSlot {
        REJECTED_PANEL.set(Some(self.outer.id()));
        &mut self.slot
    }
}

#[component(hierarchy:root {trigger panel})]
struct AuthoredParts {
    #[child]
    root: CollapsibleRender<Rect>,
    #[child]
    trigger: CollapsibleTrigger,
    #[child]
    panel: CollapsibleContentRender<PanelSurface>,
}

#[test]
fn authored_panel_rejects_a_slot_on_a_descendant() {
    with_build_context(|ctx| {
        let result = CollapsibleContentRender::<WrappedPanelSlot>::build(ctx);
        assert!(matches!(result, Err(error) if error.to_string().contains("on the authored root")));
        assert!(!ctx.tree.has_node(REJECTED_PANEL.take().unwrap()));
    });
}

#[test]
fn authored_panel_keeps_its_body_and_surface_through_the_size_exit() {
    with_build_context(|ctx| {
        let mut fixture = AuthoredParts::build(ctx).unwrap();
        let state = CollapsibleState::new(true);
        fixture
            .root
            .configure(ctx, &state, Default::default(), None)
            .unwrap();
        let root = fixture.root.context();
        let duration = Duration::from_secs(2);
        let policy = StateCell::new(MotionPolicy::Animated(duration));
        fixture.panel.content_mut().slot.width(px(160.0));
        fixture
            .panel
            .configure_height_transition(ctx, &policy, duration, Ease::Linear)
            .unwrap();
        fixture
            .panel
            .configure::<Rect, _>(ctx, &root, Default::default(), |body, _| {
                body.height(px(60.0));
                Ok(())
            })
            .unwrap();
        let panel = fixture.panel.context();
        let owner = fixture.panel.content().slot.id();
        let size = (320.0, 200.0);
        crate::test_frames::idle(fixture.as_mut(), ctx, size).unwrap();
        let body = panel.body_id().unwrap();
        assert_eq!(ctx.tree.size(owner).unwrap(), (160.0, 60.0));
        state.open.set(false);
        ctx.motion_manager.update_animations().unwrap();
        let track = ctx.motion_manager.get_component_animations(&owner)[0];
        ctx.motion_manager.pause_animation(track);
        ctx.motion_manager
            .get_mut(track)
            .unwrap()
            .seek(duration / 2);
        ctx.motion_manager.update_animations().unwrap();
        settled_semantic_snapshot(fixture.as_mut(), ctx, size).unwrap();
        assert_eq!(panel.status(), CollapsibleContentStatus::Exiting);
        assert_eq!(panel.body_id(), Some(body));
        assert_eq!(ctx.tree.size(owner).unwrap(), (160.0, 30.0));
        ctx.motion_manager.get_mut(track).unwrap().seek(duration);
        ctx.motion_manager.update_animations().unwrap();
        crate::test_frames::idle(fixture.as_mut(), ctx, size).unwrap();
        assert_eq!(panel.status(), CollapsibleContentStatus::Unmounted);
        assert!(!ctx.tree.get_visible(owner).unwrap());
        assert!(!ctx.tree.has_node(body));
    });
}

#[test]
fn authored_root_and_panel_preserve_geometry_names_attributes_and_retention() {
    for (keep_mounted, hidden_until_found) in [(false, false), (true, false), (false, true)] {
        with_build_context(|ctx| {
            let mut fixture = AuthoredParts::build(ctx).unwrap();
            let state = CollapsibleState::new(true);
            let root_attributes = State::new(Attributes::default().with("slot", "custom-root"));
            let panel_attributes = State::new(Attributes::default().with("slot", "custom-panel"));
            fixture
                .root
                .root
                .flex_direction(flex_row())
                .gap(px(10.0))
                .semantic_role(SemanticRole::Region)
                .accessible_name("Disclosure");
            fixture
                .root
                .configure(ctx, &state, Default::default(), Some(&root_attributes))
                .unwrap();
            let root = fixture.root.context();
            fixture
                .trigger
                .width(px(60.0))
                .height(px(28.0))
                .automation_id("trigger");
            fixture
                .trigger
                .configure(ctx, &root, Default::default())
                .unwrap();
            let authored_visible = StateCell::new(true);
            fixture
                .panel
                .content_mut()
                .slot
                .width(px(150.0))
                .pad(px(8.0))
                .visible(&authored_visible)
                .semantic_role(SemanticRole::Region)
                .accessible_name("Panel")
                .automation_id("panel");
            let mounts = Rc::new(Cell::new(0));
            let count = mounts.clone();
            fixture
                .panel
                .configure::<Rect, _>(
                    ctx,
                    &root,
                    CollapsibleContentRenderProps {
                        panel: CollapsibleContentProps {
                            keep_mounted,
                            hidden_until_found,
                            ..Default::default()
                        },
                        attributes: Some(&panel_attributes),
                    },
                    move |body, _| {
                        count.set(count.get() + 1);
                        body.height(px(32.0)).automation_id("body");
                        Ok(())
                    },
                )
                .unwrap();
            let root_id = fixture.root.root.id();
            let panel_id = fixture.panel.content().slot.id();
            assert_eq!(fixture.id(), root_id);
            assert_eq!(fixture.panel.id(), panel_id);
            let trigger_id = fixture.trigger.id();
            let panel = fixture.panel.context();
            let reading = Reading::new(ctx, Rc::downgrade(&fixture.get_base().get_redraw_signal()));
            let frame = |fixture: &mut AuthoredParts, ctx: &mut BuildContext| {
                crate::test_frames::idle(fixture, ctx, (320.0, 200.0)).unwrap()
            };
            let open = frame(fixture.as_mut(), ctx);
            let target = open.unique_node_by_automation_id("panel").unwrap();
            let trigger = open.unique_node_by_automation_id("trigger").unwrap();
            assert_eq!(target.role, SemanticRole::Region);
            assert_eq!(target.name.as_deref(), Some("Panel"));
            assert_eq!(trigger.controls, [target.id]);
            assert_eq!(target.bounds.x, trigger.bounds.x + 70.0);
            assert_eq!((target.bounds.width, target.bounds.height), (150.0, 48.0));
            assert_eq!(ctx.tree.children(root_id).unwrap(), [trigger_id, panel_id]);
            let child = panel.body_id().unwrap();
            assert_eq!(ctx.tree.children(panel_id).unwrap(), [child]);
            assert_eq!(
                reading.value(ctx, root_id, "slot").as_deref(),
                Some("custom-root")
            );
            assert_eq!(
                reading.value(ctx, panel_id, "slot").as_deref(),
                Some("custom-panel")
            );
            panel_attributes.set(Attributes::default());
            root_attributes.set(Attributes::default().without("open"));
            assert_eq!(
                reading.value(ctx, panel_id, "slot").as_deref(),
                Some("collapsible-content")
            );
            assert!(!reading.contains(ctx, root_id, "open"));

            authored_visible.set(false);
            frame(fixture.as_mut(), ctx);
            assert!(!ctx.tree.get_visible(panel_id).unwrap());
            assert_eq!(panel.body_id(), Some(child));
            authored_visible.set(true);
            frame(fixture.as_mut(), ctx);
            assert!(ctx.tree.get_visible(panel_id).unwrap());

            state.open.set(false);
            frame(fixture.as_mut(), ctx);
            assert_eq!(ctx.tree.get_visible(panel_id).unwrap(), hidden_until_found);
            assert_eq!(
                panel.body_id(),
                (keep_mounted || hidden_until_found).then_some(child)
            );
            assert_eq!(
                reading.contains(ctx, panel_id, "closed"),
                keep_mounted || hidden_until_found
            );
            assert!(!ctx.tree.has_node(child) || !ctx.tree.get_visible(child).unwrap());
            if hidden_until_found {
                assert!(panel.reveal().unwrap());
            } else {
                state.open.set(true);
            }
            frame(fixture.as_mut(), ctx);
            assert!(ctx.tree.get_visible(panel_id).unwrap());
            assert_eq!(
                mounts.get(),
                if keep_mounted || hidden_until_found {
                    1
                } else {
                    2
                }
            );
            assert_eq!(
                panel.body_id() == Some(child),
                keep_mounted || hidden_until_found
            );
        });
    }
}

#[test]
fn authored_trigger_reconfiguration_keeps_identity_layout_and_live_attributes() {
    with_build_context(|ctx| {
        let mut fixture = Authored::build(ctx).unwrap();
        let state = CollapsibleState::new(true);
        state.disabled.set(true);
        fixture
            .root
            .configure(ctx, &state, Default::default())
            .unwrap();
        let context = fixture.root.context();
        fixture
            .trigger
            .content_mut()
            .width(Dimension::length(174.0))
            .height(Dimension::length(34.0))
            .accessible_name("Caller name")
            .automation_id("authored");
        fixture.panel.automation_id("panel");
        fixture
            .panel
            .configure::<Rect, _>(ctx, &context, Default::default(), |body, _| {
                body.height(Dimension::length(32.0));
                Ok(())
            })
            .unwrap();

        let id = fixture.trigger.id();
        assert_eq!(id, fixture.trigger.content().id());
        let index = Reading::new(ctx, Rc::downgrade(&fixture.get_base().get_redraw_signal()));
        let slot = State::new(Attributes::default().with("slot", "author-slot"));
        let disabled = StateCell::new(false);
        let configure = |fixture: &mut Authored,
                         ctx: &mut BuildContext,
                         source: CollapsibleTriggerRenderProps| {
            fixture.trigger.configure(ctx, &context, source).unwrap();
            crate::test_frames::idle(fixture, ctx, (320.0, 180.0)).unwrap()
        };

        let initial = configure(
            fixture.as_mut(),
            ctx,
            CollapsibleTriggerRenderProps {
                attributes: Some(&slot),
                disabled_source: Some(&disabled),
                ..Default::default()
            },
        );
        let node = initial.unique_node_by_automation_id("authored").unwrap();
        let identity = node.id;
        assert_eq!((node.bounds.width, node.bounds.height), (174.0, 34.0));
        assert_eq!(node.name.as_deref(), Some("Caller name"));
        assert_eq!(
            node.controls,
            vec![initial.unique_node_by_automation_id("panel").unwrap().id]
        );
        assert!(node.expandable && !node.disabled);
        assert!(index.element(ctx, id) == Some(SourceElement::Button));
        assert_eq!(index.value(ctx, id, "slot"), Some("author-slot".to_owned()));
        assert!(index.contains(ctx, id, "disabled"));
        slot.set(Attributes::default().without("panel-open"));
        assert_eq!(
            index.value(ctx, id, "slot"),
            Some("collapsible-trigger".to_owned())
        );
        assert!(!index.contains(ctx, id, "panel-open"));

        let link = CollapsibleTriggerRenderLink::new("#detail", |_, _| Ok(()));
        let linked = configure(
            fixture.as_mut(),
            ctx,
            CollapsibleTriggerRenderProps {
                attributes: Some(&slot),
                disabled: Some(false),
                link: Some(&link),
                ..Default::default()
            },
        );
        let node = linked.unique_node_by_automation_id("authored").unwrap();
        assert_eq!(node.id, identity);
        assert_eq!(node.url.as_deref(), Some("#detail"));
        assert!(index.element(ctx, id) == Some(SourceElement::Link));
        disabled.set(true);

        let other = configure(
            fixture.as_mut(),
            ctx,
            CollapsibleTriggerRenderProps {
                native_button: false,
                disabled: Some(false),
                ..Default::default()
            },
        );
        let node = other.unique_node_by_automation_id("authored").unwrap();
        assert_eq!(node.id, identity);
        assert_eq!(node.name.as_deref(), Some("Caller name"));
        assert!(node.url.is_none() && node.expandable && !node.disabled);
        assert!(index.element(ctx, id) == Some(SourceElement::Other));
        assert!(index.contains(ctx, id, "panel-open"));
    });
}
