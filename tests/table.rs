use gfx_ui_shadcn::{
    checkable::{CheckableEvents, CheckableState},
    checkbox::{Checkbox, CheckboxProps},
    data::DataAttributes,
    gfx_ui::{
        build::Widget,
        elements::{DynChildId, DynChildrenHandle, Rect, Text},
        layout::StyleExt,
        lib::taffy::{Dimension, FlexWrap},
        prelude::*,
        semantics::SemanticRole,
        testing::with_build_context,
        var::{State, StateCell},
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    table::*,
    theme::{FONT_FAMILY, FONT_INTER, Theme},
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
    sized_row(host, theme, id, widths, TableBlockSizing::default())
}

fn sized_row(
    host: &DynChildrenHandle,
    theme: &Theme,
    id: &str,
    widths: &[f32],
    block: TableBlockSizing,
) -> DynChildId {
    let theme = theme.clone();
    let id = id.to_owned();
    let widths = widths.to_vec();
    host.push_with::<TableRow, _>(move |row, ctx| {
        row.configure(ctx, &theme, &TableRowState::default())?;
        if block != TableBlockSizing::default() {
            row.set_block_sizing(ctx, block)?;
        }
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
fn explicit_grid_height_distributes_into_body_rows_and_keeps_caption_and_cell_identity() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        table.width(px(440.0));
        table.inner.content.automation_id("height-grid");

        let height =
            |height| TableBlockSizing::new(Some(px(height).into()), auto(), auto()).unwrap();
        let source = StateCell::new(height(300.0));
        table.set_block_sizing(ctx, &source).unwrap();
        let t = theme.clone();
        table
            .handle()
            .push_with::<TableHeader, _>(move |section, ctx| {
                section.configure(ctx, &t)?;
                sized_row(
                    &section.handle(),
                    &t,
                    "height-header",
                    &[50.0],
                    height(40.0),
                );
                Ok(())
            })
            .unwrap();
        let t = theme.clone();
        table
            .handle()
            .push_with::<TableBody, _>(move |section, ctx| {
                section.configure(ctx, &t)?;
                let from_percent = TableBlockSizing::new(Some(pct(50.0).into()), auto(), auto())?;
                sized_row(
                    &section.handle(),
                    &t,
                    "height-percent",
                    &[50.0],
                    from_percent,
                );
                row(&section.handle(), &t, "height-auto-1", &[50.0]);
                row(&section.handle(), &t, "height-auto-2", &[50.0]);
                Ok(())
            })
            .unwrap();
        let t = theme.clone();
        table
            .handle()
            .push_with::<TableFooter, _>(move |section, ctx| {
                section.configure(ctx, &t)?;
                row(&section.handle(), &t, "height-footer", &[50.0]);
                Ok(())
            })
            .unwrap();
        table
            .handle()
            .push_with::<TableCaption, _>(move |caption, ctx| {
                caption.configure(ctx, &theme)?;
                caption.automation_id("height-caption");
                rect(&caption.handle(), 50.0)
            })
            .unwrap();

        let mut identity = None;
        for (value, expected) in [
            (300.0, [40.0, 111.75, 55.875, 55.875, 36.5]),
            (400.0, [40.0, 161.75, 80.875, 80.875, 36.5]),
        ] {
            source.set_if_changed(height(value));
            let frame = frames::idle(table.as_mut(), ctx, (440.0, 520.0)).unwrap();
            for (name, expected) in [
                "height-header",
                "height-percent",
                "height-auto-1",
                "height-auto-2",
                "height-footer",
            ]
            .into_iter()
            .zip(expected)
            {
                assert_eq!(
                    frame
                        .unique_node_by_automation_id(name)
                        .unwrap()
                        .bounds
                        .height,
                    expected,
                    "{name}"
                );
                let cell = format!("{name}-cell-0");
                assert_eq!(
                    frame
                        .unique_node_by_automation_id(&cell)
                        .unwrap()
                        .bounds
                        .height,
                    expected,
                    "{cell}"
                );
            }
            let percent = frame
                .unique_node_by_automation_id("height-percent-cell-0")
                .unwrap();
            assert_eq!(*identity.get_or_insert(percent.id), percent.id);
            let grid = frame.unique_node_by_automation_id("height-grid").unwrap();
            let caption = frame
                .unique_node_by_automation_id("height-caption")
                .unwrap();
            assert_eq!(grid.bounds.height, value + 36.0);
            assert_eq!(caption.bounds.y - grid.bounds.y, value + 16.0);
        }
        table
            .set_block_sizing(ctx, TableBlockSizing::default())
            .unwrap();
        source.set(height(600.0));
        let frame = frames::idle(table.as_mut(), ctx, (440.0, 520.0)).unwrap();
        assert_eq!(
            frame
                .unique_node_by_automation_id("height-grid")
                .unwrap()
                .bounds
                .height,
            223.5
        );
        let percent = frame
            .unique_node_by_automation_id("height-percent-cell-0")
            .unwrap();
        assert_eq!(percent.id, identity.unwrap());
        assert_eq!(percent.bounds.height, 37.0);
    });
}
#[test]
fn caption_minimum_sizes_the_grid_above_its_maximum_and_releases_on_removal() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        table.width(px(180.0));
        table.automation_id("caption-viewport");
        table.inner.content.automation_id("caption-grid");
        table
            .set_inline_sizing(
                ctx,
                TableInlineSizing::new(Some(px(100.0).into()), auto(), px(120.0).into()).unwrap(),
            )
            .unwrap();
        let host = table.handle();
        row(&host, &theme, "caption-row", &[20.0, 20.0]);
        let caption_width = StateCell::new(Dimension::length(264.0));
        let source = caption_width.clone();
        let caption = host
            .push_with::<TableCaption, _>(move |caption, ctx| {
                caption.configure(ctx, &theme)?;
                caption.automation_id("wide-caption");
                caption
                    .handle()
                    .push_with::<Rect, _>(move |content, _| {
                        content.width(&source).height(px(20.0));
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            })
            .unwrap()
            .0;
        let frame = frames::idle(table.as_mut(), ctx, (400.0, 200.0)).unwrap();
        let node = |name| frame.unique_node_by_automation_id(name).unwrap();
        let viewport = node("caption-viewport").bounds;
        let grid = node("caption-grid").bounds;
        let row = node("caption-row").bounds;
        let first = node("caption-row-cell-0");
        let second = node("caption-row-cell-1");
        assert_eq!(viewport.width, 180.0);
        assert_eq!(grid.width, 264.0);
        assert_eq!(row.width, grid.width);
        assert_eq!(first.bounds.width + second.bounds.width, grid.width);
        // The trailing half of the bare row's collapsed rule precedes the caption.
        assert_eq!(node("wide-caption").bounds.y, row.y + row.height + 16.5);
        assert_eq!(node("wide-caption").bounds.width, grid.width);

        caption_width.set(px(150.0).into());
        let resized = frames::idle(table.as_mut(), ctx, (400.0, 200.0)).unwrap();
        let smaller = resized
            .unique_node_by_automation_id("caption-grid")
            .unwrap();
        assert_eq!(smaller.bounds.width, 150.0);
        assert_eq!(
            resized
                .unique_node_by_automation_id("wide-caption")
                .unwrap()
                .id,
            node("wide-caption").id
        );

        host.remove(caption).unwrap();
        let after = frames::idle(table.as_mut(), ctx, (400.0, 200.0)).unwrap();
        let node = |name| after.unique_node_by_automation_id(name).unwrap();
        assert_eq!(node("caption-grid").bounds.width, 100.0);
        assert_eq!(node("caption-row-cell-0").id, first.id);
        assert_eq!(node("caption-row-cell-1").id, second.id);
    });
}

