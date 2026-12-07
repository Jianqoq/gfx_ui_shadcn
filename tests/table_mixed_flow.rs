use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget, elements::Rect, layout::StyleExt, lib::taffy::Display, prelude::*,
        testing::with_build_context, var::StateCell,
    },
    table::{Table, TableBody, TableCell, TableCellProps, TableRow, TableRowState},
    theme::Theme,
};

#[path = "support/frames.rs"]
mod frames;

#[test]
fn mixed_cells_reflow_around_live_block_visibility_without_replacing_items() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        table.width(px(160.0));
        let visible = StateCell::new(true);
        let show_block = visible.clone();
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
                                for (name, width, display) in [
                                    ("first", 31.0, Display::Flex),
                                    ("block", 90.0, Display::Block),
                                    ("last", 48.0, Display::Flex),
                                ] {
                                    let show_block = show_block.clone();
                                    cell.handle()
                                        .push_with::<Rect, _>(move |item, _| {
                                            item.automation_id(name)
                                                .width(px(width))
                                                .height(px(20.0))
                                                .display(display);
                                            if display == Display::Block {
                                                item.visible(&show_block);
                                            }
                                            Ok(())
                                        })
                                        .map_err(anyhow::Error::from)?;
                                }
                                Ok(())
                            })
                            .map_err(anyhow::Error::from)?;
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            })
            .unwrap();

        let mut identities = None;
        for shown in [true, false, true] {
            visible.set(shown);
            let snapshot = frames::idle(&mut *table, ctx, (240.0, 160.0)).unwrap();
            let node = |id| snapshot.unique_node_by_automation_id(id).unwrap();
            let cell = node("cell");
            let first = node("first");
            let last = node("last");
            let ids = [cell.id, first.id, last.id];
            assert_eq!(*identities.get_or_insert(ids), ids);
            if shown {
                let block = node("block");
                assert_eq!(block.bounds.y, first.bounds.y + 20.0);
                assert_eq!(last.bounds.y, block.bounds.y + 20.0);
                assert_eq!(last.bounds.x, first.bounds.x);
                assert_eq!(cell.bounds.height, 76.0);
            } else {
                assert_eq!(last.bounds.y, first.bounds.y);
                assert_eq!(last.bounds.x, first.bounds.x + 31.0);
                assert_eq!(cell.bounds.height, 36.0);
            }
        }
    });
}
