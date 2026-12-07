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
        d.press(point).unwrap();
        d.start_drag(point, point + 18.).unwrap();
        assert_eq!(area.context().snapshot().unwrap().offset.1, 92.);
        assert!(area.context().activity().unwrap().scrolling_y);
        d.end_drag().unwrap();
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
        assert!(bar.data.press(0.).is_err());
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
        area.inner.horizontal.data.press(3.).unwrap();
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
fn thin_scrollbar_endpoint_moves_one_step_without_starting_a_thumb_drag() {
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
        let data = &area.inner.vertical.data;
        data.press(95.).unwrap();
        assert_eq!(area.context().snapshot().unwrap().offset.1, 40.);
        data.start_drag(95., 70.).unwrap();
        assert_eq!(area.context().snapshot().unwrap().offset.1, 40.);
        data.end_drag().unwrap();
        data.press(5.).unwrap();
        assert_eq!(area.context().snapshot().unwrap().offset.1, 0.);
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