#[test]
fn a_wrapped_caption_uses_its_available_width_when_a_line_overflows() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        ctx.default_font = FONT_FAMILY;
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        table.width(px(560.0));
        let host = table.handle();
        row(&host, &theme, "row", &[20.0, 20.0]);

        let width = StateCell::new(px(120.0).into());
        let width_binding = width.clone();
        host.push_with::<TableCaption, _>(move |caption, ctx| {
            caption.configure(ctx, &theme)?;
            caption.automation_id("caption").max_width(&width_binding);
            caption
                .handle()
                .push_with::<Text, _>(|text, _| {
                    text.automation_id("label").text(
                        "Short report VeryLongCaptionWithoutAnyBreakOpportunity Alternate ending"
                            .to_owned(),
                    );
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
            Ok(())
        })
        .unwrap();

        let mut original = None;
        for (pixels, lines) in [(120.0, 3), (560.0, 1), (120.0, 3)] {
            width.set(px(pixels).into());
            let frame = frames::idle(table.as_mut(), ctx, (600.0, 320.0)).unwrap();
            let caption = frame.unique_node_by_automation_id("caption").unwrap();
            let label = frame.unique_node_by_automation_id("label").unwrap();
            assert_eq!(caption.bounds.width, pixels);
            assert_eq!(label.bounds, caption.bounds);
            assert_eq!(label.bounds.height, 20.0 * lines as f32);
            let identities = [caption.id, label.id];
            assert_eq!(*original.get_or_insert(identities), identities);
        }
    });
}

