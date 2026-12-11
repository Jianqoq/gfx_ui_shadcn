//! Custom arrow geometry must feed the same target calculation used by its timer.
use super::*;
use crate::{
    data::Reading,
    select::{
        position::{AlignedPlacement, Edge},
        scroll::{Row, Scroll},
    },
    style::Style,
    theme::Mode,
};

#[component(hierarchy:root {mark})]
struct AuthoredArrow {
    #[child]
    root: Rect,
    #[child]
    mark: Rect,
}

impl SelectScrollButtonSurface for AuthoredArrow {
    fn select_scroll_button_surface_mut(&mut self) -> &mut Rect {
        &mut self.root
    }
}

#[test]
fn an_authored_arrow_shares_root_geometry_with_its_live_source_state() {
    gfx_ui::testing::with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let scroll = Scroll::new(ctx, owner.id()).unwrap();
        let mut arrow = SelectScrollButtonWithRoot::<AuthoredArrow, true>::build(ctx).unwrap();
        arrow
            .configure(ctx, &Theme::default(), &scroll.context())
            .unwrap();
        let id = arrow.id();
        let source = Reading::new(ctx, Rc::downgrade(&arrow.get_base().get_redraw_signal()));
        let extra = gfx_ui::var::State::new(Attributes::default().with("author", "caller"));
        let mut state = None;
        arrow
            .render_root(
                ctx,
                SelectScrollButtonRootProps {
                    keep_mounted: true,
                    attributes: Some(&extra),
                    ..Default::default()
                },
                |root, live| {
                    assert_eq!(root.root.id(), id);
                    root.root.height(px(28.));
                    root.mark.width(px(6.)).height(px(4.));
                    state = Some(live.clone());
                },
            )
            .unwrap();
        let state = state.unwrap();
        assert!(source.is_mounted(ctx, id));
        assert!(!source.contains(ctx, id, "visible"));
        assert!(!state.get_val().visible);
        assert_eq!(state.get_val().side, Some(Side::Bottom));
        assert_eq!(
            source.read(ctx, id, "side", str::to_owned).as_deref(),
            Some("bottom")
        );
        assert!(source.contains(ctx, id, "author"));
        gfx_ui::testing::settled_semantic_snapshot(arrow.as_mut(), ctx, (100., 100.)).unwrap();
        assert_eq!(arrow.hover.height.get(), 28.);
        assert_eq!(arrow.inner.root.mark.get_size(), (6., 4.));
        assert_eq!(arrow.inner.icon.get_base().get_size(), (0., 0.));

        scroll
            .0
            .source_position
            .set((None, super::super::Align::Center));
        scroll.0.up.set(true);
        assert!(state.get_val().visible);
        assert_eq!(state.get_val().side, None);
        assert!(source.contains(ctx, id, "visible"));
        assert_eq!(
            source.read(ctx, id, "side", str::to_owned).as_deref(),
            Some("none")
        );
        extra.set(Attributes::default().with("direction", "custom"));
        assert!(!source.contains(ctx, id, "author"));
        assert_eq!(
            source.read(ctx, id, "direction", str::to_owned).as_deref(),
            Some("custom")
        );

        scroll.0.up.set(false);
        for _ in 0..3 {
            gfx_ui::testing::settled_semantic_snapshot(arrow.as_mut(), ctx, (100., 100.)).unwrap();
        }
        assert!(source.is_mounted(ctx, id));
        assert!(!source.contains(ctx, id, "ending-style"));
        assert!(!state.get_val().visible);
        arrow
            .render_root(ctx, SelectScrollButtonRootProps::default(), |_, _| {})
            .unwrap();
        assert!(!source.is_mounted(ctx, id));
    });
}

#[test]
fn configuring_an_arrow_preserves_authored_leave_handlers() {
    gfx_ui::testing::with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let scroll = Scroll::new(ctx, owner.id()).unwrap();
        let mut arrow = SelectScrollDownButton::build(ctx).unwrap();
        arrow.inner.root.on_hovered_out(ctx, |_| Ok(()));
        for _ in 0..2 {
            arrow
                .configure(
                    ctx,
                    &Theme::new(Mode::Light, Style::Nova),
                    &scroll.context(),
                )
                .unwrap();
            assert_eq!(
                gfx_ui::testing::pointer_handler_counts(ctx, arrow.id()).hovered_out,
                2
            );
        }
    });
}

