//! Real native layout acceptance, independent of the controller's browser-oracle replay.
use super::*;
use crate::message_scroller::geometry::Scrollable;
use crate::message_scroller::{MessageScrollerItem, MessageScrollerItemProps};
use gfx_ui::{
    macros::component,
    testing::{settled_semantic_snapshot, with_build_context},
};

#[component(hierarchy:root {viewport})]
struct Case {
    #[child]
    root: Rect,
    #[child]
    viewport: MessageScrollerViewport,
}
struct Fixture {
    case: Box<Case>,
    provider: MessageScrollerProvider,
    ids: Rc<RefCell<Vec<ElementId>>>,
    heights: Vec<StateCell<gfx_ui::lib::taffy::Dimension>>,
    first_min_width: StateCell<gfx_ui::lib::taffy::LengthPercentageAuto>,
}
fn fixture(ctx: &mut BuildContext) -> Fixture {
    let mut case = Case::build(ctx).unwrap();
    case.root.width(px(520.)).height(px(240.));
    let provider =
        MessageScrollerProvider::new(ctx, case.root.as_ref(), Options::default()).unwrap();
    case.viewport
        .apply(ctx, &Theme::default(), &provider)
        .unwrap();
    let content = case.viewport.content_mut();
    content.apply(ctx, &provider).unwrap();
    content
        .root
        .gap(px(8.))
        .pad_left(px(12.))
        .pad_right(px(12.))
        .pad_top(px(12.))
        .pad_bottom(px(12.));
    let ids = Rc::new(RefCell::new(Vec::new()));
    let heights: Vec<_> = (0..8)
        .map(|_| StateCell::new(gfx_ui::lib::taffy::Dimension::length(64.)))
        .collect();
    let first_min_width = StateCell::new(gfx_ui::lib::taffy::LengthPercentageAuto::auto());
    for index in 1..=8 {
        let first_min_width = first_min_width.clone();
        let height = heights[index - 1].clone();
        let provider = provider.clone();
        let ids = ids.clone();
        content
            .root
            .handle()
            .push_with::<MessageScrollerItem, _>(move |item, ctx| {
                item.apply(
                    ctx,
                    &provider,
                    MessageScrollerItemProps {
                        message_id: Some(format!("m{index}")),
                        scroll_anchor: index == 3 || index == 7,
                    },
                )?;
                item.root.height(&height);
                if index == 1 {
                    item.root.min_width(&first_min_width);
                }
                ids.borrow_mut().push(item.id());
                Ok(())
            })
            .unwrap();
    }
    Fixture {
        case,
        provider,
        ids,
        heights,
        first_min_width,
    }
}
#[test]
fn initial_end_position_uses_real_native_overflow_in_the_first_settled_frame() {
    with_build_context(|ctx| {
        let Fixture {
            mut case, provider, ..
        } = fixture(ctx);
        let snapshot = settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(case.viewport.client_size(), (510., 240.));
        assert_eq!(case.viewport.position(), 352.);
        let layout = provider.0.model.borrow().layout().cloned().unwrap();
        assert_eq!(layout.scroll_height, 592.);
        assert_eq!(layout.rows.len(), 8);
        assert_eq!(layout.rows[0].top, 12.);
        assert_eq!(
            provider.scrollable().unwrap(),
            Scrollable {
                start: true,
                end: false
            }
        );
        assert!(
            snapshot
                .nodes
                .iter()
                .any(|node| node.role == SemanticRole::Log)
        );
    });
}
#[test]
fn horizontal_overflow_reserves_a_bottom_gutter_without_resetting_vertical_position() {
    with_build_context(|ctx| {
        let Fixture {
            mut case,
            first_min_width,
            ..
        } = fixture(ctx);
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(case.viewport.position(), 352.);

        let horizontal = case.viewport.inner.horizontal_rail.controller();
        for (minimum, height, maximum, position) in [
            (498., 240., 0., 0.),
            (499., 230., 1., 0.),
            (630., 230., 132., 1.),
            (486., 240., 0., 0.),
        ] {
            first_min_width.set(gfx_ui::lib::taffy::LengthPercentageAuto::length(minimum));
            settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
            assert_eq!(
                case.viewport.client_size(),
                (510., height),
                "row minimum {minimum}, viewport layout {:?}",
                ctx.tree.layout(case.viewport.id()).unwrap()
            );
            assert_eq!(case.viewport.position(), 352.);
            assert_eq!(case.viewport.horizontal_position(), position);
            assert_eq!(horizontal.max_offset(), maximum);
            horizontal.set_offset(maximum).unwrap();
        }
    });
}

