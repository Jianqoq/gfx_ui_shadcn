//! Custom arrow geometry must feed the same target calculation used by its timer.
use super::*;
use crate::{
    select::{
        position::{AlignedPlacement, Edge},
        scroll::{Row, Scroll},
    },
    style::Style,
    theme::Mode,
};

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
        assert_eq!(arrow.measured_height.get(), 48.);
        scroll.step(false, arrow.measured_height.get()).unwrap();
        assert_eq!(
            scroll.0.offset.get_val(),
            8.,
            "the timer target must use the actual 48px arrow, not a hard-coded 24px recipe"
        );
    });
}
