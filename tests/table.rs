use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::{DynChildrenHandle, Rect},
        layout::StyleExt,
        prelude::*,
        semantics::SemanticRole,
        testing::with_build_context,
    },
    table::*,
    theme::Theme,
};
#[path = "support/frames.rs"]
mod frames;
fn rect(host: &DynChildrenHandle, width: f32) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    host.push_with::<Rect, _>(move |r, _| {
        r.width(px(width)).height(px(20.0));
        Ok(())
    })
    .map_err(anyhow::Error::from)?;
    Ok(())
}
fn row(host: &DynChildrenHandle, theme: &Theme, id: &str, widths: &[f32]) {
    let theme = theme.clone();
    let id = id.to_owned();
    let widths = widths.to_vec();
    host.push_with::<TableRow, _>(move |row, ctx| {
        row.configure(ctx, &theme, &TableRowState::default())?;
        row.automation_id(&id);
        for (i, width) in widths.iter().copied().enumerate() {
            let t = theme.clone();
            let id = format!("{id}-cell-{i}");
            row.handle()
                .push_with::<TableCell, _>(move |cell, ctx| {
                    cell.configure(ctx, &t, TableCellProps::default())?;
                    cell.automation_id(id);
                    rect(&cell.handle(), width)
                })
                .map_err(anyhow::Error::from)?;
        }
        Ok(())
    })
    .unwrap();
}
#[test]
fn an_empty_table_has_native_document_semantics_without_invented_rows_or_grid_actions() {
    with_build_context(|ctx| {
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &Theme::default()).unwrap();
        table.width(px(300.0));
        let s = frames::idle(table.as_mut(), ctx, (300.0, 200.0)).unwrap();
        assert_eq!(
            s.nodes
                .iter()
                .filter(|n| n.role == SemanticRole::Table)
                .count(),
            1
        );
        assert!(!s.nodes.iter().any(|n| matches!(
            n.role,
            SemanticRole::Grid | SemanticRole::Row | SemanticRole::Cell
        )));
        assert!(s.nodes.iter().all(|n| !n.focusable && !n.invokable));
    });
}
#[test]
fn columns_share_all_rows_and_resize_without_remounting_cells() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        table.width(px(300.0));
        row(&table.handle(), &theme, "first", &[40.0, 80.0]);
        row(&table.handle(), &theme, "second", &[100.0, 50.0]);
        let before = frames::idle(table.as_mut(), ctx, (300.0, 400.0)).unwrap();
        let a = before.unique_node_by_automation_id("first-cell-0").unwrap();
        let b = before
            .unique_node_by_automation_id("second-cell-0")
            .unwrap();
        assert_eq!(a.bounds.width, b.bounds.width);
        assert!((a.bounds.width - 300.0 * 116.0 / 212.0).abs() < 0.01);
        let id = a.id;
        table.width(px(600.0));
        let after = frames::idle(table.as_mut(), ctx, (600.0, 400.0)).unwrap();
        let a = after.unique_node_by_automation_id("first-cell-0").unwrap();
        assert_eq!(a.id, id);
        assert!((a.bounds.width - 600.0 * 116.0 / 212.0).abs() < 0.01);
    });
}
#[test]
fn invalid_window_reconfiguration_is_rejected_before_retiring_the_table() {
    let mut table = with_build_context(|ctx| {
        let mut t = Table::build(ctx).unwrap();
        t.configure(ctx, &Theme::default()).unwrap();
        t
    });
    with_build_context(|ctx| {
        assert!(table.configure(ctx, &Theme::default()).is_err());
    });
}
#[test]
fn source_colspan_clamps_zero_to_one_and_does_not_create_a_giant_range() {
    with_build_context(|ctx| {
        let mut cell = TableCell::build(ctx).unwrap();
        cell.configure(
            ctx,
            &Theme::default(),
            TableCellProps {
                col_span: 0,
                ..Default::default()
            },
        )
        .unwrap();
        rect(&cell.handle(), 20.0).unwrap();
        frames::idle(cell.as_mut(), ctx, (400.0, 200.0)).unwrap();
        assert!(cell.get_base().get_size().0.is_finite());
    });
}

