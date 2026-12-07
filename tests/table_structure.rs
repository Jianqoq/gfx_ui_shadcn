use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::{DynChildrenHandle, Text},
        errors::Result,
        layout::StyleExt,
        semantics::{AutomationNodeId, TableCellPosition},
        testing::with_build_context,
        var::StateCell,
    },
    layout_direction::LayoutDirection,
    table::{
        Table, TableBody, TableCell, TableCellProps, TableFooter, TableHead, TableHeadScope,
        TableHeader, TableRow, TableRowState,
    },
    theme::Theme,
};

#[path = "support/frames.rs"]
mod frames;

fn row(
    children: &DynChildrenHandle,
    theme: &Theme,
    id: &'static str,
    visible: StateCell<bool>,
    cells: impl FnOnce(DynChildrenHandle) -> Result<()> + 'static,
) -> Result<()> {
    let theme = theme.clone();
    children
        .push_with::<TableRow, _>(move |row, ctx| {
            row.configure(ctx, &theme, &TableRowState::default())?;
            row.automation_id(id).visible(&visible);
            cells(row.handle())
        })
        .map_err(anyhow::Error::from)?;
    Ok(())
}

fn cell(
    children: &DynChildrenHandle,
    theme: &Theme,
    text: &'static str,
    col_span: usize,
    visible: StateCell<bool>,
) -> Result<()> {
    let theme = theme.clone();
    children
        .push_with::<TableCell, _>(move |cell, ctx| {
            cell.configure(
                ctx,
                &theme,
                TableCellProps {
                    col_span,
                    ..Default::default()
                },
            )?;
            cell.automation_id(text).visible(&visible);
            contents(&cell.handle(), text)
        })
        .map_err(anyhow::Error::from)?;
    Ok(())
}

fn heading(
    children: &DynChildrenHandle,
    theme: &Theme,
    text: &'static str,
    col_span: usize,
    row_span: usize,
    scope: TableHeadScope,
) -> Result<()> {
    let theme = theme.clone();
    children
        .push_with::<TableHead, _>(move |head, ctx| {
            head.configure(
                ctx,
                &theme,
                TableCellProps {
                    col_span,
                    ..Default::default()
                },
            )?;
            head.set_row_span(row_span);
            head.set_scope(ctx, scope)?;
            head.automation_id(text);
            contents(&head.handle(), text)
        })
        .map_err(anyhow::Error::from)?;
    Ok(())
}

