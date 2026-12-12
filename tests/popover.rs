#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        testing::with_build_context,
        var::StateCell,
    },
    popover::*,
    theme::{FONT_INTER, Theme},
};
#[component(hierarchy:root {header {title description} action})]
struct Body {
    #[child]
    root: Rect,
    #[child]
    header: PopoverHeader,
    #[child]
    title: PopoverTitle,
    #[child]
    description: PopoverDescription,
    #[child]
    action: Button,
}
impl Body {
    fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> gfx_ui::errors::Result<()> {
        self.header.configure(ctx, theme)?;
        self.title.configure(ctx, theme)?;
        self.title.root.text("Dimensions".to_owned());
        self.description.configure(ctx, theme)?;
        self.description
            .root
            .text("Set the dimensions for the layer.".to_owned());
        self.action.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Apply",
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        Ok(())
    }
}
fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 0.04, "{a} != {b}");
}

#[test]
fn header_typography_flows_into_the_retained_title_and_description() {
    use gfx_ui_shadcn::gfx_ui::{
        Brush, Color,
        text::{Family, TextStyle, TextStyleScope, TextWeight},
        var::State,
    };
    use gfx_ui_shadcn::theme::FONT_FAMILY;

    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut body = Body::build(ctx).unwrap();
        theme.provide_text_style(ctx, body.id()).unwrap();
        body.configure(ctx, &theme).unwrap();
        let header = State::new(TextStyle::default());
        ctx.provide_text_style(body.header.id(), &header).unwrap();
        let title = ctx
            .text_style_reader(body.title.id(), TextStyleScope::SelfAndAncestors)
            .unwrap();
        let description = ctx
            .text_style_reader(body.description.id(), TextStyleScope::SelfAndAncestors)
            .unwrap();
        let red = Color::rgb(153, 27, 27);
        for custom in [false, true, false] {
            header.set(if custom {
                TextStyle {
                    family: Some(Family::Monospace),
                    font_size: Some(18.0),
                    line_height: Some(26.0.into()),
                    weight: Some(TextWeight::BOLD),
                    color: Some(Brush::Solid(red)),
                    ..Default::default()
                }
            } else {
                TextStyle::default()
            });
            frames::idle(body.as_mut(), ctx, (520.0, 180.0)).unwrap();
            for reading in [&title, &description] {
                reading.prepare(ctx).unwrap();
                let style = reading.source().get_ref().clone();
                assert_eq!(
                    style.family,
                    Some(if custom {
                        Family::Monospace
                    } else {
                        FONT_FAMILY
                    })
                );
                assert_eq!(style.font_size, Some(if custom { 18.0 } else { 14.0 }));
                assert_eq!(
                    style.line_height,
                    Some(if custom { 26.0.into() } else { 20.0.into() })
                );
            }
            let tokens = theme.tokens.get_val();
            assert_eq!(title.source().get_ref().weight, Some(TextWeight::MEDIUM));
            assert_eq!(
                title.source().get_ref().color,
                Some(Brush::Solid(if custom { red } else { tokens.foreground }))
            );
            assert_eq!(
                description
                    .source()
                    .get_ref()
                    .weight
                    .unwrap_or(TextWeight::NORMAL),
                if custom {
                    TextWeight::BOLD
                } else {
                    TextWeight::NORMAL
                }
            );
            assert_eq!(
                description.source().get_ref().color,
                Some(Brush::Solid(tokens.muted_foreground))
            );
            assert_eq!(
                body.title.root.get_font_size(),
                if custom { 18.0 } else { 14.0 }
            );
            assert_eq!(
                body.description.root.get_line_height(),
                if custom { 26.0 } else { 20.0 }
            );
        }
    });
}

