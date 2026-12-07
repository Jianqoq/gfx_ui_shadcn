use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget, elements::Rect, layout::StyleExt, lib::taffy::LengthPercentageAuto,
        prelude::*, testing::with_build_context, var::StateCell,
    },
    layout_direction::LayoutDirection,
    table::{
        Table, TableCell, TableCellProps, TableColumn, TableColumnGroup, TableInlineSizing,
        TableRow, TableRowState,
    },
    theme::Theme,
};

#[path = "support/frames.rs"]
mod frames;

fn sized(width: LengthPercentageAuto) -> TableInlineSizing {
    TableInlineSizing::new(Some(width), auto(), auto()).unwrap()
}

#[test]
fn declared_tracks_contribute_to_empty_table_size_without_creating_cells() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        table.inner.content.automation_id("grid");
        table
            .set_inline_sizing(ctx, sized(LengthPercentageAuto::auto()))
            .unwrap();
        table
            .handle()
            .push_with::<TableColumn, _>(move |column, ctx| {
                column.configure(ctx, &theme)?;
                column.set_span(2);
                column.set_inline_sizing(ctx, sized(LengthPercentageAuto::length(80.0)))
            })
            .unwrap();

        let frame = frames::idle(table.as_mut(), ctx, (320.0, 160.0)).unwrap();
        let grid = frame.unique_node_by_automation_id("grid").unwrap();
        assert_eq!(grid.bounds.width, 160.0);
        let layout = frame.table(grid.id).unwrap();
        assert_eq!((layout.row_count(), layout.column_count()), (0, 2));
        assert!(layout.cell_at(0, 0).is_none());
    });
}

#[test]
fn declared_columns_bind_to_logical_tracks_and_retire_without_remounting_cells() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        table.width(px(280.0));
        table.inner.content.automation_id("grid");
        let grid_direction = StateCell::new(LayoutDirection::Ltr);
        table
            .set_grid_direction(ctx, Some((&grid_direction).into()))
            .unwrap();

        let pixels = sized(LengthPercentageAuto::length(120.0));
        let width = StateCell::new(pixels);
        let width_binding = width.clone();
        let show_column = StateCell::new(true);
        let column_visibility = show_column.clone();
        let track_theme = theme.clone();
        let host = table.handle();
        let (group, _) = host
            .push_with::<TableColumnGroup, _>(move |group, ctx| {
                group.configure(ctx, &track_theme)?;
                group.automation_id("group");
                group.set_span(20);
                group.set_inline_sizing(ctx, sized(LengthPercentageAuto::length(70.0)))?;
                let explicit_theme = track_theme.clone();
                group
                    .handle()
                    .push_with::<TableColumn, _>(move |column, ctx| {
                        column.configure(ctx, &explicit_theme)?;
                        column.automation_id("column").visible(&column_visibility);
                        column.set_inline_sizing(ctx, &width_binding)
                    })
                    .map_err(anyhow::Error::from)?;
                group
                    .handle()
                    .push_with::<TableColumn, _>(move |column, ctx| {
                        column.configure(ctx, &track_theme)
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            })
            .unwrap();

        host.push_with::<TableRow, _>(move |row, ctx| {
            row.configure(ctx, &theme, &TableRowState::default())?;
            for label in ["first", "second", "third"] {
                let theme = theme.clone();
                row.handle()
                    .push_with::<TableCell, _>(move |cell, ctx| {
                        cell.configure(ctx, &theme, TableCellProps::default())?;
                        cell.automation_id(label);
                        cell.handle()
                            .push_with::<Rect, _>(|leaf, _| {
                                leaf.width(px(20.0)).height(px(20.0));
                                Ok(())
                            })
                            .map_err(anyhow::Error::from)?;
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
            }
            Ok(())
        })
        .unwrap();

        let mut identities = None;
        let mut check = |table: &mut Table, ctx: &mut _, state, expected: [(f32, f32); 3]| {
            let frame = frames::idle(table, ctx, (320.0, 160.0)).unwrap();
            let find = |id| frame.unique_node_by_automation_id(id).unwrap();
            let grid = find("grid");
            assert!(frame.unique_node_by_automation_id("group").is_none());
            assert!(frame.unique_node_by_automation_id("column").is_none());
            let cells = ["first", "second", "third"].map(find);
            assert_eq!(
                *identities.get_or_insert(cells.map(|cell| cell.id)),
                cells.map(|cell| cell.id)
            );
            for (cell, (left, width)) in cells.into_iter().zip(expected) {
                let actual = (cell.bounds.x - grid.bounds.x, cell.bounds.width);
                assert!(
                    (actual.0 - left).abs() < 0.03 && (actual.1 - width).abs() < 0.03,
                    "{state} {:?}: {actual:?}, expected ({left}, {width})",
                    cell.automation_id
                );
            }
        };

        check(
            table.as_mut(),
            ctx,
            "pixel",
            [(0.0, 120.0), (120.0, 70.0), (190.0, 90.0)],
        );
        width.set(sized(LengthPercentageAuto::percent(0.4)));
        grid_direction.set(LayoutDirection::Rtl);
        check(
            table.as_mut(),
            ctx,
            "rtl",
            [(168.0, 112.0), (98.0, 70.0), (0.0, 98.0)],
        );
        show_column.set(false);
        check(
            table.as_mut(),
            ctx,
            "hidden",
            [(210.0, 70.0), (105.0, 105.0), (0.0, 105.0)],
        );
        host.remove(group).unwrap();
        show_column.set(true);
        width.set(pixels);
        check(
            table.as_mut(),
            ctx,
            "removed",
            [(186.667, 93.333), (93.333, 93.333), (0.0, 93.333)],
        );
    });
}