#[test]
fn live_cell_wrapping_reallocates_columns_and_row_height_without_remounting() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        table.width(px(180.0));
        table.inner.content.automation_id("wrap-grid");
        let wrapping = StateCell::new(false);
        let source = wrapping.clone();
        table
            .handle()
            .push_with::<TableBody, _>(move |section, ctx| {
                section.configure(ctx, &theme)?;
                section
                    .handle()
                    .push_with::<TableRow, _>(move |row, ctx| {
                        row.configure(ctx, &theme, &TableRowState::default())?;
                        row.automation_id("wrap-row");
                        let t = theme.clone();
                        row.handle()
                            .push_with::<TableCell, _>(move |cell, ctx| {
                                cell.configure(ctx, &t, TableCellProps::default())?;
                                cell.set_content_wrapping(ctx, &source)?;
                                cell.inner.content.flex_wrap(FlexWrap::Wrap);
                                cell.automation_id("wrapped-cell");
                                rect(&cell.handle(), 90.0)?;
                                rect(&cell.handle(), 80.0)
                            })
                            .map_err(anyhow::Error::from)?;
                        row.handle()
                            .push_with::<TableCell, _>(move |cell, ctx| {
                                cell.configure(ctx, &theme, TableCellProps::default())?;
                                cell.automation_id("neighbor-cell");
                                rect(&cell.handle(), 20.0)
                            })
                            .map_err(anyhow::Error::from)?;
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            })
            .unwrap();

        let mut identity = None;
        for (enabled, width, height) in [
            (false, 222.0, 36.0),
            (true, 180.0, 56.0),
            (false, 222.0, 36.0),
        ] {
            wrapping.set_if_changed(enabled);
            let frame = frames::idle(table.as_mut(), ctx, (400.0, 240.0)).unwrap();
            let node = |id| frame.unique_node_by_automation_id(id).unwrap();
            assert_eq!(node("wrap-grid").bounds.width, width);
            assert_eq!(node("wrap-row").bounds.height, height);
            assert_eq!(node("wrapped-cell").bounds.width, width - 36.0);
            assert_eq!(node("neighbor-cell").bounds.width, 36.0);
            let cells = (node("wrapped-cell").id, node("neighbor-cell").id);
            assert_eq!(*identity.get_or_insert(cells), cells);
        }
    });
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
fn authored_table_width_and_column_preference_are_resolved_for_every_row() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        table.width(px(360.0));
        table.inner.content.automation_id("inline-grid");
        let grid_sizing =
            |width| TableInlineSizing::new(Some(px(width).into()), auto(), auto()).unwrap();
        let width = StateCell::new(grid_sizing(300.0));
        table.set_inline_sizing(ctx, &width).unwrap();
        let t = theme.clone();
        table
            .handle()
            .push_with::<TableRow, _>(move |row, ctx| {
                row.configure(ctx, &t, &TableRowState::default())?;
                for (index, width) in [48.0, 64.0, 80.0].into_iter().enumerate() {
                    let t = t.clone();
                    row.handle()
                        .push_with::<TableHead, _>(move |cell, ctx| {
                            cell.configure(ctx, &t, TableCellProps::default())?;
                            cell.automation_id(format!("inline-head-{index}"));
                            if index == 0 {
                                cell.set_inline_sizing(ctx, grid_sizing(180.0))?;
                            }
                            rect(&cell.handle(), width)
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            })
            .unwrap();
        row(&table.handle(), &theme, "inline-body", &[48.0, 64.0, 80.0]);
        let mut original = None;
        for (grid, expected) in [
            (300.0, [124.0, 80.0, 96.0]),
            (480.0, [180.0, 136.36363, 163.63637]),
        ] {
            width.set_if_changed(grid_sizing(grid));
            let frame = frames::idle(table.as_mut(), ctx, (360.0, 180.0)).unwrap();
            let grid_node = frame.unique_node_by_automation_id("inline-grid").unwrap();
            assert_eq!(grid_node.bounds.width, grid);
            assert_eq!(ctx.tree.layout(table.id()).unwrap().size.width, 360.0);
            let mut ids = Vec::new();
            for (index, expected) in expected.into_iter().enumerate() {
                let head_id = format!("inline-head-{index}");
                let cell_id = format!("inline-body-cell-{index}");
                let head = frame.unique_node_by_automation_id(&head_id).unwrap();
                let cell = frame.unique_node_by_automation_id(&cell_id).unwrap();
                assert_eq!(head.bounds.width, cell.bounds.width);
                assert!((head.bounds.width - expected).abs() < 0.001);
                ids.extend([head.id, cell.id]);
            }
            assert_eq!(*original.get_or_insert_with(|| ids.clone()), ids);
        }
        table
            .set_inline_sizing(ctx, TableInlineSizing::default())
            .unwrap();
        width.set(grid_sizing(90.0));
        let frame = frames::idle(table.as_mut(), ctx, (360.0, 180.0)).unwrap();
        assert_eq!(
            frame
                .unique_node_by_automation_id("inline-grid")
                .unwrap()
                .bounds
                .width,
            360.0,
        );
    });
}
#[test]
fn table_inherits_rtl_for_both_columns_and_the_overflow_viewport() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut scene = LayoutDirectionProvider::<Table>::build(ctx).unwrap();
        let direction = StateCell::new(LayoutDirection::Ltr);
        scene.configure(ctx, &direction).unwrap();
        let table = &mut scene.root;
        table.configure(ctx, &theme).unwrap();
        table.width(px(120.0));
        table.inner.content.automation_id("wide-grid");
        row(&table.handle(), &theme, "wide", &[70.0, 90.0]);
        let mut original = None;
        for (flow, expected_grid_x, expected_columns) in [
            (LayoutDirection::Ltr, 0.0, [0.0, 86.0]),
            (LayoutDirection::Rtl, -72.0, [34.0, -72.0]),
            (LayoutDirection::Ltr, 0.0, [0.0, 86.0]),
        ] {
            direction.set_if_changed(flow);
            let snapshot = frames::idle(scene.as_mut(), ctx, (120.0, 100.0)).unwrap();
            let grid = snapshot.unique_node_by_automation_id("wide-grid").unwrap();
            let cells = ["wide-cell-0", "wide-cell-1"]
                .map(|id| snapshot.unique_node_by_automation_id(id).unwrap());
            let ids = cells.map(|cell| cell.id);
            assert_eq!(*original.get_or_insert(ids), ids);
            assert_eq!(
                cells.map(|cell| cell.bounds.x),
                expected_columns,
                "{flow:?}"
            );
            assert_eq!(grid.bounds.x, expected_grid_x, "{flow:?}");
            assert_eq!(grid.bounds.width, 192.0);
        }
    });
}

