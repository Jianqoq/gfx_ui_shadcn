use gfx_ui_shadcn::{
    checkable::{CheckableEvents, CheckableState},
    checkbox::{Checkbox, CheckboxProps},
    data::DataAttributes,
    gfx_ui::{
        build::Widget,
        elements::{DynChildId, DynChildrenHandle, Rect},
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
fn row(host: &DynChildrenHandle, theme: &Theme, id: &str, widths: &[f32]) -> DynChildId {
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
    .unwrap()
    .0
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
fn a_nested_checkbox_changes_only_the_right_padding_and_releases_it_on_removal() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut cell = TableCell::build(ctx).unwrap();
        cell.configure(ctx, &theme, TableCellProps::default())
            .unwrap();
        let t = theme.clone();
        let wrapper = cell
            .handle()
            .push_with::<gfx_ui_shadcn::gfx_ui::elements::DynChildren, _>(move |wrapper, _| {
                let t = t.clone();
                wrapper
                    .handle()
                    .push_with::<Checkbox, _>(move |checkbox, ctx| {
                        checkbox.configure(
                            ctx,
                            &t,
                            &CheckableState::default(),
                            CheckboxProps {
                                accessible_name: "Select trade",
                                ..Default::default()
                            },
                            CheckableEvents::default(),
                        )
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            })
            .unwrap()
            .0;
        frames::idle(cell.as_mut(), ctx, (300.0, 100.0)).unwrap();
        let padding = ctx.tree.layout(cell.id()).unwrap().padding;
        assert_eq!((padding.left, padding.right), (8.0, 0.0));
        cell.handle().remove(wrapper).unwrap();
        frames::idle(cell.as_mut(), ctx, (300.0, 100.0)).unwrap();
        let padding = ctx.tree.layout(cell.id()).unwrap().padding;
        assert_eq!((padding.left, padding.right), (8.0, 8.0));
    });
}

#[test]
fn table_head_matches_a_hidden_authored_role_and_respects_outer_role_overrides() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut head = TableHead::build(ctx).unwrap();
        head.configure(ctx, &theme, TableCellProps::default())
            .unwrap();
        let handle = head.handle();
        handle
            .push_with::<Rect, _>(|root, _| {
                root.semantic_role(SemanticRole::Checkbox);
                Ok(())
            })
            .unwrap();
        let hidden = handle
            .push_with::<DataAttributes<Rect>, _>(|root, ctx| {
                root.set_source_role(ctx, Some(SemanticRole::Checkbox))?;
                root.visible(false);
                Ok(())
            })
            .unwrap()
            .0;
        handle
            .push_with::<DataAttributes<DataAttributes<Rect>>, _>(|root, ctx| {
                root.root
                    .set_source_role(ctx, Some(SemanticRole::Checkbox))?;
                root.set_source_role(ctx, Some(SemanticRole::Generic))?;
                Ok(())
            })
            .unwrap();
        frames::idle(head.as_mut(), ctx, (300.0, 100.0)).unwrap();
        assert_eq!(ctx.tree.layout(head.id()).unwrap().padding.right, 0.0);
        handle.remove(hidden).unwrap();
        frames::idle(head.as_mut(), ctx, (300.0, 100.0)).unwrap();
        assert_eq!(ctx.tree.layout(head.id()).unwrap().padding.right, 8.0);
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
fn only_the_first_header_and_footer_are_reordered_even_if_empty() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        table.width(px(320.0));
        let host = table.handle();
        macro_rules! section {
            ($kind:ty, $id:literal, $has_row:expr) => {{
                let theme = theme.clone();
                host.push_with::<$kind, _>(move |section, ctx| {
                    section.configure(ctx, &theme)?;
                    section.automation_id($id);
                    if $has_row {
                        row(&section.handle(), &theme, concat!($id, "-row"), &[60.0]);
                    }
                    Ok(())
                })
                .unwrap()
                .0
            }};
        }
        let foot = section!(TableFooter, "first-footer", true);
        row(&host, &theme, "body-start", &[60.0]);
        let head = section!(TableHeader, "empty-header", false);
        row(&host, &theme, "body-middle", &[60.0]);
        section!(TableHeader, "second-header", true);
        section!(TableFooter, "second-footer", true);
        row(&host, &theme, "body-end", &[60.0]);

        let ordered = |snapshot: &gfx_ui_shadcn::gfx_ui::semantics::AutomationSnapshot,
                       names: &[&str]| {
            let ys: Vec<_> = names
                .iter()
                .map(|name| {
                    snapshot
                        .unique_node_by_automation_id(name)
                        .unwrap()
                        .bounds
                        .y
                })
                .collect();
            assert!(
                ys.windows(2).all(|pair| pair[0] < pair[1]),
                "{names:?}: {ys:?}"
            );
        };
        let before = frames::idle(table.as_mut(), ctx, (320.0, 400.0)).unwrap();
        ordered(
            &before,
            &[
                "body-start",
                "body-middle",
                "second-header-row",
                "second-footer-row",
                "body-end",
                "first-footer-row",
            ],
        );
        assert_eq!(
            before
                .unique_node_by_automation_id("empty-header")
                .unwrap()
                .bounds
                .y,
            before
                .unique_node_by_automation_id("body-start")
                .unwrap()
                .bounds
                .y
        );
        let survivor = before
            .unique_node_by_automation_id("second-footer-row")
            .unwrap()
            .id;
        host.remove(head).unwrap();
        host.remove(foot).unwrap();
        let after = frames::idle(table.as_mut(), ctx, (320.0, 400.0)).unwrap();
        ordered(
            &after,
            &[
                "second-header-row",
                "body-start",
                "body-middle",
                "body-end",
                "second-footer-row",
            ],
        );
        assert_eq!(
            after
                .unique_node_by_automation_id("second-footer-row")
                .unwrap()
                .id,
            survivor
        );
    });
}

