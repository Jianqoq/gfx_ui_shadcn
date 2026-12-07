use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::{Rect, Text},
        layout::StyleExt,
        lib::taffy::LengthPercentageAuto,
        prelude::*,
        testing::with_build_context,
        text::TextWrap,
        var::StateCell,
    },
    layout_direction::LayoutDirection,
    table::{
        Table, TableCell, TableCellProps, TableColumn, TableColumnGroup, TableColumnVisibility,
        TableInlineSizing, TableRow, TableRowState, TableScrollbarMode,
    },
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};

#[path = "support/frames.rs"]
mod frames;

#[test]
fn collapsing_columns_reflows_at_the_used_width_and_keeps_rows_and_logical_slots() {
    use TableColumnVisibility::{Collapse, Inherit, Visible};
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        ctx.default_font = FONT_FAMILY;
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        // Keep the client width constant while checking the column allocator.
        let scrollbars = StateCell::new(TableScrollbarMode::Hidden);
        table.set_scrollbar_mode(ctx, &scrollbars).unwrap();
        table.width(px(300.0));
        table.inner.content.automation_id("table");
        let direction = StateCell::new(LayoutDirection::Ltr);
        table
            .set_grid_direction(ctx, Some((&direction).into()))
            .unwrap();

        let group_visibility = StateCell::new(Inherit);
        let middle_visibility = StateCell::new(Inherit);
        let group_source = group_visibility.clone();
        let middle_source = middle_visibility.clone();
        let columns_theme = theme.clone();
        table
            .handle()
            .push_with::<TableColumnGroup, _>(move |group, ctx| {
                group.configure(ctx, &columns_theme)?;
                group.set_column_visibility(ctx, &group_source)?;
                for (index, width) in [70.0, 90.0, 140.0].into_iter().enumerate() {
                    let source = middle_source.clone();
                    let theme = columns_theme.clone();
                    group
                        .handle()
                        .push_with::<TableColumn, _>(move |column, ctx| {
                            column.configure(ctx, &theme)?;
                            column.set_inline_sizing(
                                ctx,
                                TableInlineSizing::new(
                                    Some(LengthPercentageAuto::length(width)),
                                    auto(),
                                    auto(),
                                )?,
                            )?;
                            if index == 1 {
                                column.set_column_visibility(ctx, &source)?;
                            }
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            })
            .unwrap();

        for (row_id, cells) in [
            ("plain", &[("first", 1), ("middle", 1), ("last", 1)][..]),
            ("wrapped", &[("spanning", 2), ("tail", 1)][..]),
        ] {
            let theme = theme.clone();
            let cells = cells.to_vec();
            table
                .handle()
                .push_with::<TableRow, _>(move |row, ctx| {
                    row.configure(ctx, &theme, &TableRowState::default())?;
                    row.automation_id(row_id);
                    for (label, col_span) in cells {
                        let theme = theme.clone();
                        row.handle()
                            .push_with::<TableCell, _>(move |cell, ctx| {
                                cell.configure(
                                    ctx,
                                    &theme,
                                    TableCellProps {
                                        col_span,
                                        ..Default::default()
                                    },
                                )?;
                                cell.automation_id(label);
                                if col_span == 2 {
                                    cell.set_content_wrapping(ctx, true)?;
                                    cell.handle()
                                        .push_with::<Text, _>(|text, _| {
                                            text.automation_id("paragraph")
                                                .text("Short report has ordinary words".to_owned())
                                                .wrap(TextWrap::Word);
                                            Ok(())
                                        })
                                        .map_err(anyhow::Error::from)?;
                                } else {
                                    cell.handle()
                                        .push_with::<Rect, _>(|leaf, _| {
                                            leaf.width(px(20.0)).height(px(20.0));
                                            Ok(())
                                        })
                                        .map_err(anyhow::Error::from)?;
                                }
                                Ok(())
                            })
                            .map_err(anyhow::Error::from)?;
                    }
                    Ok(())
                })
                .unwrap();
        }

        let viewport = (320.0, 260.0);
        let initial = frames::idle(table.as_mut(), ctx, viewport).unwrap();
        let original = |id| initial.unique_node_by_automation_id(id).unwrap();
        let widths = ["first", "middle", "last"].map(|id| original(id).bounds.width);
        assert_eq!(original("table").bounds.width, 300.0);
        let middle = original("middle");
        let original_slot = initial.table_cell(middle.id).unwrap().1.position;
        let original_row_height = original("wrapped").bounds.height;
        let initial_text_height = original("paragraph").bounds.height;
        let states = [
            (
                "collapsed",
                Inherit,
                Collapse,
                LayoutDirection::Ltr,
                [true, false, true],
            ),
            (
                "rtl",
                Inherit,
                Collapse,
                LayoutDirection::Rtl,
                [true, false, true],
            ),
            (
                "override",
                Collapse,
                Visible,
                LayoutDirection::Rtl,
                [false, true, false],
            ),
            ("all", Collapse, Inherit, LayoutDirection::Ltr, [false; 3]),
            (
                "restored",
                Visible,
                Inherit,
                LayoutDirection::Ltr,
                [true; 3],
            ),
        ];
        for (name, group, child, flow, tracks) in states {
            group_visibility.set(group);
            middle_visibility.set(child);
            direction.set(flow);
            let frame = frames::idle(table.as_mut(), ctx, viewport).unwrap();
            let find = |id| frame.unique_node_by_automation_id(id).unwrap();
            let grid = find("table");
            let expected: [f32; 3] =
                std::array::from_fn(|i| if tracks[i] { widths[i] } else { 0.0 });
            let grid_width: f32 = expected.iter().sum();
            assert!(
                (grid.bounds.width - grid_width).abs() < 0.03,
                "{name} {:?}",
                grid.bounds
            );
            let mut edge = if flow == LayoutDirection::Rtl {
                grid_width
            } else {
                0.0
            };
            for (id, width) in ["first", "middle", "last"].into_iter().zip(expected) {
                let cell = find(id);
                assert_eq!(cell.id, original(id).id);
                let right_to_left = flow == LayoutDirection::Rtl;
                let left = if right_to_left { edge - width } else { edge };
                assert!(
                    (cell.bounds.x - grid.bounds.x - left).abs() < 0.03
                        && (cell.bounds.width - width).abs() < 0.03,
                    "{name} {id} {:?} expected {left}, {width}",
                    cell.bounds
                );
                edge += if right_to_left { -width } else { width };
            }
            assert_eq!(
                frame.table_cell(middle.id).unwrap().1.position,
                original_slot
            );
            assert!(
                (find("wrapped").bounds.height - original_row_height).abs() < 0.03,
                "{name} must retain intrinsic row height"
            );
            if name == "collapsed" {
                let paragraph = find("paragraph").bounds;
                let span = find("spanning").bounds;
                assert!(
                    paragraph.height > initial_text_height,
                    "spanning text needs to wrap at the narrower width"
                );
                let inset = paragraph.y - span.y;
                assert!(
                    (inset - 8.0).abs() <= 0.5,
                    "overflowing lines should start at the cell's top inset, got {inset}"
                );

                // Chromium reserves a vertical gutter for the wrapped text that
                // extends below the retained row height, even in an auto-height port.
                scrollbars.set(TableScrollbarMode::Classic);
                let classic = frames::idle(table.as_mut(), ctx, viewport).unwrap();
                let classic_grid = classic.unique_node_by_automation_id("table").unwrap();
                assert_eq!(classic_grid.id, grid.id);
                assert!((classic_grid.bounds.width - 199.21875).abs() < 0.03);
                scrollbars.set(TableScrollbarMode::Hidden);
            }
        }
    });
}
