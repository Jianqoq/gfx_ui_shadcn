use super::*;
#[test]
fn rail_wheels_use_only_their_own_axis_and_report_activity_without_viewport_input() {
    gfx_ui::testing::with_build_context(|ctx| {
        let mut area = crate::scroll_area::ScrollArea::<Rect>::build(ctx).unwrap();
        area.width(px(200.)).height(px(100.));
        area.content_mut().width(px(400.)).height(px(500.));
        area.configure(
            ctx,
            &Theme::default(),
            crate::scroll_area::ScrollAreaProps {
                horizontal_scrollbar: true,
                ..Default::default()
            },
        )
        .unwrap();
        crate::test_frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        assert!(!area.inner.horizontal.data.wheel(0., -1.).unwrap());
        assert_eq!(area.context().snapshot().unwrap().offset, (0., 0.));
        assert!(area.inner.horizontal.data.wheel(-1., -1.).unwrap());
        assert_eq!(area.context().snapshot().unwrap().offset, (40., 0.));
        assert!(area.context().activity().unwrap().scrolling_x);
        assert!(!area.context().activity().unwrap().scrolling_y);
        assert!(area.inner.vertical.data.wheel(-1., -1.).unwrap());
        assert_eq!(area.context().snapshot().unwrap().offset, (40., 40.));
        area.context().scroll_to(200., 400.).unwrap();
        assert!(!area.inner.horizontal.data.wheel(-1., 0.).unwrap());
        assert!(!area.inner.vertical.data.wheel(0., -1.).unwrap());
    });
}
#[test]
fn the_first_captured_move_scrolls_and_enters_scrolling_state() {
    gfx_ui::testing::with_build_context(|ctx| {
        let mut area = crate::scroll_area::ScrollArea::<Rect>::build(ctx).unwrap();
        area.width(px(200.)).height(px(100.));
        area.content_mut().width(px(400.)).height(px(500.));
        area.configure(ctx, &Theme::default(), Default::default())
            .unwrap();
        crate::test_frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        let d = &area.inner.vertical.data;
        let (start, length) = d.thumb_bounds.get();
        let point = start + length / 2.;
        d.press(point, false).unwrap();
        d.start_drag(
            point,
            RailPoint {
                along: f64::from(point + 18.),
                across: 5.,
            },
        )
        .unwrap();
        assert_eq!(area.context().snapshot().unwrap().offset.1, 92.);
        assert!(area.context().activity().unwrap().scrolling_y);
        d.end_drag(false).unwrap();
        assert!(!area.context().activity().unwrap().scrolling_y);
    });
}
#[test]
fn pointer_mapping_uses_the_measured_thumb_when_a_caller_overrides_its_length() {
    gfx_ui::testing::with_build_context(|ctx| {
        let mut area = crate::scroll_area::ScrollArea::<Rect>::build(ctx).unwrap();
        area.width(px(200.)).height(px(100.));
        area.content_mut().width(px(400.)).height(px(500.));
        area.configure(ctx, &Theme::default(), Default::default())
            .unwrap();
        area.inner.vertical.thumb_mut().height(px(60.));
        crate::test_frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        assert_eq!(area.inner.vertical.thumb().get_base().get_size().1, 60.);
        assert_eq!(area.inner.vertical.data.geometry.get().input_travel(), 38.);
    });
}
#[test]
fn a_retired_scroll_context_is_not_treated_as_an_unconfigured_bar() {
    gfx_ui::testing::with_build_context(|ctx| {
        let mut root = Rect::build(ctx).unwrap();
        let c = ScrollAreaContext::new(ctx, root.as_ref(), StateCell::default()).unwrap();
        let mut bar = ScrollBar::build(ctx).unwrap();
        bar.configure(ctx, &Theme::default(), &c, ScrollBarProps::default())
            .unwrap();
        root.drop_widget(ctx).unwrap();
        assert!(bar.data.press(0., false).is_err());
    });
}