#[test]
fn horizontal_gutter_and_thumb_can_exist_without_vertical_overflow() {
    with_build_context(|ctx| {
        let Fixture {
            mut case,
            heights,
            first_min_width,
            ..
        } = fixture(ctx);
        for height in &heights[1..] {
            height.set(gfx_ui::lib::taffy::Dimension::length(0.));
        }
        first_min_width.set(gfx_ui::lib::taffy::LengthPercentageAuto::length(630.));
        case.viewport.hovered.set(true);
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        let vertical = case.viewport.inner.rail.controller();
        let horizontal = case.viewport.inner.horizontal_rail.controller();
        assert_eq!(case.viewport.client_size(), (510., 230.));
        assert_eq!(vertical.max_offset(), 0.);
        assert_eq!(horizontal.max_offset(), 132.);
        assert_eq!(
            case.viewport
                .inner
                .horizontal_rail
                .get_base()
                .world_bounds(),
            gfx_ui::lib::peniko::kurbo::Rect::new(0., 230., 510., 240.)
        );
    });
}

#[test]
fn rtl_preserves_signed_scroll_on_resize_and_moves_both_rails_with_the_client_clip() {
    use gfx_ui::lib::{peniko::kurbo::Rect as Bounds, taffy::LengthPercentageAuto};

    with_build_context(|ctx| {
        let Fixture {
            mut case,
            provider,
            ids,
            first_min_width,
            ..
        } = fixture(ctx);
        let direction = StateCell::new(Direction::Rtl);
        case.viewport.inline_direction(&direction);
        case.viewport.hovered.set(true);
        first_min_width.set(LengthPercentageAuto::length(630.));
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();

        let horizontal = case.viewport.inner.horizontal_rail.controller();
        assert_eq!(case.viewport.client_size(), (510., 230.));
        assert_eq!(case.viewport.position(), 362.);
        assert_eq!(case.viewport.horizontal_position(), 0.);
        assert_eq!(horizontal.logical_offset(), 132.);
        assert_eq!(
            case.viewport.inner.body.clip.get().unwrap().rect,
            Bounds::new(10., 0., 520., 230.)
        );
        let vertical = case.viewport.inner.rail.get_base().world_bounds();
        assert_eq!((vertical.x0, vertical.x1), (0., 10.));
        assert_eq!(
            case.viewport
                .inner
                .horizontal_rail
                .get_base()
                .world_bounds(),
            Bounds::new(10., 230., 520., 240.)
        );
        let first = provider.0.geometries.borrow()[&ids.borrow()[0]].clone();
        let first_left = |ctx: &BuildContext| {
            let row = first.snapshot(ctx.tree).unwrap().unwrap();
            row.transform.transform_rect_bbox(row.border_box).x0
        };
        assert_eq!(first_left(ctx), -122.);

        horizontal.scroll_by(-51.).unwrap();
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(case.viewport.horizontal_position(), -51.);
        assert_eq!(first_left(ctx), -71.);

        first_min_width.set(LengthPercentageAuto::length(590.));
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(case.viewport.horizontal_position(), -51.);
        assert_eq!(first_left(ctx), -31.);

        first_min_width.set(LengthPercentageAuto::length(530.));
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(case.viewport.horizontal_position(), -32.);
        assert_eq!(first_left(ctx), 10.);

        direction.set(Direction::Ltr);
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(case.viewport.horizontal_position(), 0.);
        assert_eq!(case.viewport.position(), 362.);
        assert_eq!(first_left(ctx), 12.);
        let vertical = case.viewport.inner.rail.get_base().world_bounds();
        assert_eq!((vertical.x0, vertical.x1), (510., 520.));
        assert_eq!(
            case.viewport.inner.body.clip.get().unwrap().rect,
            Bounds::new(0., 0., 510., 230.)
        );
    });
}

