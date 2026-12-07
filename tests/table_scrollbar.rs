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

fn add_measured_row(table: &mut Table, theme: Theme) {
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
}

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
        add_measured_row(&mut table, theme);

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

#[test]
fn vertical_gutter_can_require_horizontal_overflow_and_both_can_disappear_after_resize() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        let sizing = |minimum| {
            TableInlineSizing::new(
                None,
                LengthPercentageAuto::length(minimum),
                LengthPercentageAuto::auto(),
            )
            .unwrap()
        };
        let inline = StateCell::new(sizing(0.0));
        let height = StateCell::new(Dimension::length(20.0));
        let mode = StateCell::new(TableScrollbarMode::Classic);
        table
            .width(px(180.0))
            .height(&height)
            .automation_id("viewport");
        table.inner.content.automation_id("table");
        table.set_inline_sizing(ctx, &inline).unwrap();
        table.set_scrollbar_mode(ctx, &mode).unwrap();
        add_measured_row(&mut table, theme);

        let mut identity = None;
        // With both gutters present, 40px leaves only 25px of client height.
        // Rechecking that geometry alone would keep both gutters after growth.
        for (pixels, minimum, scrollbars, expected_width) in [
            (20.0, 0.0, TableScrollbarMode::Classic, 165.0),
            (20.0, 172.0, TableScrollbarMode::Classic, 172.0),
            (40.0, 172.0, TableScrollbarMode::Classic, 180.0),
            (20.0, 172.0, TableScrollbarMode::Classic, 172.0),
            (20.0, 172.0, TableScrollbarMode::Hidden, 180.0),
            (20.0, 172.0, TableScrollbarMode::Classic, 172.0),
        ] {
            height.set(Dimension::length(pixels));
            inline.set(sizing(minimum));
            mode.set(scrollbars);
            let snapshot = frames::idle(&mut *table, ctx, (600.0, 160.0)).unwrap();
            let node = |id| snapshot.unique_node_by_automation_id(id).unwrap();
            let viewport = node("viewport");
            let grid = node("table");
            let cell = node("cell");
            let ids = [viewport.id, grid.id, cell.id];
            assert_eq!(*identity.get_or_insert(ids), ids);
            assert_eq!(viewport.bounds.height, pixels);
            assert_eq!(grid.bounds.height, 36.0);
            assert_eq!(
                grid.bounds.width, expected_width,
                "height {pixels}, minimum {minimum}, mode {scrollbars:?}"
            );
        }
    });
}
