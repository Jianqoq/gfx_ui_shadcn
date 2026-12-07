use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::{DynChildren, Rect},
        layout::StyleExt,
        lib::taffy::{Dimension, Display, LengthPercentageAuto},
        prelude::*,
        testing::with_build_context,
        var::StateCell,
    },
    layout_direction::LayoutDirection,
    table::{
        Table, TableBody, TableCell, TableCellProps, TableInlineSizing, TableRow, TableRowState,
    },
    theme::Theme,
};

#[path = "support/frames.rs"]
mod frames;

#[test]
fn percentage_inline_children_resolve_against_the_used_cell_after_column_sizing() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        table.width(px(340.0));
        table.inner.content.automation_id("grid");
        let width = StateCell::new(TableInlineSizing::default());
        table.set_inline_sizing(ctx, &width).unwrap();
        let inline = StateCell::new(Dimension::percent(0.5));
        let min = StateCell::new(LengthPercentageAuto::auto());
        let max = StateCell::new(LengthPercentageAuto::auto());
        let nested = StateCell::new(Dimension::auto());
        let extra = StateCell::new(false);
        let direction = StateCell::new(LayoutDirection::Ltr);
        table
            .set_grid_direction(ctx, Some((&direction).into()))
            .unwrap();
        let child_width = inline.clone();
        let child_min = min.clone();
        let child_max = max.clone();
        let child_direction = direction.clone();
        let nested_width = nested.clone();
        let extra_visible = extra.clone();

        table
            .handle()
            .push_with::<TableBody, _>(move |body, ctx| {
                body.configure(ctx, &theme)?;
                body.handle()
                    .push_with::<TableRow, _>(move |row, ctx| {
                        row.configure(ctx, &theme, &TableRowState::default())?;
                        let t = theme.clone();
                        row.handle()
                            .push_with::<TableCell, _>(move |cell, ctx| {
                                cell.configure(ctx, &t, TableCellProps::default())?;
                                cell.automation_id("cell");
                                cell.handle()
                                    .push_with::<DynChildren, _>(move |box_view, _| {
                                        box_view
                                            .automation_id("content")
                                            .display(Display::Block)
                                            .layout_direction(&child_direction)
                                            .width(&child_width)
                                            .min_width(&child_min)
                                            .max_width(&child_max);
                                        box_view
                                            .handle()
                                            .push_with::<DynChildren, _>(move |inner, _| {
                                                inner
                                                    .automation_id("nested")
                                                    .display(Display::Block)
                                                    .width(&nested_width);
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
                                cell.handle()
                                    .push_with::<Rect, _>(move |other, _| {
                                        other
                                            .automation_id("extra")
                                            .display(Display::Block)
                                            .width(px(24.0))
                                            .height(px(14.0))
                                            .visible(&extra_visible);
                                        Ok(())
                                    })
                                    .map_err(anyhow::Error::from)?;
                                Ok(())
                            })
                            .map_err(anyhow::Error::from)?;
                        row.handle()
                            .push_with::<TableCell, _>(move |cell, ctx| {
                                cell.configure(ctx, &theme, TableCellProps::default())?;
                                cell.handle()
                                    .push_with::<Rect, _>(|leaf, _| {
                                        leaf.width(px(20.0)).height(px(20.0));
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

        let auto_width = Some(LengthPercentageAuto::auto());
        let fixed_width = Some(LengthPercentageAuto::length(160.0));
        let auto = LengthPercentageAuto::auto();
        let half = Dimension::percent(0.5);
        let mut identities = None;
        // The installed Table yields these fractional dimensions in both Nova and Vega.
        // The native tree may round edges to the device pixel.
        for (name, grid, declared, minimum, maximum, (grid_width, cell_width, used_width)) in [
            (
                "auto-grid",
                auto_width,
                half,
                auto,
                auto,
                (88.0, 52.0, 18.0),
            ),
            (
                "fixed-grid",
                fixed_width,
                half,
                auto,
                auto,
                (160.0, 94.53125, 39.265625),
            ),
            (
                "full-grid",
                None,
                half,
                auto,
                auto,
                (340.0, 200.90625, 92.453125),
            ),
            (
                "minimum",
                fixed_width,
                Dimension::auto(),
                pct(75.0).into(),
                auto,
                (160.0, 94.53125, 78.53125),
            ),
            (
                "maximum",
                fixed_width,
                Dimension::auto(),
                auto,
                pct(25.0).into(),
                (160.0, 94.53125, 19.625),
            ),
            (
                "overflow",
                fixed_width,
                Dimension::percent(1.5),
                auto,
                auto,
                (160.0, 94.53125, 117.796875),
            ),
            (
                "auto-grid again",
                auto_width,
                half,
                auto,
                auto,
                (88.0, 52.0, 18.0),
            ),
        ] {
            width.set(TableInlineSizing::new(grid, auto, auto).unwrap());
            inline.set(declared);
            min.set(minimum);
            max.set(maximum);
            let frame = frames::idle(table.as_mut(), ctx, (340.0, 200.0)).unwrap();
            let grid = frame.unique_node_by_automation_id("grid").unwrap();
            let cell = frame.unique_node_by_automation_id("cell").unwrap();
            let content = frame.unique_node_by_automation_id("content").unwrap();
            for (actual, expected, part) in [
                (grid.bounds.width, grid_width, "grid"),
                (cell.bounds.width, cell_width, "cell"),
                (content.bounds.width, used_width, "content"),
            ] {
                assert!(
                    (actual - expected).abs() <= 1.0,
                    "{name} {part}: {actual} vs {expected}"
                );
            }
            assert_eq!(
                *identities.get_or_insert((grid.id, cell.id, content.id)),
                (grid.id, cell.id, content.id)
            );
        }

        width.set(TableInlineSizing::new(fixed_width, auto, auto).unwrap());
        inline.set(Dimension::auto());
        nested.set(half);
        extra.set(true);
        direction.set(LayoutDirection::Rtl);
        let frame = frames::idle(table.as_mut(), ctx, (340.0, 200.0)).unwrap();
        let cell = frame.unique_node_by_automation_id("cell").unwrap();
        let content = frame.unique_node_by_automation_id("content").unwrap();
        let inner = frame.unique_node_by_automation_id("nested").unwrap();
        let second = frame.unique_node_by_automation_id("extra").unwrap();
        let cell_end = cell.bounds.x + cell.bounds.width - 8.0;
        assert!((content.bounds.width - 78.53125).abs() <= 1.0);
        assert!((inner.bounds.width - 39.265625).abs() <= 1.0);
        assert!((inner.bounds.x + inner.bounds.width - cell_end).abs() <= 1.0);
        assert!((second.bounds.x + second.bounds.width - cell_end).abs() <= 1.0);
        assert_eq!(second.bounds.y, content.bounds.y + content.bounds.height);
        assert_eq!(identities.unwrap().2, content.id);
    });
}