#[test]
fn grid_only_direction_reorders_columns_without_moving_the_ltr_viewport() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        table.width(px(120.0));
        table.inner.content.automation_id("wide-grid");
        row(&table.handle(), &theme, "wide", &[70.0, 90.0]);
        table.inner.content.layout_direction(LayoutDirection::Rtl);
        let snapshot = frames::idle(table.as_mut(), ctx, (120.0, 100.0)).unwrap();
        let grid = snapshot.unique_node_by_automation_id("wide-grid").unwrap();
        let x = |id| snapshot.unique_node_by_automation_id(id).unwrap().bounds.x;
        assert_eq!([x("wide-cell-0"), x("wide-cell-1")], [106.0, 0.0]);
        assert_eq!(grid.bounds.x, 0.0);
    });
}

#[test]
fn table_header_uses_physical_left_by_default_under_rtl() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut head = LayoutDirectionProvider::<TableHead>::build(ctx).unwrap();
        head.configure(ctx, LayoutDirection::Rtl).unwrap();
        head.root.automation_id("head");
        head.root
            .handle()
            .push_with::<Rect, _>(|content, _| {
                content.width(px(20.0)).height(px(16.0));
                content.automation_id("head-content");
                Ok(())
            })
            .unwrap();
        let mut id = None;
        for (align, expected) in [(CellAlign::Default, 8.0), (CellAlign::Start, 92.0)] {
            head.root
                .configure(
                    ctx,
                    &theme,
                    TableCellProps {
                        align,
                        ..Default::default()
                    },
                )
                .unwrap();
            head.root.width(px(120.0));
            let snapshot = frames::idle(head.as_mut(), ctx, (120.0, 80.0)).unwrap();
            let content = snapshot
                .unique_node_by_automation_id("head-content")
                .unwrap();
            let cell = snapshot.unique_node_by_automation_id("head").unwrap();
            assert_eq!(*id.get_or_insert(content.id), content.id);
            assert_eq!(cell.bounds.width, 120.0);
            assert_eq!(content.bounds.x - cell.bounds.x, expected, "{align:?}");
        }
    });
}

