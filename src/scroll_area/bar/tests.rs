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
        let c = ScrollAreaContext::new(ctx, root.as_ref()).unwrap();
        let mut bar = ScrollBar::build(ctx).unwrap();
        bar.configure(ctx, &Theme::default(), &c, ScrollBarProps::default())
            .unwrap();
        root.drop_widget(ctx).unwrap();
        assert!(bar.data.press(0.).is_err());
    });
}