#[test]
fn switching_providers_hides_stale_content_until_the_new_opening_is_presented() {
    with_build_context(|ctx| {
        let Fixture { mut case, .. } = fixture(ctx);
        let theme = Theme::default();
        let viewport = "pending-viewport";
        case.viewport.inner.root.automation_id(viewport);
        let shown = settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert!(shown.unique_node_by_automation_id(viewport).is_some());
        assert_eq!(case.viewport.position(), 352.);

        let provider =
            MessageScrollerProvider::new(ctx, case.root.as_ref(), Options::default()).unwrap();
        case.viewport.apply(ctx, &theme, &provider).unwrap();
        let pending = settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert!(provider.0.pending_default.get_val());
        assert!(
            pending.unique_node_by_automation_id(viewport).is_none(),
            "a pending viewport is still exposed"
        );
        let mut hits = gfx_ui::hit_test::result::BoxHitTestResult::default();
        assert!(!case.viewport.hit_test(&mut hits, (25., 25.), None).unwrap());

        case.viewport.content_mut().apply(ctx, &provider).unwrap();
        let shown = settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert!(!provider.0.pending_default.get_val());
        assert_eq!(case.viewport.position(), 352.);
        assert!(
            shown
                .unique_node_by_automation_id(viewport)
                .is_some_and(|node| node.focusable)
        );
    });
}
#[test]
fn commands_use_actual_native_message_geometry_and_repeated_scene_updates_are_stable() {
    with_build_context(|ctx| {
        let Fixture {
            mut case, provider, ..
        } = fixture(ctx);
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert!(provider.scroll_to_start(Behavior::Instant).unwrap());
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(case.viewport.position(), 0.);
        assert!(
            provider
                .scroll_to_message(
                    "m3",
                    ScrollOptions {
                        behavior: Behavior::Instant,
                        ..Default::default()
                    }
                )
                .unwrap()
        );
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(case.viewport.position(), 144.);
        for _ in 0..3 {
            settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
            assert_eq!(case.viewport.position(), 144.);
        }
    });
}

fn row_top(provider: &MessageScrollerProvider, ctx: &BuildContext, id: ElementId) -> f64 {
    let geometry = provider.0.geometries.borrow()[&id]
        .snapshot(ctx.tree)
        .unwrap()
        .unwrap();
    geometry
        .transform
        .transform_rect_bbox(geometry.border_box)
        .y0
}
#[test]
fn prepending_native_rows_preserves_the_reading_position_and_append_does_not_follow_by_default() {
    with_build_context(|ctx| {
        let Fixture {
            mut case,
            provider,
            ids,
            ..
        } = fixture(ctx);
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        provider
            .scroll_to_message(
                "m3",
                ScrollOptions {
                    behavior: Behavior::Instant,
                    ..Default::default()
                },
            )
            .unwrap();
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        let m3 = ids.borrow()[2];
        let before = row_top(&provider, ctx, m3);
        let source = provider.clone();
        case.viewport
            .content_mut()
            .root
            .handle()
            .insert_with::<MessageScrollerItem, _>(0, move |item, ctx| {
                item.apply(
                    ctx,
                    &source,
                    MessageScrollerItemProps {
                        message_id: Some("older".into()),
                        scroll_anchor: false,
                    },
                )?;
                item.root.height(px(48.));
                Ok(())
            })
            .unwrap();
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(case.viewport.position(), 200.);
        assert_eq!(row_top(&provider, ctx, m3), before);
        provider.scroll_to_end(Behavior::Instant).unwrap();
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(case.viewport.position(), 408.);
        let source = provider.clone();
        case.viewport
            .content_mut()
            .root
            .handle()
            .push_with::<MessageScrollerItem, _>(move |item, ctx| {
                item.apply(
                    ctx,
                    &source,
                    MessageScrollerItemProps {
                        message_id: Some("m9".into()),
                        scroll_anchor: false,
                    },
                )?;
                item.root.height(px(64.));
                Ok(())
            })
            .unwrap();
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(case.viewport.position(), 408.);
        assert_eq!(
            provider.0.model.borrow().layout().unwrap().scroll_height,
            720.
        );
    });
}
#[test]
fn native_stream_growth_and_new_anchor_wait_for_actual_tail_layout_before_clamping() {
    with_build_context(|ctx| {
        let Fixture {
            mut case,
            provider,
            heights,
            ..
        } = fixture(ctx);
        provider
            .configure(Options {
                auto_scroll: true,
                ..Default::default()
            })
            .unwrap();
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        heights[7].set(gfx_ui::lib::taffy::Dimension::length(160.));
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(case.viewport.position(), 448.);
        let source = provider.clone();
        case.viewport
            .content_mut()
            .root
            .handle()
            .push_with::<MessageScrollerItem, _>(move |item, ctx| {
                item.apply(
                    ctx,
                    &source,
                    MessageScrollerItemProps {
                        message_id: Some("m9".into()),
                        scroll_anchor: true,
                    },
                )?;
                item.root.height(px(64.));
                Ok(())
            })
            .unwrap();
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(provider.0.tail.get_val().0, 88.);
        assert_eq!(
            provider.0.model.borrow().layout().unwrap().scroll_height,
            848.
        );
        assert_eq!(case.viewport.position(), 608.);
        for _ in 0..3 {
            settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
            assert_eq!(case.viewport.position(), 608.);
        }
    });
}

