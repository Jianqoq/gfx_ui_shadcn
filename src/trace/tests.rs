use super::{title::shimmer_endpoints, *};
use crate::text_shimmer::stops as shimmer_stops;
use crate::{
    collapsible::{
        CollapsibleContentProps, CollapsibleContentStatus, CollapsibleEvents, CollapsibleState,
        CollapsibleTriggerProps,
    },
    data,
    dialog::{Dialog, DialogActionEvents, DialogTrigger},
    test_frames::idle,
    theme::Mode,
};
use gfx_ui::{
    Brush, Color,
    build::Widget,
    elements::{DynChildren, Rect},
    layout::StyleExt,
    macros::component,
    motion::{MotionPolicy, binding::BindingState},
    semantics::{SemanticPopup, SemanticRole},
    testing::{settled_semantic_snapshot, with_build_context},
    text::TextColorScope,
    var::{State, StateCell},
};
use std::rc::Rc;

#[component(hierarchy:trace {line {leading title trailing desc nested {nested_title}}})]
struct Activity {
    #[child]
    trace: Trace,
    #[child]
    line: TraceLine,
    #[child]
    leading: TraceIcon,
    #[child]
    title: TraceTitle,
    #[child]
    trailing: TraceIcon,
    #[child]
    desc: TraceDescription,
    #[child]
    nested: DynChildren,
    #[child]
    nested_title: TraceTitle,
}

#[test]
fn trace_status_follows_live_source_and_only_direct_titles_shimmer() {
    with_build_context(|ctx| {
        let mut scene = Activity::build(ctx).unwrap();
        let theme = Theme::default();
        let animated = theme.motion.get_val();
        theme.motion.set(MotionPolicy::Instant);
        scene.trace.configure(ctx, &theme).unwrap();
        let status = StateCell::new(TraceStatus::Error);
        scene
            .line
            .configure(
                ctx,
                &theme,
                TraceLineProps {
                    status_source: Some(&status),
                    ..Default::default()
                },
            )
            .unwrap();
        scene
            .title
            .configure(ctx, &theme, "Run build".to_owned())
            .unwrap();
        scene
            .nested_title
            .configure(ctx, &theme, "Nested title".to_owned())
            .unwrap();
        let value = State::new("1.1s".to_owned());
        scene.desc.configure(&theme, &value);
        scene.desc.root.automation_id("duration");
        scene.title.root.automation_id("title");
        scene.nested.visible(false);
        let snapshot = idle(scene.as_mut(), ctx, (300.0, 220.0)).unwrap();
        let tokens = theme.tokens.get_val();
        let foreground = ctx
            .text_color_reader(scene.title.id(), TextColorScope::Ancestors)
            .unwrap();
        foreground.prepare(ctx).unwrap();
        assert_eq!(
            *foreground.source().get_ref(),
            Some(Brush::Solid(tokens.destructive))
        );
        let before = snapshot
            .unique_node_by_automation_id("duration")
            .unwrap()
            .bounds
            .width;
        let leading = ctx.tree.layout(scene.leading.id()).unwrap();
        let title = ctx.tree.layout(scene.title.id()).unwrap();
        let trailing = ctx.tree.layout(scene.trailing.id()).unwrap();
        assert_eq!(leading.size.width, 16.0);
        assert_eq!(title.location.x - (leading.location.x + 16.0), 8.0);
        assert_eq!(
            trailing.location.x - (title.location.x + title.size.width),
            4.0
        );
        value.set("2.1s".to_owned());
        status.set(TraceStatus::Pending);
        let snapshot = idle(scene.as_mut(), ctx, (300.0, 220.0)).unwrap();
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("duration")
                .unwrap()
                .bounds
                .width,
            before
        );
        foreground.prepare(ctx).unwrap();
        assert_eq!(
            *foreground.source().get_ref(),
            Some(Brush::Solid(tokens.muted_foreground))
        );

        scene.nested.visible(true);
        status.set(TraceStatus::Running);
        theme.motion.set(animated);
        settled_semantic_snapshot(scene.as_mut(), ctx, (300.0, 220.0)).unwrap();
        ctx.motion_manager.update_animations().unwrap();
        let direct = ctx
            .motion_manager
            .get_component_animations(&scene.title.id());
        let nested = ctx
            .motion_manager
            .get_component_animations(&scene.nested_title.id());
        assert_eq!(direct.len(), 1);
        assert_eq!(nested.len(), 1);
        assert_eq!(
            ctx.motion_manager.get(direct[0]).unwrap().state(),
            BindingState::Running
        );
        assert_eq!(
            ctx.motion_manager.get(nested[0]).unwrap().state(),
            BindingState::Pending
        );
        theme.motion.set(MotionPolicy::Instant);
        idle(scene.as_mut(), ctx, (300.0, 220.0)).unwrap();
        ctx.motion_manager.update_animations().unwrap();
        assert_eq!(
            ctx.motion_manager.get(direct[0]).unwrap().state(),
            BindingState::Pending
        );
    });
}