#[test]
fn standalone_native_content_tracks_live_anchor_and_keeps_all_parts_and_child_identity() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut content = PopoverContent::<Body>::build(ctx).unwrap();
        let anchor = StateCell::new(Some(AnchorRect {
            x: 100.0,
            y: 80.0,
            width: 40.0,
            height: 30.0,
        }));
        let viewport = StateCell::new((640.0, 480.0));
        content
            .configure(
                ctx,
                &theme,
                PopoverContentProps {
                    viewport: Some(&viewport),
                    ..PopoverContentProps::new(&anchor)
                },
            )
            .unwrap();
        content.body_mut().configure(ctx, &theme).unwrap();
        content.inner.popup.automation_id("popup");
        let button = content.body_mut().action.id();
        let snapshot = frames::idle(content.as_mut(), ctx, (640.0, 480.0)).unwrap();
        let node = snapshot.unique_node_by_automation_id("popup").unwrap();
        near(node.bounds.width, 288.0);
        near(node.bounds.x, 5.0);
        near(node.bounds.y, 114.0);
        anchor.set(Some(AnchorRect {
            x: 500.0,
            y: 420.0,
            width: 40.0,
            height: 30.0,
        }));
        let snapshot = frames::idle(content.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert_eq!(content.body_mut().action.id(), button);
        let node = snapshot.unique_node_by_automation_id("popup").unwrap();
        assert!(node.bounds.y < 420.0);
        assert_eq!(content.placement().get_val().unwrap().side, Side::Top);
    });
}
#[test]
fn default_state_is_nonmodal_and_controlled_values_remain_application_owned() {
    let state = PopoverState::<()>::default();
    assert_eq!(state.modal.get_val(), PopoverModal::NonModal);
    let source = StateCell::new(true);
    let controlled = PopoverState::<()>::controlled(source.clone());
    assert_eq!(controlled.modal.get_val(), PopoverModal::NonModal);
    assert!(controlled.open.get_val());
    source.set(false);
    assert!(!controlled.open.get_val());
}
#[test]
fn a_rejected_position_configuration_preserves_existing_native_bindings() {
    with_build_context(|ctx| {
        let mut content = PopoverContent::<Body>::build(ctx).unwrap();
        let anchor = StateCell::new(Some(AnchorRect {
            x: 100.0,
            y: 80.0,
            width: 40.0,
            height: 30.0,
        }));
        let viewport = StateCell::new((640.0, 480.0));
        content
            .configure(
                ctx,
                &Theme::default(),
                PopoverContentProps {
                    viewport: Some(&viewport),
                    ..PopoverContentProps::new(&anchor)
                },
            )
            .unwrap();
        content
            .body_mut()
            .configure(ctx, &Theme::default())
            .unwrap();
        frames::idle(content.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert!(
            content
                .configure(
                    ctx,
                    &Theme::default(),
                    PopoverContentProps {
                        position: Position {
                            side_offset: f64::NAN,
                            ..Default::default()
                        },
                        ..PopoverContentProps::new(&StateCell::new(None))
                    }
                )
                .is_err()
        );
        anchor.set(Some(AnchorRect {
            x: 200.0,
            y: 180.0,
            width: 40.0,
            height: 30.0,
        }));
        frames::idle(content.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert!(content.placement().get_val().unwrap().y > 180.0);
    });
}

#[test]
fn an_unpositioned_or_fully_hidden_anchor_removes_input_and_semantics_without_losing_measurement() {
    with_build_context(|ctx| {
        let mut content = PopoverContent::<Body>::build(ctx).unwrap();
        let anchor = StateCell::new(Some(AnchorRect {
            x: 100.0,
            y: 80.0,
            width: 40.0,
            height: 30.0,
        }));
        let viewport = StateCell::new((640.0, 480.0));
        content
            .configure(
                ctx,
                &Theme::default(),
                PopoverContentProps {
                    viewport: Some(&viewport),
                    ..PopoverContentProps::new(&anchor)
                },
            )
            .unwrap();
        content.inner.popup.automation_id("popup");
        content
            .body_mut()
            .configure(ctx, &Theme::default())
            .unwrap();
        content.body_mut().action.automation_id("action");
        let first = frames::idle(content.as_mut(), ctx, (640.0, 480.0)).unwrap();
        let id = first.unique_node_by_automation_id("action").unwrap().id;
        for next in [
            None,
            Some(AnchorRect {
                x: 1000.0,
                y: 80.0,
                width: 40.0,
                height: 30.0,
            }),
        ] {
            anchor.set(next);
            let hidden = frames::idle(content.as_mut(), ctx, (640.0, 480.0)).unwrap();
            assert!(hidden.unique_node_by_automation_id("popup").is_none());
            assert!(hidden.unique_node_by_automation_id("action").is_none());
            assert!(!content.inner.root.interaction_handle().is_enabled());
            assert!(
                ctx.tree.layout(content.popup_id()).unwrap().size.height > 0.0,
                "hidden geometry must remain measurable"
            );
        }
        anchor.set(Some(AnchorRect {
            x: 200.0,
            y: 180.0,
            width: 40.0,
            height: 30.0,
        }));
        let restored = frames::idle(content.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert_eq!(
            restored.unique_node_by_automation_id("action").unwrap().id,
            id
        );
        assert!(content.inner.root.interaction_handle().is_enabled());
    });
}

#[component(hierarchy:root {clip {trigger} popup})]
struct ClippedPopover {
    #[child]
    root: Rect,
    #[child]
    clip: Rect,
    #[child]
    trigger: PopoverTrigger<Button>,
    #[child]
    popup: Popover,
}

#[test]
fn a_root_popover_keeps_its_content_through_late_and_clipped_anchor_states() {
    use gfx_ui::var::State;
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };

    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let mut scene = ClippedPopover::build(ctx).unwrap();
        scene.root.width(pct(100.0)).height(pct(100.0));
        scene
            .clip
            .position(absolute())
            .inset_left(px(100.0))
            .inset_top(px(80.0))
            .width(px(176.0))
            .height(px(60.0));
        scene.clip.clip_children(true);
        scene.trigger.visible(false);
        let state = PopoverState::new(true);
        let colors = theme.clone();
        let samples = Rc::new(Cell::new(0));
        let measure = samples.clone();
        let offsets = State::new(PositionOffsets::default().with_side(move |_| {
            measure.set(measure.get() + 1);
            4.0
        }));
        let placement = Rc::new(RefCell::new(None));
        let observed = placement.clone();
        scene
            .popup
            .configure::<Body, _>(
                ctx,
                &theme,
                &state,
                PopoverProps {
                    offsets: Some(&offsets),
                    ..Default::default()
                },
                PopoverEvents::default(),
                move |content, ctx, _| {
                    content.inner.popup.automation_id("popover");
                    observed.replace(Some(content.placement()));
                    let body = content.body_mut();
                    body.configure(ctx, &colors)?;
                    body.action.automation_id("action");
                    Ok(())
                },
            )
            .unwrap();

        let waiting = frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        let waiting_action = waiting.unique_node_by_automation_id("action").unwrap();
        let id = waiting_action.id;
        let context = scene.popup.context();
        scene
            .trigger
            .configure(
                ctx,
                &theme,
                &context,
                PopoverTriggerProps::new(ButtonProps {
                    label: "Popover",
                    variant: ButtonVariant::Outline,
                    ..Default::default()
                }),
                PopoverActionEvents::default(),
            )
            .unwrap();
        scene
            .trigger
            .visible(true)
            .position(absolute())
            .inset_left(px(10.0))
            .inset_top(px(10.0));
        let shown = frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert_eq!(shown.unique_node_by_automation_id("action").unwrap().id, id);
        assert_ne!(
            shown.unique_node_by_automation_id("action").unwrap().bounds,
            waiting_action.bounds
        );
        let placement = placement.borrow().clone().unwrap();
        let before = placement.get_val().unwrap();
        assert!(!before.anchor_hidden);
        let before_calls = samples.get();
        assert!(before_calls > 0);
        let visible_bounds = shown
            .unique_node_by_automation_id("popover")
            .unwrap()
            .bounds;
        for (height, clipped) in [(8.0, true), (20.0, false), (60.0, false)] {
            scene.clip.height(px(height));
            let snapshot = frames::idle(scene.as_mut(), ctx, (640.0, 480.0)).unwrap();
            assert_eq!(
                snapshot.unique_node_by_automation_id("action").unwrap().id,
                id
            );
            assert_eq!(
                snapshot
                    .unique_node_by_automation_id("popover")
                    .unwrap()
                    .bounds,
                visible_bounds
            );
            assert_eq!(
                placement.get_val(),
                Some(Placement {
                    anchor_hidden: clipped,
                    ..before
                })
            );
            assert_eq!(
                samples.get(),
                before_calls,
                "clipping does not run offset callbacks"
            );
        }
    });
}

