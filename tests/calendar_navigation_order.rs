//! The after-caption buttons use the source's reading order and visual containing block.
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    calendar::{
        Calendar, CalendarCaption, CalendarMode, CalendarNavigationLayout, CalendarProps,
        CalendarState,
    },
    direction::Direction,
    gfx_ui::{build::Widget, semantics::SemanticRole, testing::with_build_context},
    theme::{FONT_INTER, Theme},
};

#[test]
fn after_caption_navigation_follows_the_last_caption_and_spans_the_months_row() {
    for (months, direction) in [
        (1, Direction::Ltr),
        (2, Direction::Ltr),
        (2, Direction::Rtl),
    ] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let today = "2025-10-15".parse().unwrap();
            let mut calendar = Calendar::build(ctx).unwrap();
            calendar
                .configure(
                    ctx,
                    &Theme::default(),
                    &CalendarState::new(today),
                    CalendarProps {
                        today: Some(today),
                        mode: CalendarMode::Single { required: false },
                        caption_layout: CalendarCaption::Dropdown,
                        nav_layout: CalendarNavigationLayout::AfterCaption,
                        start_month: Some("2024-05-01".parse().unwrap()),
                        end_month: Some("2026-02-01".parse().unwrap()),
                        number_of_months: months,
                        direction,
                        ..Default::default()
                    },
                    Default::default(),
                )
                .unwrap();
            let snapshot = frames::idle(calendar.as_mut(), ctx, (880.0, 640.0)).unwrap();
            let last = months - 1;
            let position = |id: &str| {
                snapshot
                    .nodes
                    .iter()
                    .position(|node| node.visible && node.automation_id.as_deref() == Some(id))
                    .unwrap_or_else(|| panic!("{months} month(s) {direction:?}: missing {id}"))
            };
            let ordered = [
                position(&format!("month-{last}.month-dropdown")),
                position(&format!("month-{last}.year-dropdown")),
                position("previous"),
                position("next"),
                position(&format!("month-{last}.grid")),
            ];
            assert!(
                ordered.windows(2).all(|pair| pair[0] < pair[1]),
                "{ordered:?}"
            );

            let previous = &snapshot.nodes[ordered[2]];
            let next = &snapshot.nodes[ordered[3]];
            let navigation = snapshot.node(previous.parent.unwrap()).unwrap();
            assert_eq!(navigation.role, SemanticRole::Navigation);
            assert_eq!(next.parent, Some(navigation.id));
            let left = if direction == Direction::Ltr { 0 } else { last };
            let right = last - left;
            let left_grid = snapshot.nodes[position(&format!("month-{left}.grid"))].bounds;
            let right_grid = snapshot.nodes[position(&format!("month-{right}.grid"))].bounds;
            let expected_right = right_grid.x + right_grid.width;
            let actual_right = navigation.bounds.x + navigation.bounds.width;
            assert!((navigation.bounds.x - left_grid.x).abs() < 0.02);
            assert!((actual_right - expected_right).abs() < 0.02);
        });
    }
}