#[test]
fn trace_gradient_uses_the_source_alpha_spread_and_dark_highlight() {
    let neutral = Color::rgb(115, 115, 115);
    let light = shimmer_stops(neutral, Mode::Light);
    assert_eq!(light.stops[2].color, Color::rgba(115, 115, 115, 0.2));
    assert_eq!(light.stops[1].color, Color::rgba(115, 115, 115, 0.6));
    let dark = shimmer_stops(Color::rgb(161, 161, 161), Mode::Dark);
    assert_eq!(dark.stops[2].color, Color::WHITE);
    assert_eq!(dark.stops[1].color, dark.stops[3].color);
    assert!(dark.stops[1].color.r > 161 && dark.stops[1].color.r < 255);
    let w = 200.0;
    let h = 20.0;
    let (left, right) = shimmer_endpoints(w, h, 0.5);
    assert!((left[0] + right[0] - 1.0).abs() < 0.0001);
    assert!((left[1] + right[1] - 1.0).abs() < 0.0001);
    let dx = (right[0] - left[0]) * w;
    let dy = (right[1] - left[1]) * h;
    assert!((dy.atan2(dx).to_degrees() - 20.0).abs() < 0.0001);
}

#[component(hierarchy:trace {collapsible {trigger panel}})]
struct Disclosure {
    #[child]
    trace: Trace,
    #[child]
    collapsible: TraceCollapsible,
    #[child]
    trigger: TraceCollapsibleTrigger,
    #[child]
    panel: TraceCollapsibleContent,
}

#[test]
fn trace_chevron_follows_dynamically_committed_trigger_content() {
    with_build_context(|ctx| {
        let mut scene = Disclosure::build(ctx).unwrap();
        let theme = Theme::default();
        scene.trace.configure(ctx, &theme).unwrap();
        let root = scene.collapsible.context();
        scene
            .trigger
            .configure(ctx, &theme, &root, CollapsibleTriggerProps::default())
            .unwrap();
        scene
            .trigger
            .content_mut()
            .handle()
            .push_with::<TraceTitle, _>(move |title, ctx| {
                title.configure(ctx, &theme, "View details".to_owned())?;
                title.automation_id("summary");
                Ok(())
            })
            .unwrap();
        let snapshot = idle(scene.as_mut(), ctx, (300.0, 220.0)).unwrap();
        let summary = snapshot.unique_node_by_automation_id("summary").unwrap();
        let arrow = ctx.tree.layout(scene.trigger.arrow.id()).unwrap();
        // Trigger gap is 4px and the preceding title makes the arrow's margin-left -4px.
        let trigger = ctx.tree.layout(scene.trigger.id()).unwrap();
        assert!(
            (arrow.location.x + trigger.location.x - (summary.bounds.x + summary.bounds.width))
                .abs()
                < 0.02
        );
    });
}