#[test]
fn scroll_arrow_source_phases_follow_visibility_and_reversal() {
    check_phases::<true>();
    check_phases::<false>();
}

fn check_phases<const UP: bool>() {
    gfx_ui::testing::with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let scroll = Scroll::new(ctx, owner.id()).unwrap();
        let visible = if UP { &scroll.0.up } else { &scroll.0.down };
        let mut arrow = SelectScrollButton::<UP>::build(ctx).unwrap();
        arrow
            .configure(
                ctx,
                &Theme::new(Mode::Light, Style::Nova),
                &scroll.context(),
            )
            .unwrap();
        let id = arrow.id();
        let source = Reading::new(ctx, Rc::downgrade(&arrow.get_base().get_redraw_signal()));
        let frame = |arrow: &mut SelectScrollButton<UP>, ctx: &mut BuildContext| {
            gfx_ui::testing::settled_semantic_snapshot(arrow, ctx, (100., 100.)).unwrap();
        };
        assert!(!source.is_mounted(ctx, id));
        visible.set(true);
        assert!(source.contains(ctx, id, "visible"));
        assert!(source.contains(ctx, id, "starting-style"));
        frame(arrow.as_mut(), ctx);
        assert!(source.contains(ctx, id, "starting-style"));
        frame(arrow.as_mut(), ctx);
        assert!(!source.contains(ctx, id, "starting-style"));

        visible.set(false);
        assert!(source.is_mounted(ctx, id));
        assert!(!source.contains(ctx, id, "visible"));
        assert!(source.contains(ctx, id, "ending-style"));
        visible.set(true);
        assert!(source.contains(ctx, id, "visible"));
        assert!(source.contains(ctx, id, "ending-style"));
        assert!(!source.contains(ctx, id, "starting-style"));
        frame(arrow.as_mut(), ctx);
        frame(arrow.as_mut(), ctx);
        assert!(!source.contains(ctx, id, "ending-style"));

        visible.set(false);
        frame(arrow.as_mut(), ctx);
        assert!(source.contains(ctx, id, "ending-style"));
        frame(arrow.as_mut(), ctx);
        assert!(!source.is_mounted(ctx, id));
        visible.set(true);
        assert!(source.contains(ctx, id, "starting-style"));
    });
}

#[test]
fn scrolling_respects_a_custom_arrows_resolved_height() {
    gfx_ui::testing::with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let scroll = Scroll::new(ctx, owner.id()).unwrap();
        scroll.0.open.set(true);
        scroll.0.aligned.set(Some(AlignedPlacement {
            x: 0.,
            y: 10.,
            height: 100.,
            scroll: 0.,
            edge: Edge::Top,
            reached_max: true,
        }));
        scroll.metrics(200., 100.);
        scroll.0.rows.replace(
            (0..10)
                .map(|i| Row {
                    id: gfx_ui::ids::ElementId::new(1),
                    top: f64::from(i) * 20.,
                    height: 20.,
                })
                .collect(),
        );
        let mut arrow = SelectScrollDownButton::build(ctx).unwrap();
        arrow
            .configure(
                ctx,
                &Theme::new(Mode::Light, Style::Nova),
                &scroll.context(),
            )
            .unwrap();
        arrow.width(px(100.)).height(px(48.));
        gfx_ui::testing::semantic_snapshot(arrow.as_mut(), ctx, (100., 100.)).unwrap();
        assert_eq!(arrow.get_base().get_size().1, 48.);
        assert_eq!(arrow.hover.height.get(), 48.);
        scroll.step(false, arrow.hover.height.get()).unwrap();
        assert_eq!(
            scroll.0.offset.get_val(),
            8.,
            "the timer target must use the actual 48px arrow, not a hard-coded 24px recipe"
        );
    });
}