#[component(hierarchy:root {inner})]
struct NestedPopoverBody {
    #[child]
    root: Rect,
    #[child]
    inner: Popover,
}

#[test]
fn closing_nested_popovers_together_retires_the_authored_subtree() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let mut outer = Popover::<()>::build(ctx).unwrap();
        let outer_state = PopoverState::new(true);
        let inner_state = PopoverState::new(true);
        let inner = inner_state.clone();
        let colors = theme.clone();
        outer
            .configure::<NestedPopoverBody, _>(
                ctx,
                &theme,
                &outer_state,
                PopoverProps::default(),
                PopoverEvents::default(),
                move |content, ctx, _| {
                    content.inner.popup.automation_id("outer");
                    content.body_mut().inner.configure::<Body, _>(
                        ctx,
                        &colors,
                        &inner,
                        PopoverProps::default(),
                        PopoverEvents::default(),
                        |content, _, _| {
                            content.inner.popup.automation_id("inner");
                            Ok(())
                        },
                    )
                },
            )
            .unwrap();
        let open = frames::idle(outer.as_mut(), ctx, (640.0, 480.0)).unwrap();
        let first = open.unique_node_by_automation_id("inner").unwrap().id;
        assert!(open.unique_node_by_automation_id("outer").is_some());

        gfx_ui::var::batch(|| {
            inner_state.open.set(false);
            outer_state.open.set(false);
        });
        let closed = frames::idle(outer.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert!(closed.unique_node_by_automation_id("outer").is_none());
        assert!(closed.unique_node_by_automation_id("inner").is_none());

        gfx_ui::var::batch(|| {
            outer_state.open.set(true);
            inner_state.open.set(true);
        });
        let reopened = frames::idle(outer.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert_ne!(
            reopened.unique_node_by_automation_id("inner").unwrap().id,
            first
        );
    });
}