#[test]
fn trace_search_reveal_restores_auto_height_and_retained_body() {
    with_build_context(|ctx| {
        let mut scene = Disclosure::build(ctx).unwrap();
        let theme = Theme::default();
        let state = CollapsibleState::new(false);
        let body_height = StateCell::new(gfx_ui::lib::taffy::Dimension::length(42.0));
        scene.trace.configure(ctx, &theme).unwrap();
        scene
            .collapsible
            .configure(ctx, &state, CollapsibleEvents::default())
            .unwrap();
        let root = scene.collapsible.context();
        scene
            .trigger
            .configure(ctx, &theme, &root, CollapsibleTriggerProps::default())
            .unwrap();
        let height = body_height.clone();
        scene
            .panel
            .configure::<Rect, _>(
                ctx,
                &theme,
                &root,
                CollapsibleContentProps {
                    hidden_until_found: true,
                    ..Default::default()
                },
                move |body, _| {
                    body.height(&height).automation_id("detail");
                    Ok(())
                },
            )
            .unwrap();
        let panel = scene.panel.context();
        idle(scene.as_mut(), ctx, (300.0, 220.0)).unwrap();
        let index = data::Reading::new(ctx, Rc::downgrade(&scene.get_base().get_redraw_signal()));
        let panel_id = scene.panel.id();
        assert!(index.matches(ctx, scene.collapsible.id(), "slot", "trace-collapsible"));
        assert!(index.matches(ctx, scene.trigger.id(), "slot", "trace-collapsible-trigger"));
        assert!(index.matches(ctx, panel_id, "slot", "trace-collapsible-content"));
        assert!(index.contains(ctx, panel_id, "closed"));
        let retained = panel.body_id().unwrap();
        assert_eq!(panel.status(), CollapsibleContentStatus::Retained);
        assert_eq!(ctx.tree.size(scene.panel.id()).unwrap().1, 0.0);
        assert!(panel.reveal().unwrap());
        idle(scene.as_mut(), ctx, (300.0, 220.0)).unwrap();
        assert!(index.contains(ctx, scene.trigger.id(), "panel-open"));
        assert!(index.contains(ctx, panel_id, "open"));
        assert_eq!(ctx.tree.size(scene.panel.id()).unwrap().1, 54.0);
        assert_eq!(panel.body_id(), Some(retained));
        body_height.set(gfx_ui::lib::taffy::Dimension::length(61.0));
        idle(scene.as_mut(), ctx, (300.0, 220.0)).unwrap();
        assert_eq!(ctx.tree.size(scene.panel.id()).unwrap().1, 73.0);
        state.open.set(false);
        settled_semantic_snapshot(scene.as_mut(), ctx, (300.0, 220.0)).unwrap();
        assert_eq!(panel.status(), CollapsibleContentStatus::Exiting);
        assert!(index.contains(ctx, panel_id, "closed"));
        assert_eq!(panel.body_id(), Some(retained));
        theme.motion.set(MotionPolicy::Instant);
        idle(scene.as_mut(), ctx, (300.0, 220.0)).unwrap();
        assert_eq!(panel.status(), CollapsibleContentStatus::Retained);
        assert_eq!(panel.body_id(), Some(retained));
    });
}

#[component(hierarchy:trace {dialog trigger {line {title}}})]
struct DialogTrace {
    #[child]
    trace: Trace,
    #[child]
    dialog: Dialog,
    #[child]
    trigger: DialogTrigger<TraceAction>,
    #[child]
    line: TraceLine,
    #[child]
    title: TraceTitle,
}
#[test]
fn trace_action_is_the_actual_dialog_trigger() {
    with_build_context(|ctx| {
        let mut scene = DialogTrace::build(ctx).unwrap();
        let theme = Theme::default();
        scene.trace.configure(ctx, &theme).unwrap();
        scene
            .line
            .configure(ctx, &theme, TraceLineProps::default())
            .unwrap();
        scene
            .title
            .configure(ctx, &theme, "Open details".to_owned())
            .unwrap();
        scene
            .trigger
            .configure(
                ctx,
                &theme,
                &scene.dialog.context(),
                TraceActionProps {
                    accessible_name: "Open details",
                    ..Default::default()
                },
                None,
                DialogActionEvents::default(),
            )
            .unwrap();
        scene.trigger.automation_id("action");
        let view = idle(scene.as_mut(), ctx, (300.0, 220.0)).unwrap();
        let trigger = view.unique_node_by_automation_id("action").unwrap();
        assert_eq!(trigger.role, SemanticRole::Button);
        assert_eq!(trigger.has_popup, Some(SemanticPopup::Dialog));
        assert_eq!(trigger.expanded, Some(false));
        assert_eq!(
            view.nodes
                .iter()
                .filter(|node| node.role == SemanticRole::Button)
                .count(),
            1
        );
    });
}
