use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::{DynChildren, DynChildrenHandle, Rect},
        errors::Result,
        layout::StyleExt,
        lib::taffy::{Dimension, Display},
        prelude::*,
        testing::with_build_context,
        var::StateCell,
    },
    table::{
        Table, TableBlockSizing, TableBody, TableCell, TableCellProps, TableRow, TableRowState,
    },
    theme::Theme,
};

#[path = "support/frames.rs"]
mod frames;

fn pixel_height(height: f32) -> TableBlockSizing {
    TableBlockSizing::new(Some(px(height).into()), auto(), auto()).unwrap()
}

fn percentage_box(
    host: &DynChildrenHandle,
    height: Dimension,
    inner_height: Dimension,
) -> Result<()> {
    host.push_with::<DynChildren, _>(move |outer, _| {
        outer
            .automation_id("percent")
            .display(Display::Block)
            .width(px(36.0))
            .height(height);
        outer
            .handle()
            .push_with::<DynChildren, _>(move |inner, _| {
                inner
                    .automation_id("nested")
                    .display(Display::Block)
                    .height(inner_height);
                inner
                    .handle()
                    .push_with::<Rect, _>(|leaf, _| {
                        leaf.width(px(36.0)).height(px(10.0));
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
        Ok(())
    })
    .map_err(anyhow::Error::from)?;
    Ok(())
}

fn populate(
    table: &Table,
    theme: &Theme,
    row_height: StateCell<TableBlockSizing>,
    cell_height: StateCell<TableBlockSizing>,
    height: Dimension,
    inner_height: Dimension,
    sibling_height: f32,
) {
    let theme = theme.clone();
    table
        .handle()
        .push_with::<TableBody, _>(move |section, ctx| {
            section.configure(ctx, &theme)?;
            section
                .handle()
                .push_with::<TableRow, _>(move |row, ctx| {
                    row.configure(ctx, &theme, &TableRowState::default())?;
                    row.set_block_sizing(ctx, &row_height)?;
                    let t = theme.clone();
                    row.handle()
                        .push_with::<TableCell, _>(move |cell, ctx| {
                            cell.configure(ctx, &t, TableCellProps::default())?;
                            cell.set_block_sizing(ctx, &cell_height)?;
                            cell.automation_id("cell");
                            percentage_box(&cell.handle(), height, inner_height)
                        })
                        .map_err(anyhow::Error::from)?;
                    row.handle()
                        .push_with::<TableCell, _>(move |cell, ctx| {
                            cell.configure(ctx, &theme, TableCellProps::default())?;
                            cell.handle()
                                .push_with::<Rect, _>(move |leaf, _| {
                                    leaf.width(px(20.0)).height(px(sibling_height));
                                    Ok(())
                                })
                                .map_err(anyhow::Error::from)?;
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
            Ok(())
        })
        .unwrap();
}

#[test]
fn percentage_block_size_uses_the_final_cell_only_for_eligible_declarations() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        let natural = TableBlockSizing::default();
        let table_size = StateCell::new(natural);
        let row_size = StateCell::new(natural);
        let cell_size = StateCell::new(natural);
        table.set_block_sizing(ctx, &table_size).unwrap();
        populate(
            &table,
            &theme,
            row_size.clone(),
            cell_size.clone(),
            pct(50.0).into(),
            pct(100.0).into(),
            80.0,
        );
        let percent = TableBlockSizing::new(Some(pct(50.0).into()), auto(), auto()).unwrap();
        let min_only = TableBlockSizing::new(None, px(80.0).into(), auto()).unwrap();
        let mut retained = None;
        // A sibling, an authored row height and a grid minimum may stretch the used cell.
        // Only the grid's own height or a pixel height on this cell supplies the percentage basis.
        for (grid, row, cell, cell_box, child_box, child_top) in [
            (natural, natural, natural, 96.0, 10.0, 43.0),
            (natural, pixel_height(128.0), natural, 128.0, 10.0, 59.0),
            (natural, natural, percent, 96.0, 10.0, 43.0),
            (min_only, natural, natural, 96.0, 10.0, 43.0),
            (natural, natural, pixel_height(30.0), 96.0, 40.0, 28.0),
            (pixel_height(120.0), natural, natural, 120.0, 52.0, 34.0),
            (percent, natural, natural, 96.0, 40.0, 28.0),
            (natural, natural, natural, 96.0, 10.0, 43.0),
        ] {
            table_size.set(grid);
            row_size.set(row);
            cell_size.set(cell);
            let frame = frames::idle(table.as_mut(), ctx, (320.0, 220.0)).unwrap();
            let cell = frame.unique_node_by_automation_id("cell").unwrap();
            let child = frame.unique_node_by_automation_id("percent").unwrap();
            let nested = frame.unique_node_by_automation_id("nested").unwrap();
            assert_eq!(cell.bounds.height, cell_box);
            assert_eq!(child.bounds.height, child_box);
            assert_eq!(nested.bounds.height, child_box);
            assert_eq!(child.bounds.y - cell.bounds.y, child_top);
            assert_eq!(
                *retained.get_or_insert((cell.id, child.id, nested.id)),
                (cell.id, child.id, nested.id)
            );
        }
    });
}

#[test]
fn overflowing_percentage_child_stays_start_aligned_and_does_not_inflate_the_table() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        let grid = StateCell::new(pixel_height(80.0));
        table.set_block_sizing(ctx, &grid).unwrap();
        populate(
            &table,
            &theme,
            StateCell::default(),
            StateCell::default(),
            pct(150.0).into(),
            pct(100.0).into(),
            24.0,
        );
        for (height, cell_box, child_box, top) in [
            (pixel_height(80.0), 80.0, 96.0, 8.0),
            (TableBlockSizing::default(), 40.0, 10.0, 15.0),
            (pixel_height(80.0), 80.0, 96.0, 8.0),
        ] {
            grid.set(height);
            let frame = frames::idle(table.as_mut(), ctx, (320.0, 220.0)).unwrap();
            let cell = frame.unique_node_by_automation_id("cell").unwrap();
            let child = frame.unique_node_by_automation_id("percent").unwrap();
            assert_eq!(cell.bounds.height, cell_box);
            assert_eq!(child.bounds.height, child_box);
            assert_eq!(child.bounds.y - cell.bounds.y, top);
        }
    });
}