#[test]
fn native_hover_defaults_and_rejected_configuration_preserve_the_previous_trigger() {
    use std::time::Duration;
    let defaults = PopoverHoverOptions::default();
    assert!(!defaults.enabled);
    assert_eq!(defaults.delay, Duration::from_millis(300));
    assert_eq!(defaults.close_delay, Duration::ZERO);
    assert!(defaults.validate().is_ok());
    for (delay, close_delay) in [
        (Duration::MAX, Duration::ZERO),
        (Duration::ZERO, Duration::MAX),
    ] {
        assert!(
            PopoverHoverOptions {
                enabled: true,
                delay,
                close_delay
            }
            .validate()
            .is_err()
        );
    }
    with_build_context(|ctx| {
        let root = Popover::<()>::build(ctx).unwrap();
        let context = root.context();
        let mut trigger = PopoverTrigger::<Button>::build(ctx).unwrap();
        trigger
            .configure(
                ctx,
                &Theme::default(),
                &context,
                PopoverTriggerProps::new(ButtonProps {
                    label: "Original",
                    ..Default::default()
                }),
                Default::default(),
            )
            .unwrap();
        assert!(
            trigger
                .configure(
                    ctx,
                    &Theme::default(),
                    &context,
                    PopoverTriggerProps {
                        hover: PopoverHoverOptions {
                            delay: Duration::MAX,
                            ..Default::default()
                        },
                        ..PopoverTriggerProps::new(ButtonProps {
                            label: "Invalid",
                            ..Default::default()
                        })
                    },
                    Default::default()
                )
                .is_err()
        );
        let snapshot = frames::idle(trigger.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert!(
            snapshot
                .nodes
                .iter()
                .any(|n| n.name.as_deref() == Some("Original"))
        );
        assert!(
            !snapshot
                .nodes
                .iter()
                .any(|n| n.name.as_deref() == Some("Invalid"))
        );
        assert!(context.open(None).is_ok());
    });
}

#[test]
fn anchored_content_rejects_foreign_and_retired_owners_before_rebinding_paint() {
    use gfx_ui_shadcn::{
        gfx_ui::{build::Widget, elements::Rect, testing::with_build_context, var::StateCell},
        popover::{PopoverContent, PopoverContentProps},
        theme::Theme,
    };
    with_build_context(|first| {
        let mut content = PopoverContent::<Rect>::build(first).unwrap();
        let anchor = StateCell::new(None);
        content
            .configure(first, &Theme::default(), PopoverContentProps::new(&anchor))
            .unwrap();
        with_build_context(|second| {
            let _collision = PopoverContent::<Rect>::build(second).unwrap();
            assert!(
                content
                    .configure(second, &Theme::default(), PopoverContentProps::new(&anchor))
                    .is_err(),
                "an anchored surface cannot mutate another window with colliding IDs"
            );
        });
        content
            .configure(first, &Theme::default(), PopoverContentProps::new(&anchor))
            .unwrap();
        first.remove(content.id()).unwrap();
        assert!(
            content
                .configure(first, &Theme::default(), PopoverContentProps::new(&anchor))
                .is_err()
        );
    });
}

#[component(hierarchy:root {trigger popup})]
struct RetainedScene {
    #[child]
    root: Rect,
    #[child]
    trigger: PopoverTrigger,
    #[child]
    popup: Popover,
}
#[test]
fn retained_popover_reconfiguration_updates_host_geometry_without_replacing_the_authored_body() {
    use gfx_ui::layout::StyleExt;
    use gfx_ui::prelude::*;
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = RetainedScene::build(ctx).unwrap();
        let state = PopoverState::new(true);
        let offsets = gfx_ui_shadcn::gfx_ui::var::State::new(PositionOffsets::default());
        let theme = Theme::default();
        theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
        scene.root.width(px(900.0)).height(px(700.0));
        scene
            .popup
            .configure::<gfx_ui::elements::Text, _>(
                ctx,
                &theme,
                &state,
                PopoverProps::default(),
                PopoverEvents::default(),
                |content, _, _| {
                    content.inner.popup.automation_id("retained-popup");
                    content
                        .body_mut()
                        .text("Content".to_owned())
                        .automation_id("retained-body");
                    Ok(())
                },
            )
            .unwrap();
        scene
            .trigger
            .configure(
                ctx,
                &theme,
                &scene.popup.context(),
                PopoverTriggerProps::new(gfx_ui_shadcn::dialog::DialogButtonProps {
                    label: "Trigger",
                    ..Default::default()
                }),
                PopoverActionEvents::default(),
            )
            .unwrap();
        scene
            .trigger
            .position(absolute())
            .inset_left(px(200.0))
            .inset_top(px(200.0));
        let before = frames::idle(scene.as_mut(), ctx, (900.0, 700.0)).unwrap();
        let old = before
            .unique_node_by_automation_id("retained-popup")
            .unwrap();
        let bounds = old.bounds;
        let id = old.id;
        let body = before
            .unique_node_by_automation_id("retained-body")
            .unwrap()
            .id;
        scene
            .popup
            .configure::<gfx_ui::elements::Text, _>(
                ctx,
                &theme,
                &state,
                PopoverProps {
                    offsets: Some(&offsets),
                    position: Position {
                        side: Side::Right,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                PopoverEvents::default(),
                |_, _, _| panic!("retained geometry cannot recreate a body"),
            )
            .unwrap();
        let after = frames::idle(scene.as_mut(), ctx, (900.0, 700.0)).unwrap();
        let moved = after
            .unique_node_by_automation_id("retained-popup")
            .unwrap();
        assert_eq!(moved.id, id);
        assert_ne!((moved.bounds.x, moved.bounds.y), (bounds.x, bounds.y));
        assert_eq!(
            after
                .unique_node_by_automation_id("retained-body")
                .unwrap()
                .id,
            body
        );

        offsets.set(PositionOffsets::default().with_side(|_| 16.0));
        let updated = frames::idle(scene.as_mut(), ctx, (900.0, 700.0)).unwrap();
        let updated_popup = updated
            .unique_node_by_automation_id("retained-popup")
            .unwrap();
        assert_eq!(updated_popup.id, id);
        // Dry frames can still paint the opening scale around the resolved origin.
        let scale = moved.bounds.width
            / ctx
                .tree
                .layout(scene.popup.context().popup_id().unwrap())
                .unwrap()
                .size
                .width;
        assert!((updated_popup.bounds.x - moved.bounds.x - 12.0 * scale).abs() < 0.02);
        assert_eq!(
            updated
                .unique_node_by_automation_id("retained-body")
                .unwrap()
                .id,
            body
        );
    });
}