fn contents(children: &DynChildrenHandle, text: &'static str) -> Result<()> {
    children
        .push_with::<Text, _>(move |node, _| {
            node.text(text.to_owned());
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    Ok(())
}

#[test]
fn table_semantics_reuse_committed_slots_in_rtl_with_spans_and_visibility_changes() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        table
            .set_grid_direction(ctx, Some(LayoutDirection::Rtl.into()))
            .unwrap();
        table.inner.content.automation_id("quotes");
        let alive = StateCell::new(true);
        let extra = StateCell::new(false);
        let second_row = StateCell::new(true);

        // The footer is authored first and laid out last.
        let t = theme.clone();
        let visible = alive.clone();
        table
            .handle()
            .push_with::<TableFooter, _>(move |group, ctx| {
                group.configure(ctx, &t)?;
                row(&group.handle(), &t, "foot", visible.clone(), {
                    let t = t.clone();
                    move |cells| {
                        heading(&cells, &t, "Totals", 1, 1, TableHeadScope::Row)?;
                        cell(&cells, &t, "Footer", 2, visible)
                    }
                })
            })
            .unwrap();
        let t = theme.clone();
        let visible = alive.clone();
        table
            .handle()
            .push_with::<TableHeader, _>(move |group, ctx| {
                group.configure(ctx, &t)?;
                row(&group.handle(), &t, "head", visible, {
                    let t = t.clone();
                    move |cells| {
                        heading(&cells, &t, "Asset", 1, 1, TableHeadScope::Column)?;
                        heading(&cells, &t, "Quotes", 2, 1, TableHeadScope::Column)
                    }
                })
            })
            .unwrap();
        let extra_source = extra.clone();
        let second_source = second_row.clone();
        table
            .handle()
            .push_with::<TableBody, _>(move |group, ctx| {
                group.configure(ctx, &theme)?;
                row(&group.handle(), &theme, "first", alive.clone(), {
                    let theme = theme.clone();
                    let alive = alive.clone();
                    move |cells| {
                        heading(&cells, &theme, "Fund", 1, 2, TableHeadScope::Row)?;
                        cell(&cells, &theme, "100", 1, alive.clone())?;
                        cell(&cells, &theme, "999", 1, extra_source)?;
                        cell(&cells, &theme, "101", 1, alive)
                    }
                })?;
                row(&group.handle(), &theme, "second", second_source, {
                    let theme = theme.clone();
                    move |cells| cell(&cells, &theme, "200", 2, alive)
                })
            })
            .unwrap();

        let mut retained = None;
        for (extra_visible, second_visible, rows, columns) in [
            (false, true, 4, 3),
            (true, true, 4, 4),
            (false, false, 3, 3),
            (false, true, 4, 3),
        ] {
            extra.set(extra_visible);
            second_row.set(second_visible);
            let snapshot = frames::idle(table.as_mut(), ctx, (480.0, 220.0)).unwrap();
            let node = |name: &str| -> AutomationNodeId {
                snapshot.unique_node_by_automation_id(name).unwrap().id
            };
            let owner = node("quotes");
            let layout = snapshot.table(owner).unwrap();
            assert_eq!((layout.row_count(), layout.column_count()), (rows, columns));
            assert_eq!(snapshot.table_row_index(node("head")), Some(0));
            assert_eq!(snapshot.table_row_index(node("foot")), Some(rows - 1));
            let (table, fund) = snapshot.table_cell(node("Fund")).unwrap();
            assert_eq!(table, owner);
            assert_eq!(fund.position.row_span, if second_visible { 2 } else { 1 });
            assert_eq!(layout.row_headers(1).collect::<Vec<_>>(), [fund.id]);
            assert_eq!(
                layout.row_headers(rows - 1).collect::<Vec<_>>(),
                [node("Totals")]
            );
            assert_eq!(
                layout.column_headers(1).collect::<Vec<_>>(),
                [node("Quotes")]
            );
            assert_eq!(
                layout.column_headers(2).collect::<Vec<_>>(),
                [node("Quotes")]
            );
            assert!(layout.column_headers(3).next().is_none());
            if let Some(ids) = retained {
                assert_eq!(ids, (owner, fund.id, node("101"), node("Footer")));
            } else {
                retained = Some((owner, fund.id, node("101"), node("Footer")));
            }
            assert_eq!(layout.cell_at(1, 0).unwrap().id, fund.id);
            assert_eq!(layout.cell_at(1, 1).unwrap().id, node("100"));
            assert_eq!(layout.cell_at(1, columns - 1).unwrap().id, node("101"));
            if extra_visible {
                assert_eq!(layout.cell_at(1, 2).unwrap().id, node("999"));
            } else {
                assert!(snapshot.unique_node_by_automation_id("999").is_none());
            }
            if second_visible {
                let wide = layout.cell_at(2, 1).unwrap();
                assert_eq!(layout.cell_at(2, 0).unwrap().id, fund.id);
                assert_eq!(layout.cell_at(2, 2).unwrap().id, wide.id);
                assert_eq!(wide.id, node("200"));
                assert_eq!(
                    wide.position,
                    TableCellPosition {
                        row: 2,
                        column: 1,
                        row_span: 1,
                        column_span: 2,
                    }
                );
            } else {
                assert!(snapshot.unique_node_by_automation_id("200").is_none());
            }
        }
    });
}

#[test]
fn an_empty_table_has_zero_rows_and_columns() {
    with_build_context(|ctx| {
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &Theme::default()).unwrap();
        table.inner.content.automation_id("empty-table");
        let snapshot = frames::idle(table.as_mut(), ctx, (240.0, 160.0)).unwrap();
        let id = snapshot
            .unique_node_by_automation_id("empty-table")
            .unwrap()
            .id;
        let layout = snapshot.table(id).unwrap();
        assert_eq!((layout.row_count(), layout.column_count()), (0, 0));
        assert!(layout.cell_at(0, 0).is_none());
    });
}