#[test]
fn grid_direction_rebinds_and_mirrors_spans_without_reversing_physical_cell_alignment() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut scene = LayoutDirectionProvider::<Table>::build(ctx).unwrap();
        let inherited = StateCell::new(LayoutDirection::Ltr);
        scene.configure(ctx, &inherited).unwrap();
        scene.root.configure(ctx, &theme).unwrap();
        scene.root.width(px(320.0));
        let local = StateCell::new(LayoutDirection::Rtl);
        scene
            .root
            .set_grid_direction(ctx, Some((&local).into()))
            .unwrap();
        let t = theme.clone();
        scene
            .root
            .handle()
            .push_with::<TableRow, _>(move |row, ctx| {
                row.configure(ctx, &t, &TableRowState::default())?;
                for (index, align) in [CellAlign::Start, CellAlign::Left].into_iter().enumerate() {
                    let t = t.clone();
                    row.handle()
                        .push_with::<TableCell, _>(move |cell, ctx| {
                            cell.configure(
                                ctx,
                                &t,
                                TableCellProps {
                                    align,
                                    ..Default::default()
                                },
                            )?;
                            cell.automation_id(format!("direction-cell-{index}"));
                            cell.set_row_span(2 - index);
                            cell.handle()
                                .push_with::<Rect, _>(move |content, _| {
                                    content.automation_id(format!("direction-content-{index}"));
                                    content.width(px(20.0)).height(px(20.0));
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
        row(&scene.root.handle(), &theme, "covered", &[70.0]);
        row(&scene.root.handle(), &theme, "last", &[60.0, 60.0]);

        let mut original = None;
        for (step, rtl) in [true, false, false, true].into_iter().enumerate() {
            match step {
                1 => local.set(LayoutDirection::Ltr),
                2 => {
                    scene
                        .root
                        .set_grid_direction(ctx, Some(LayoutDirection::Ltr.into()))
                        .unwrap();
                    local.set(LayoutDirection::Rtl);
                }
                3 => {
                    inherited.set(LayoutDirection::Rtl);
                    scene.root.set_grid_direction(ctx, None).unwrap();
                }
                _ => {}
            }
            let snapshot = frames::idle(scene.as_mut(), ctx, (320.0, 300.0)).unwrap();
            let get = |id| snapshot.unique_node_by_automation_id(id).unwrap();
            let cells = ["direction-cell-0", "direction-cell-1"].map(get);
            let [span, ordinary] = cells.map(|cell| cell.bounds);
            let ids = cells.map(|cell| cell.id);
            assert_eq!(*original.get_or_insert(ids), ids);
            assert_eq!(span.x > ordinary.x, rtl);
            assert_eq!(span.x, get("last-cell-0").bounds.x);
            assert_eq!(ordinary.x, get("covered-cell-0").bounds.x);
            let content = get("direction-content-0").bounds;
            let start = if rtl {
                span.x + span.width - 8.0 - content.width
            } else {
                span.x + 8.0
            };
            assert!((content.x - start).abs() < 0.002);
            assert!((get("direction-content-1").bounds.x - ordinary.x - 8.0).abs() < 0.002);
        }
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
fn captions_expose_live_visible_content_in_the_document_table() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        table.inner.content.automation_id("caption-document");
        let shown = StateCell::new(true);
        let text = State::new("Account balances".to_owned());
        let t = theme.clone();
        let visibility = shown.clone();
        let content = text.clone();
        table
            .handle()
            .push_with::<TableCaption, _>(move |caption, ctx| {
                caption.configure(ctx, &t)?;
                caption.automation_id("native-caption");
                caption.visible(&visibility);
                let content = content.clone();
                caption
                    .handle()
                    .push_with::<Text, _>(move |text, _| {
                        text.text(&content);
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            })
            .unwrap();
        let mut identity = None;
        for (value, visible) in [
            ("Account balances", true),
            ("Daily balances", true),
            ("Hidden balances", false),
            ("Closing balances", true),
        ] {
            text.set(value.to_owned());
            shown.set(visible);
            let snapshot = frames::idle(table.as_mut(), ctx, (300.0, 400.0)).unwrap();
            let document = snapshot
                .unique_node_by_automation_id("caption-document")
                .unwrap();
            let caption = snapshot.unique_node_by_automation_id("native-caption");
            if visible {
                let caption = caption.unwrap();
                assert_eq!(caption.role, SemanticRole::Caption);
                assert!(document.children.contains(&caption.id));
                assert_eq!(*identity.get_or_insert(caption.id), caption.id);
                assert!(caption.children.iter().any(|id| {
                    let child = snapshot.node(*id).unwrap();
                    child.role == SemanticRole::Label && child.name.as_deref() == Some(value)
                }));
            } else {
                assert!(caption.is_none());
                assert!(
                    !snapshot
                        .nodes
                        .iter()
                        .any(|node| node.name.as_deref() == Some(value))
                );
            }
        }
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