#[test]
fn a_css_rtl_track_under_ltr_context_keeps_the_sources_negative_unclamped_target() {
    gfx_ui::testing::with_build_context(|ctx| {
        let mut area = crate::scroll_area::ScrollArea::<Rect>::build(ctx).unwrap();
        area.width(px(240.)).height(px(160.));
        area.inner
            .root
            .border_widths(gfx_ui::props::BorderWidths::all(1.));
        area.content_mut().width(px(360.)).height(px(520.));
        area.configure(
            ctx,
            &Theme::default(),
            crate::scroll_area::ScrollAreaProps {
                direction: Direction::Rtl,
                horizontal_scrollbar: true,
                ..Default::default()
            },
        )
        .unwrap();
        crate::test_frames::idle(area.as_mut(), ctx, (240., 160.)).unwrap();
        area.context().scroll_to(61., 0.).unwrap();
        crate::test_frames::idle(area.as_mut(), ctx, (240., 160.)).unwrap();
        area.inner.horizontal.data.press(3., false).unwrap();
        let browser: serde_json::Value = serde_json::from_str(include_str!(
            "../../../tests/fixtures/scroll-area-direction-browser.json"
        ))
        .unwrap();
        let case = browser["reports"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| {
                r["style"] == "nova"
                    && r["mode"] == "light"
                    && r["scene"] == "direction-rtl-rtl-ltr"
            })
            .unwrap();
        let expected = case["phases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["op"] == "track")
            .unwrap()["state"]["offset"]
            .as_f64()
            .unwrap() as f32;
        assert_eq!(
            area.context().snapshot().unwrap().offset.0,
            expected,
            "track ratio is a raw CSS coordinate; early positive clamping loses valid RTL movement"
        );
    });
}

#[test]
fn thin_scrollbar_clicks_keep_pending_steps_on_release_but_cancel_on_capture_loss() {
    use std::time::Duration;
    gfx_ui::testing::with_build_context(|ctx| {
        let mut area = crate::scroll_area::ScrollArea::<Rect>::build(ctx).unwrap();
        let theme = Theme::default();
        area.width(px(200.)).height(px(100.));
        area.content_mut().width(px(190.)).height(px(500.));
        area.configure(ctx, &theme, Default::default()).unwrap();
        area.inner
            .vertical
            .use_thin_skin(ctx, &theme, ScrollOrientation::Vertical)
            .unwrap();
        crate::test_frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        let bar = &area.inner.vertical;
        let data = &bar.data;
        let owner = bar.inner.root.id();
        let offset = || area.context().snapshot().unwrap().offset.1;
        let seek = |ctx: &mut BuildContext, ms| {
            ctx.motion_manager.update_animations().unwrap();
            ctx.motion_manager
                .seek_component_animations(&owner, Duration::from_millis(ms))
                .unwrap();
            ctx.motion_manager.update_animations().unwrap();
        };
        data.press(95., false).unwrap();
        assert_eq!(offset(), 0.);
        data.start_drag(
            95.,
            RailPoint {
                along: 70.,
                across: 5.,
            },
        )
        .unwrap();
        assert_eq!(offset(), 0.);
        assert!(data.pressed.get().is_none());
        data.end_drag(false).unwrap();
        seek(ctx, 100);
        assert!((offset() - 20.).abs() <= 0.5);

        data.press(95., false).unwrap();
        data.end_drag(false).unwrap();
        seek(ctx, 300);
        assert_eq!(offset(), 80.);

        data.press(5., false).unwrap();
        seek(ctx, 80);
        let interrupted = offset();
        assert!(interrupted < 80. && interrupted > 40.);
        data.end_drag(true).unwrap();
        seek(ctx, 300);
        assert_eq!(offset(), interrupted);

        data.press(64., true).unwrap();
        let jumped = offset();
        assert!(jumped > 240.);
        data.start_drag(
            64.,
            RailPoint {
                along: 70.,
                across: 5.,
            },
        )
        .unwrap();
        assert!(offset() > jumped);
        data.end_drag(false).unwrap();
        let dragged = offset();
        seek(ctx, 300);
        assert_eq!(offset(), dragged);
        data.press(64., true).unwrap();
        assert!(matches!(data.pressed.get(), Some(ThumbDrag::Thin(_))));
        let interrupted = offset();
        data.stop_thin_interaction();
        data.start_drag(
            64.,
            RailPoint {
                along: 75.,
                across: 5.,
            },
        )
        .unwrap();
        assert_eq!(offset(), interrupted);
        assert!(data.pressed.get().is_none());
    });
}

#[test]
fn repeated_thin_scrollbar_clicks_keep_the_velocity_of_the_visible_step() {
    use std::time::Duration;
    gfx_ui::testing::with_build_context(|ctx| {
        let mut area = crate::scroll_area::ScrollArea::<Rect>::build(ctx).unwrap();
        let theme = Theme::default();
        area.width(px(200.)).height(px(100.));
        area.content_mut().width(px(190.)).height(px(500.));
        area.configure(ctx, &theme, Default::default()).unwrap();
        area.inner
            .vertical
            .use_thin_skin(ctx, &theme, ScrollOrientation::Vertical)
            .unwrap();
        crate::test_frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        let bar = &area.inner.vertical;
        let data = &bar.data;
        let owner = bar.inner.root.id();
        let offset = || area.context().snapshot().unwrap().offset.1;
        let click = |point| {
            data.press(point, false).unwrap();
            data.end_drag(false).unwrap();
        };
        let seek = |ctx: &mut BuildContext, ms| {
            ctx.motion_manager.update_animations().unwrap();
            ctx.motion_manager
                .seek_component_animations(&owner, Duration::from_millis(ms))
                .unwrap();
            ctx.motion_manager.update_animations().unwrap();
        };

        click(95.);
        seek(ctx, 80);
        let before_reversing = offset();
        assert!((12. ..15.).contains(&before_reversing));
        click(5.);
        seek(ctx, 30);
        assert!(
            offset() > before_reversing + 3.,
            "reversal discarded forward velocity"
        );
        seek(ctx, 250);
        assert_eq!(offset(), 0.);

        click(95.);
        seek(ctx, 80);
        let before_continuing = offset();
        click(95.);
        seek(ctx, 10);
        assert!(
            offset() > before_continuing + 2.,
            "second forward step restarted from rest"
        );
        seek(ctx, 250);
        assert_eq!(offset(), 80.);
    });
}

#[test]
fn thin_scrollbar_in_a_rtl_ancestor_uses_the_preformatted_viewports_direction() {
    use crate::direction::DirectionProvider;
    use crate::scroll_area::ScrollArea;
    gfx_ui::testing::with_build_context(|ctx| {
        let mut wrapper = DirectionProvider::<ScrollArea<Rect>>::build(ctx).unwrap();
        wrapper
            .configure(ctx, Some(&StateCell::new(Direction::Rtl)))
            .unwrap();
        let theme = Theme::default();
        let area = &mut wrapper.root;
        area.width(px(200.)).height(px(100.));
        area.content_mut().width(px(400.)).height(px(80.));
        area.configure(
            ctx,
            &theme,
            crate::scroll_area::ScrollAreaProps {
                horizontal_scrollbar: true,
                direction: Direction::Ltr,
                ..Default::default()
            },
        )
        .unwrap();
        area.inner
            .horizontal
            .use_thin_skin(ctx, &theme, ScrollOrientation::Horizontal)
            .unwrap();
        let scroll = area.context();
        let rail = area.inner.horizontal.data.clone();
        crate::test_frames::idle(wrapper.as_mut(), ctx, (200., 100.)).unwrap();
        assert!(rail.wheel(-1., 0.).unwrap());
        assert_eq!(scroll.snapshot().unwrap().offset.0, 40.);
        crate::test_frames::idle(wrapper.as_mut(), ctx, (200., 100.)).unwrap();
        assert!(rail.motion.get_val().as_coeffs()[4] > 0.);
    });
}