#[test]
fn hiding_a_wide_row_releases_its_column_constraint_without_remounting_survivors() {
    with_build_context(|ctx| {
        use gfx_ui_shadcn::gfx_ui::var::StateCell;
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        table.width(px(400.0));
        let shown = StateCell::new(true);
        let visible = shown.clone();
        let t = theme.clone();
        table
            .handle()
            .push_with::<TableRow, _>(move |first, ctx| {
                first.configure(ctx, &t, &TableRowState::default())?;
                first.visible(&visible);
                for width in [200.0, 20.0] {
                    let t = t.clone();
                    first
                        .handle()
                        .push_with::<TableCell, _>(move |cell, ctx| {
                            cell.configure(ctx, &t, TableCellProps::default())?;
                            rect(&cell.handle(), width)
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            })
            .unwrap();
        row(&table.handle(), &theme, "survivor", &[20.0, 20.0]);
        let first = frames::idle(table.as_mut(), ctx, (400.0, 400.0)).unwrap();
        let id = first
            .unique_node_by_automation_id("survivor-cell-0")
            .unwrap()
            .id;
        shown.set(false);
        let hidden = frames::idle(table.as_mut(), ctx, (400.0, 400.0)).unwrap();
        let survivor = hidden
            .unique_node_by_automation_id("survivor-cell-0")
            .unwrap();
        assert_eq!(survivor.id, id);
        assert!(
            (survivor.bounds.width - 200.0).abs() < 0.01,
            "hidden rows must not keep automatic column constraints: {}",
            survivor.bounds.width
        );
        shown.set(true);
        let restored = frames::idle(table.as_mut(), ctx, (400.0, 400.0)).unwrap();
        assert!(
            restored
                .unique_node_by_automation_id("survivor-cell-0")
                .unwrap()
                .bounds
                .width
                > 300.0
        );
    });
}
#[test]
fn multiple_bottom_captions_reserve_independent_space_and_keep_authored_order() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        table.width(px(300.0));
        for id in ["first-caption", "second-caption"] {
            let t = theme.clone();
            table
                .handle()
                .push_with::<TableCaption, _>(move |caption, ctx| {
                    caption.configure(ctx, &t)?;
                    caption.automation_id(id);
                    rect(&caption.handle(), 20.0)
                })
                .unwrap();
        }
        row(&table.handle(), &theme, "row", &[20.0]);
        let snapshot = frames::idle(table.as_mut(), ctx, (300.0, 400.0)).unwrap();
        let first = snapshot
            .unique_node_by_automation_id("first-caption")
            .unwrap();
        let second = snapshot
            .unique_node_by_automation_id("second-caption")
            .unwrap();
        assert_eq!(
            second.bounds.y - first.bounds.y,
            36.0,
            "caption boxes must not overlap"
        );
    });
}
#[test]
fn replacing_selected_sources_retires_the_old_color_binding_without_adding_actions() {
    with_build_context(|ctx| {
        use gfx_ui_shadcn::gfx_ui::animation::VisualTransition;
        let theme = Theme::default();
        theme.motion.set(VisualTransition::Instant);
        let a = TableRowState::default();
        let b = TableRowState::default();
        let mut row = TableRow::build(ctx).unwrap();
        row.configure(ctx, &theme, &a).unwrap();
        row.configure(ctx, &theme, &b).unwrap();
        frames::idle(row.as_mut(), ctx, (300.0, 100.0)).unwrap();
        let redraw = row.get_base().get_redraw_signal();
        redraw.set(false);
        a.selected.set(true);
        assert!(!redraw.get());
        b.selected.set(true);
        assert!(redraw.get());
        let snapshot = frames::idle(row.as_mut(), ctx, (300.0, 100.0)).unwrap();
        assert!(snapshot.nodes.iter().all(|n| !n.focusable && !n.invokable));
    });
}