#[test]
fn scrollbar_is_inside_the_reserved_trailing_gutter_after_native_scene_projection() {
    with_build_context(|ctx| {
        let Fixture {
            mut case, provider, ..
        } = fixture(ctx);
        case.viewport.hovered.set(true);
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        let viewport = case.viewport.geometry.snapshot(ctx.tree).unwrap().unwrap();
        let client = viewport.transform.transform_rect_bbox(viewport.padding_box);
        let thumb = case.viewport.inner.rail.thumb.get_base().world_bounds();
        assert_eq!(thumb.x0, client.x1 - f64::from(GUTTER));
        assert_eq!(thumb.x1, client.x1);
        assert!(provider.scrollable().unwrap().start);
    });
}

#[test]
fn zero_position_opening_and_resize_project_new_rail_metrics_without_a_scroll_event() {
    with_build_context(|ctx| {
        let Fixture {
            mut case, provider, ..
        } = fixture(ctx);
        provider
            .configure(Options {
                opening: Opening::Start,
                ..Default::default()
            })
            .unwrap();
        case.viewport.hovered.set(true);
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(case.viewport.position(), 0.);
        assert_eq!(
            case.viewport.inner.rail.thumb.get_base().world_bounds().x0,
            510.
        );
        case.root.width(px(460.)).height(px(320.));
        settled_semantic_snapshot(case.as_mut(), ctx, (460., 320.)).unwrap();
        let thumb = case.viewport.inner.rail.thumb.get_base().world_bounds();
        assert_eq!(thumb.x0, 450.);
        assert_eq!(thumb.y0, 0.);
        assert!((thumb.height() - (320. * 320. / 592_f64).floor()).abs() < 1.);
        assert_eq!(case.viewport.client_size(), (450., 320.));
    });
}
#[test]
fn smooth_commands_obey_instant_policy_and_a_policy_change_finishes_an_inflight_motion() {
    with_build_context(|ctx| {
        let Fixture {
            mut case, provider, ..
        } = fixture(ctx);
        let theme = Theme::default();
        // Reapply against a distinct provider so this also exercises context transfer.
        let next =
            MessageScrollerProvider::new(ctx, case.root.as_ref(), Options::default()).unwrap();
        case.viewport.apply(ctx, &theme, &next).unwrap();
        case.viewport.content_mut().apply(ctx, &next).unwrap();
        // The original rows intentionally remain bound to their original id registry;
        // edge commands use the same actual content without inventing new message refs.
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert!(provider.0.model.borrow().layout().is_none());
        theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
        next.scroll_to_start(Behavior::Smooth).unwrap();
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(case.viewport.position(), 0.);
        theme.motion.set(gfx_ui::motion::MotionPolicy::Animated(
            std::time::Duration::from_millis(150),
        ));
        next.scroll_to_end(Behavior::Smooth).unwrap();
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(
            case.viewport.position(),
            0.,
            "the native Motion binding owns temporal advancement"
        );
        theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
        assert_eq!(case.viewport.position(), 352.);
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(case.viewport.position(), 352.);
    });
}

#[test]
fn reapplying_the_same_provider_accepts_a_new_live_theme_without_discarding_scroll_history() {
    with_build_context(|ctx| {
        let Fixture {
            mut case, provider, ..
        } = fixture(ctx);
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        provider.scroll_to_start(Behavior::Instant).unwrap();
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        let theme = Theme::default();
        theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
        case.viewport.apply(ctx, &theme, &provider).unwrap();
        assert!(
            provider.0.model.borrow().layout().is_some(),
            "same-provider reconfiguration must keep scroll history"
        );
        provider.scroll_to_end(Behavior::Smooth).unwrap();
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(
            case.viewport.position(),
            352.,
            "the new Instant policy was ignored"
        );
    });
}
