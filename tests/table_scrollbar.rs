use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::Rect,
        layout::StyleExt,
        lib::taffy::{Dimension, LengthPercentageAuto},
        prelude::*,
        testing::with_build_context,
        var::StateCell,
    },
    table::{
        Table, TableBody, TableCell, TableCellProps, TableInlineSizing, TableRow, TableRowState,
        TableScrollbarMode,
    },
    theme::Theme,
};

#[path = "support/frames.rs"]
mod frames;

#[test]
fn scrollbar_mode_and_resizing_reserve_only_the_overflowing_gutter_without_remounting() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        let width = StateCell::new(Dimension::length(180.0));
        let mode = StateCell::new(TableScrollbarMode::Classic);
        table.width(&width).automation_id("viewport");
        table.inner.content.automation_id("table");
        table.set_scrollbar_mode(ctx, &mode).unwrap();
        table
            .set_inline_sizing(
                ctx,
                TableInlineSizing::new(
                    None,
                    LengthPercentageAuto::length(420.0),
                    LengthPercentageAuto::auto(),
                )
                .unwrap(),
            )
            .unwrap();
        table
            .handle()
            .push_with::<TableBody, _>(move |body, ctx| {
                body.configure(ctx, &theme)?;
                body.handle()
                    .push_with::<TableRow, _>(move |row, ctx| {
                        row.configure(ctx, &theme, &TableRowState::default())?;
                        row.handle()
                            .push_with::<TableCell, _>(move |cell, ctx| {
                                cell.configure(ctx, &theme, TableCellProps::default())?;
                                cell.automation_id("cell");
                                cell.handle()
                                    .push_with::<Rect, _>(|content, _| {
                                        content.width(px(30.0)).height(px(20.0));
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

        let mut identity = None;
        for (next, pixels, gutter) in [
            (TableScrollbarMode::Classic, 180.0, 15.0),
            (TableScrollbarMode::Hidden, 180.0, 0.0),
            (TableScrollbarMode::Classic, 540.0, 0.0),
            (TableScrollbarMode::Classic, 180.0, 15.0),
        ] {
            mode.set(next);
            width.set(Dimension::length(pixels));
            let snapshot = frames::idle(&mut *table, ctx, (600.0, 160.0)).unwrap();
            let node = |id| snapshot.unique_node_by_automation_id(id).unwrap();
            let viewport = node("viewport");
            let grid = node("table");
            let cell = node("cell");
            let ids = [viewport.id, grid.id, cell.id];
            assert_eq!(*identity.get_or_insert(ids), ids);
            assert_eq!(viewport.bounds.width, pixels);
            assert_eq!(grid.bounds.width, pixels.max(420.0));
            assert_eq!(viewport.bounds.height - grid.bounds.height, gutter);
            assert_eq!(cell.bounds.height, 36.0);
        }
    });
}