#[test]
fn a_row_span_reserves_columns_and_reaches_the_end_of_its_last_row() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        table.width(px(320.0));
        let t = theme.clone();
        table
            .handle()
            .push_with::<TableRow, _>(move |first, ctx| {
                first.configure(ctx, &t, &TableRowState::default())?;
                first.automation_id("origin-row");
                for (id, span) in [("spanning-cell", 2), ("inline-cell", 1)] {
                    let t = t.clone();
                    first
                        .handle()
                        .push_with::<TableCell, _>(move |cell, ctx| {
                            cell.configure(ctx, &t, TableCellProps::default())?;
                            cell.set_row_span(span);
                            cell.automation_id(id);
                            rect(&cell.handle(), 60.0)
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            })
            .unwrap();
        let covered_row = row(&table.handle(), &theme, "covered-row", &[60.0]);
        row(&table.handle(), &theme, "next-row", &[60.0, 60.0]);
        let snapshot = frames::idle(table.as_mut(), ctx, (320.0, 400.0)).unwrap();
        let bounds = |id| snapshot.unique_node_by_automation_id(id).unwrap().bounds;
        let span = bounds("spanning-cell");
        let covered = bounds("covered-row-cell-0");
        let end = bounds("next-row");
        assert_eq!(
            covered.x,
            bounds("inline-cell").x,
            "cell must skip the occupied column"
        );
        assert_eq!(span.y + span.height, end.y);
        assert_eq!(span.x, bounds("next-row-cell-0").x);

        let survivor = snapshot
            .unique_node_by_automation_id("next-row-cell-0")
            .unwrap()
            .id;
        table.handle().remove(covered_row).unwrap();
        let updated = frames::idle(table.as_mut(), ctx, (320.0, 400.0)).unwrap();
        let next = updated
            .unique_node_by_automation_id("next-row-cell-0")
            .unwrap();
        let inline = updated.unique_node_by_automation_id("inline-cell").unwrap();
        let span = updated
            .unique_node_by_automation_id("spanning-cell")
            .unwrap();
        assert_eq!(next.id, survivor);
        assert_eq!(next.bounds.x, inline.bounds.x);
        assert_eq!(
            span.bounds.y + span.bounds.height,
            next.bounds.y + next.bounds.height
        );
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
        use gfx_ui_shadcn::gfx_ui::motion::MotionPolicy;
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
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
