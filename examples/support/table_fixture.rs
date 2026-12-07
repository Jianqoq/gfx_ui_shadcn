//! Source-authored table inputs shared by tests and real native-window acceptance.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    checkable::{CheckableEvents, CheckableState},
    checkbox::{Checkbox, CheckboxProps},
    gfx_ui::{
        self, Brush, Color,
        build::{BuildContext, Widget},
        elements::{DynChildren, DynChildrenHandle, Rect, Text},
        layout::StyleExt,
        lib::taffy::{Dimension, Display, LengthPercentageAuto, Position},
        prelude::*,
        text::{TextWeight, TextWrap},
        utils::{
            brush::ImageBrush,
            gradient::{ColorStop, GradientStops},
        },
        var::StateCell,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    table::*,
    theme::{Mode, Theme},
};
use serde_json::Value;
#[path = "table_header_roles.rs"]
mod header_roles;

pub fn cases() -> Value {
    let cases = match capture_name() {
        "table-controls" => include_str!("../../tests/fixtures/table-control-cases.json"),
        "table-sections" => include_str!("../../tests/fixtures/table-section-cases.json"),
        "table-spans" => include_str!("../../tests/fixtures/table-row-span-cases.json"),
        "table-rtl" => include_str!("../../tests/fixtures/table-rtl-cases.json"),
        "table-columns" => include_str!("../../tests/fixtures/table-column-cases.json"),
        "table-column-paint" => include_str!("../../tests/fixtures/table-column-paint-cases.json"),
        "table-mixed-flow" => include_str!("../../tests/fixtures/table-mixed-flow-cases.json"),
        "table-keyboard" | "table-scrollbar" => {
            include_str!("../../tests/fixtures/table-keyboard-cases.json")
        }
        "table-dual-scroll" => include_str!("../../tests/fixtures/table-dual-scroll-cases.json"),
        "table-nested-scroll" => {
            include_str!("../../tests/fixtures/table-nested-scroll-cases.json")
        }
        "table-column-collapse" => {
            include_str!("../../tests/fixtures/table-column-collapse-cases.json")
        }
        "table-sizing" => include_str!("../../tests/fixtures/table-inline-sizing-cases.json"),
        "table-block-sizing" => include_str!("../../tests/fixtures/table-block-sizing-cases.json"),
        "table-caption-sizing" => {
            include_str!("../../tests/fixtures/table-caption-sizing-cases.json")
        }
        "table-cell-wrapping" => {
            include_str!("../../tests/fixtures/table-cell-wrapping-cases.json")
        }
        "table-header-roles" => include_str!("../../tests/fixtures/table-header-role-cases.json"),
        _ => include_str!("../../tests/fixtures/table-cases.json"),
    };
    serde_json::from_str(cases).unwrap()
}
pub fn capture_name() -> &'static str {
    if std::env::var_os("SHADCN_TEST_TABLE_HEADER_ROLES").is_some() {
        "table-header-roles"
    } else if std::env::var_os("SHADCN_TEST_TABLE_MIXED_FLOW").is_some() {
        "table-mixed-flow"
    } else if std::env::var_os("SHADCN_TEST_TABLE_KEYBOARD").is_some() {
        "table-keyboard"
    } else if std::env::var_os("SHADCN_TEST_TABLE_SCROLLBAR").is_some() {
        "table-scrollbar"
    } else if std::env::var_os("SHADCN_TEST_TABLE_DUAL_SCROLL").is_some() {
        "table-dual-scroll"
    } else if std::env::var_os("SHADCN_TEST_TABLE_NESTED_SCROLL").is_some() {
        "table-nested-scroll"
    } else if std::env::var_os("SHADCN_TEST_TABLE_WRAPPING").is_some() {
        "table-cell-wrapping"
    } else if std::env::var_os("SHADCN_TEST_TABLE_CAPTION_SIZING").is_some() {
        "table-caption-sizing"
    } else if std::env::var_os("SHADCN_TEST_TABLE_BLOCK_SIZING").is_some() {
        "table-block-sizing"
    } else if std::env::var_os("SHADCN_TEST_TABLE_SIZING").is_some() {
        "table-sizing"
    } else if std::env::var_os("SHADCN_TEST_TABLE_COLUMN_PAINT").is_some() {
        "table-column-paint"
    } else if std::env::var_os("SHADCN_TEST_TABLE_COLUMNS").is_some() {
        "table-columns"
    } else if std::env::var_os("SHADCN_TEST_TABLE_COLUMN_COLLAPSE").is_some() {
        "table-column-collapse"
    } else if std::env::var_os("SHADCN_TEST_TABLE_RTL").is_some() {
        "table-rtl"
    } else if std::env::var_os("SHADCN_TEST_TABLE_CONTROLS").is_some() {
        "table-controls"
    } else if std::env::var_os("SHADCN_TEST_TABLE_SECTIONS").is_some() {
        "table-sections"
    } else if std::env::var_os("SHADCN_TEST_TABLE_ROW_SPAN").is_some() {
        "table-spans"
    } else {
        "tables"
    }
}

pub fn row_count(node: &Value) -> usize {
    if node["cells"].is_array() {
        return 1;
    }
    if let Some(sections) = node["sections"].as_array() {
        return sections
            .iter()
            .map(|group| group["rows"].as_array().unwrap().len())
            .sum();
    }
    1 + node["rows"].as_array().unwrap().len()
        + node["secondRows"].as_array().map_or(0, Vec::len)
        + usize::from(node.get("footer").is_some())
}
fn text(host: &DynChildrenHandle, value: &str, wrap: TextWrap) -> gfx_ui::errors::Result<()> {
    let value = value.to_owned();
    host.push_with::<Text, _>(move |text, _| {
        text.text(value.clone()).wrap(wrap);
        Ok(())
    })
    .map_err(anyhow::Error::from)?;
    Ok(())
}

fn content(
    host: &DynChildrenHandle,
    theme: &Theme,
    value: &Value,
    label: &str,
    id: &str,
) -> gfx_ui::errors::Result<()> {
    if let Some(inner) = value.get("table") {
        return table(host, inner, theme, &format!("{id}-inner"));
    }
    if let Some(flow) = value["flowContent"].as_array() {
        for item in flow {
            let name = format!("{id}-{}", item["id"].as_str().unwrap());
            if let Some(label) = item["text"].as_str() {
                content(host, theme, item, label, &name)?;
                continue;
            }
            let kind = item["kind"].as_str().unwrap();
            let block = kind == "block";
            let absolute = kind == "absolute";
            let width: Dimension = fixture_length(&item["width"])?.into();
            let height = item["height"].as_f64().unwrap() as f32;
            let ink = theme.tokens.get_val().muted_foreground;
            host.push_with::<Rect, _>(move |child, _| {
                child
                    .width(width)
                    .height(px(height))
                    .automation_id(name)
                    .color(ink);
                if block {
                    child.display(Display::Block);
                } else if absolute {
                    child
                        .position(Position::Absolute)
                        .inset_left(px(136.0))
                        .inset_top(px(4.0));
                }
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
        }
        return Ok(());
    }
    let marker = format!("{id}-content");
    if let Some(inline) = value.get("contentInlineSizing") {
        let width: Dimension = fixture_length(&inline["width"])?.into();
        let min = fixture_length(&inline["minWidth"])?;
        let max = fixture_length(&inline["maxWidth"])?;
        let natural = value["width"].as_f64().unwrap() as f32;
        let height = value["height"].as_f64().unwrap() as f32;
        let ink = theme.tokens.get_val().muted_foreground;
        host.push_with::<DynChildren, _>(move |block, _| {
            block
                .display(Display::Block)
                .width(width)
                .min_width(min)
                .max_width(max)
                .automation_id(marker);
            block.surface_mut().color(ink);
            block
                .handle()
                .push_with::<Rect, _>(move |leaf, _| {
                    leaf.width(px(natural)).height(px(height));
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
        return Ok(());
    }
    let id = format!("{id}-control");
    let theme = theme.clone();
    match value["control"].as_str() {
        Some("checkbox") => {
            host.push_with::<Checkbox, _>(move |checkbox, ctx| {
                checkbox.automation_id(id);
                checkbox.configure(
                    ctx,
                    &theme,
                    &CheckableState::default(),
                    CheckboxProps {
                        accessible_name: "Select",
                        ..Default::default()
                    },
                    CheckableEvents::default(),
                )
            })
            .map_err(anyhow::Error::from)?;
        }
        Some("expand") => {
            let label = label.to_owned();
            host.push_with::<Button, _>(move |button, ctx| {
                let expanded = StateCell::new(false);
                let change = expanded.clone();
                button.automation_id(id);
                button.configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label: &label,
                        expanded: Some(&expanded),
                        ..Default::default()
                    },
                    ButtonEvents::new(move |_| {
                        change.set(!change.get_val());
                        Ok(())
                    }),
                )
            })
            .map_err(anyhow::Error::from)?;
        }
        _ => {
            if let Some(height) = value["height"].as_f64().map(|height| height as f32) {
                let width = value["width"].as_f64().map(|width| width as f32);
                let ink = theme.tokens.get_val().muted_foreground;
                host.push_with::<Rect, _>(move |content, _| {
                    content.width(px(width.unwrap_or(20.0))).height(px(height));
                    if width.is_some() {
                        content.color(ink);
                        content.automation_id(marker);
                    }
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
            } else {
                let wrap = match value["wrap"].as_str() {
                    Some("word") => TextWrap::Word,
                    Some("anywhere") => TextWrap::WordOrGlyph,
                    _ => TextWrap::None,
                };
                text(host, label, wrap)?;
            }
        }
    }
    Ok(())
}

fn cells(
    host: &DynChildrenHandle,
    cells: &Value,
    theme: &Theme,
    prefix: &str,
    head: bool,
) -> gfx_ui::errors::Result<()> {
    for (i, value) in cells.as_array().unwrap().iter().enumerate() {
        let theme = theme.clone();
        let id = format!("{prefix}-{i}");
        let value = value.clone();
        let label = value
            .as_str()
            .or_else(|| value["text"].as_str())
            .unwrap_or_default()
            .to_owned();
        let row_span = value["rowSpan"].as_u64().unwrap_or(1) as usize;
        let sizing = inline_sizing(&value)?;
        let block = block_sizing(&value)?;
        let props = TableCellProps {
            col_span: value["span"].as_u64().unwrap_or(1) as usize,
            align: match value["align"].as_str() {
                Some("right") => CellAlign::Right,
                Some("center") => CellAlign::Center,
                Some("left") => CellAlign::Left,
                Some("end") => CellAlign::End,
                Some("start") => CellAlign::Start,
                _ => CellAlign::Default,
            },
        };
        if head {
            host.push_with::<TableHead, _>(move |cell, ctx| {
                cell.configure(ctx, &theme, props)?;
                if value.get("wrap").is_some() {
                    cell.set_content_wrapping(ctx, true)?;
                }
                if let Some(sizing) = sizing {
                    cell.set_inline_sizing(ctx, sizing)?;
                }
                if let Some(sizing) = block {
                    cell.set_block_sizing(ctx, sizing)?;
                }
                cell.set_row_span(row_span);
                cell.automation_id(&id);
                if let Some(color) = value["background"].as_str() {
                    cell.inner.root.surface_mut().color(fixture_color(color));
                }
                content(&cell.handle(), &theme, &value, &label, &id)
            })
            .map_err(anyhow::Error::from)?;
        } else {
            host.push_with::<TableCell, _>(move |cell, ctx| {
                cell.configure(ctx, &theme, props)?;
                if value.get("wrap").is_some() {
                    cell.set_content_wrapping(ctx, true)?;
                }
                if let Some(sizing) = sizing {
                    cell.set_inline_sizing(ctx, sizing)?;
                }
                if let Some(sizing) = block {
                    cell.set_block_sizing(ctx, sizing)?;
                }
                cell.set_row_span(row_span);
                cell.automation_id(&id);
                if let Some(color) = value["background"].as_str() {
                    cell.inner.root.surface_mut().color(fixture_color(color));
                }
                content(&cell.handle(), &theme, &value, &label, &id)
            })
            .map_err(anyhow::Error::from)?;
        }
    }
    Ok(())
}

fn rows(
    host: &DynChildrenHandle,
    theme: &Theme,
    prefix: &str,
    values: &Value,
    selected: Option<u64>,
    head: bool,
) -> gfx_ui::errors::Result<()> {
    for (i, values) in values.as_array().unwrap().iter().enumerate() {
        let values = values.clone();
        let (theme, prefix) = (theme.clone(), prefix.to_owned());
        host.push_with::<TableRow, _>(move |row, ctx| {
            let state = TableRowState::default();
            state.selected.set(selected == Some(i as u64));
            row.configure(ctx, &theme, &state)?;
            if let Some(sizing) = block_sizing(&values)? {
                row.set_block_sizing(ctx, sizing)?;
            }
            row.automation_id(format!("{prefix}-row-{i}"));
            if let Some(color) = values["background"].as_str() {
                row.inner.root.surface_mut().color(fixture_color(color));
            }
            cells(
                &row.handle(),
                values.get("cells").unwrap_or(&values),
                &theme,
                &format!("{prefix}-cell-{i}"),
                head,
            )
        })
        .map_err(anyhow::Error::from)?;
    }
    Ok(())
}

fn body(
    host: &DynChildrenHandle,
    theme: &Theme,
    table_id: &str,
    second: bool,
    rows: &Value,
    selected: Option<u64>,
) -> gfx_ui::errors::Result<()> {
    let theme = theme.clone();
    let body_id = format!("{table_id}-{}", if second { "body-2" } else { "body" });
    let prefix = if second {
        format!("{table_id}-second")
    } else {
        table_id.to_owned()
    };
    let rows = rows.clone();
    host.push_with::<TableBody, _>(move |body, ctx| {
        body.configure(ctx, &theme)?;
        body.automation_id(body_id);
        self::rows(&body.handle(), &theme, &prefix, &rows, selected, false)
    })
    .map_err(anyhow::Error::from)?;
    Ok(())
}

fn sections(
    host: &DynChildrenHandle,
    theme: &Theme,
    prefix: &str,
    groups: &[Value],
) -> gfx_ui::errors::Result<()> {
    for group in groups {
        let name = format!("{prefix}-{}", group["id"].as_str().unwrap());
        let values = group["rows"].clone();
        let theme = theme.clone();
        let kind = group["kind"].as_str().unwrap();
        let head = kind == "header";
        let block = block_sizing(group)?;
        let background = group["background"].as_str().map(fixture_color);
        macro_rules! add {
            ($part:ty) => {
                host.push_with::<$part, _>(move |section, ctx| {
                    section.configure(ctx, &theme)?;
                    if let Some(sizing) = block {
                        section.set_block_sizing(ctx, sizing)?;
                    }
                    section.automation_id(&name);
                    if let Some(color) = background {
                        section.inner.root.surface_mut().color(color);
                    }
                    rows(&section.handle(), &theme, &name, &values, None, head)
                })
                .map_err(anyhow::Error::from)?
            };
        }
        match kind {
            "header" => {
                add!(TableHeader);
            }
            "body" => {
                add!(TableBody);
            }
            "footer" => {
                add!(TableFooter);
            }
            _ => unreachable!("unknown fixture section {kind}"),
        }
    }
    Ok(())
}

fn table(
    host: &DynChildrenHandle,
    node: &Value,
    theme: &Theme,
    prefix: &str,
) -> gfx_ui::errors::Result<()> {
    let viewport = direction(&node["direction"]);
    let node = node.clone();
    let theme = theme.clone();
    let prefix = prefix.to_owned();
    let setup = move |table: &mut Table, ctx: &mut BuildContext| -> gfx_ui::errors::Result<()> {
        table.configure(ctx, &theme)?;
        if std::env::var_os("SHADCN_CAPTURE").is_some()
            && !matches!(
                capture_name(),
                "table-scrollbar" | "table-dual-scroll" | "table-nested-scroll"
            )
        {
            // The standard Playwright reference hides viewport scrollbar chrome.
            table.set_scrollbar_mode(ctx, TableScrollbarMode::Hidden)?;
        }
        if let Some(sizing) = inline_sizing(&node)? {
            table.set_inline_sizing(ctx, sizing)?;
        }
        if let Some(sizing) = block_sizing(&node)? {
            table.set_block_sizing(ctx, sizing)?;
        }
        if let Some(height) = node["viewportHeight"].as_f64() {
            table.height(px(height as f32));
        }
        if let Some(width) = node["viewportWidth"].as_f64() {
            table.width(px(width as f32));
        }
        if let Some(direction) = direction(&node["gridDirection"]) {
            table.set_grid_direction(ctx, Some(direction.into()))?;
        }
        table.automation_id(format!("{prefix}-viewport"));
        table.inner.content.automation_id(format!("{prefix}-table"));
        if let Some(color) = node["background"].as_str() {
            table.inner.grid.surface_mut().color(fixture_color(color));
        }
        let host = table.handle();
        if let Some(cells) = node["cells"].as_array() {
            caption(
                &host,
                &theme,
                format!("{prefix}-caption"),
                node["id"].clone(),
            )?;
            return header_roles::add_body(&host, &theme, cells, &prefix);
        }
        let captions: Vec<_> = if let Some(values) = node["captions"].as_array() {
            values
                .iter()
                .enumerate()
                .map(|(i, caption)| (format!("{prefix}-caption-{i}"), caption.clone()))
                .collect()
        } else {
            node.get("caption")
                .map(|caption| (format!("{prefix}-caption"), caption.clone()))
                .into_iter()
                .collect()
        };
        for (id, value) in captions {
            caption(&host, &theme, id, value)?;
        }
        if let Some(groups) = node["columnGroups"].as_array() {
            column_groups(&host, &theme, groups)?;
        }
        if let Some(groups) = node["sections"].as_array() {
            return sections(&host, &theme, &prefix, groups);
        }
        let (t, p, n) = (theme.clone(), prefix.clone(), node.clone());
        host.push_with::<TableHeader, _>(move |header, ctx| {
            header.configure(ctx, &t)?;
            header.automation_id(format!("{p}-header"));
            let (t, p) = (t.clone(), p.clone());
            header
                .handle()
                .push_with::<TableRow, _>(move |row, ctx| {
                    row.configure(ctx, &t, &TableRowState::default())?;
                    row.automation_id(format!("{p}-head-row"));
                    cells(&row.handle(), &n["head"], &t, &format!("{p}-head"), true)
                })
                .map_err(anyhow::Error::from)?;
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
        body(
            &host,
            &theme,
            &prefix,
            false,
            &node["rows"],
            node["selected"].as_u64(),
        )?;
        if let Some(rows) = node.get("secondRows") {
            body(&host, &theme, &prefix, true, rows, None)?;
        }
        if let Some(footer) = node.get("footer") {
            let (t, p, values) = (theme.clone(), prefix.clone(), footer.clone());
            host.push_with::<TableFooter, _>(move |footer, ctx| {
                footer.configure(ctx, &t)?;
                footer.automation_id(format!("{p}-footer"));
                let (t, p) = (t.clone(), p.clone());
                footer
                    .handle()
                    .push_with::<TableRow, _>(move |row, ctx| {
                        row.configure(ctx, &t, &TableRowState::default())?;
                        row.automation_id(format!("{p}-footer-row"));
                        cells(
                            &row.handle(),
                            &values,
                            &t,
                            &format!("{p}-footer-cell"),
                            false,
                        )
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
        }
        Ok(())
    };
    if let Some(viewport) = viewport {
        host.push_with::<LayoutDirectionProvider<Table>, _>(move |scope, ctx| {
            scope.configure(ctx, viewport)?;
            setup(scope.root.as_mut(), ctx)
        })
        .map_err(anyhow::Error::from)?;
    } else {
        host.push_with::<Table, _>(move |table, ctx| setup(table.as_mut(), ctx))
            .map_err(anyhow::Error::from)?;
    }
    Ok(())
}

fn fixture_color(value: &str) -> Color {
    let hex = value.trim_start_matches('#');
    let encoded = u32::from_str_radix(hex, 16).expect("fixture color needs hex notation");
    let encoded = if hex.len() == 6 {
        (encoded << 8) | 255
    } else {
        encoded
    };
    let [r, g, b, a] = encoded.to_be_bytes();
    Color { r, g, b, a }
}

fn fixture_brush(value: &Value) -> anyhow::Result<Option<Brush>> {
    if let Some(color) = value.as_str() {
        return Ok(Some(fixture_color(color).into()));
    }
    if let Some(color) = value["image"].as_str() {
        let Color { r, g, b, a } = fixture_color(color);
        return Ok(Some(Brush::Image(ImageBrush::from_rgba8(
            1,
            1,
            vec![r, g, b, a],
        )?)));
    }
    let Some(colors) = value["colors"].as_array() else {
        return Ok(None);
    };
    let stops = colors
        .iter()
        .enumerate()
        .map(|(i, value)| ColorStop {
            position: i as f32 / (colors.len() - 1) as f32,
            color: fixture_color(value.as_str().unwrap()),
        })
        .collect();
    Ok(Some(Brush::Linear {
        p0: [0., 0.],
        p1: if value["axis"] == "x" {
            [1., 0.]
        } else {
            [0., 1.]
        },
        stops: GradientStops { stops },
    }))
}

fn column_groups(
    host: &DynChildrenHandle,
    theme: &Theme,
    groups: &[Value],
) -> gfx_ui::errors::Result<()> {
    for group in groups {
        let group = group.clone();
        let theme = theme.clone();
        host.push_with::<TableColumnGroup, _>(move |part, ctx| {
            part.configure(ctx, &theme)?;
            part.set_span(group["span"].as_u64().unwrap_or(1) as usize);
            part.set_column_visibility(ctx, column_visibility(&group))?;
            if let Some(brush) = fixture_brush(&group["background"])? {
                part.set_column_background(ctx, brush)?;
            }
            if let Some(sizing) = inline_sizing(&group)? {
                part.set_inline_sizing(ctx, sizing)?;
            }
            if let Some(columns) = group["columns"].as_array() {
                for column in columns {
                    let column = column.clone();
                    let theme = theme.clone();
                    part.handle()
                        .push_with::<TableColumn, _>(move |part, ctx| {
                            part.configure(ctx, &theme)?;
                            part.set_span(column["span"].as_u64().unwrap_or(1) as usize);
                            part.set_column_visibility(ctx, column_visibility(&column))?;
                            if let Some(brush) = fixture_brush(&column["background"])? {
                                part.set_column_background(ctx, brush)?;
                            }
                            if let Some(sizing) = inline_sizing(&column)? {
                                part.set_inline_sizing(ctx, sizing)?;
                            }
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                }
            }
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    }
    Ok(())
}

fn column_visibility(column: &Value) -> TableColumnVisibility {
    match column["visibility"].as_str() {
        Some("collapse") => TableColumnVisibility::Collapse,
        Some("visible") => TableColumnVisibility::Visible,
        _ => TableColumnVisibility::Inherit,
    }
}

fn caption(
    host: &DynChildrenHandle,
    theme: &Theme,
    id: String,
    value: Value,
) -> gfx_ui::errors::Result<()> {
    let flow = direction(&value["dir"]);
    let theme = theme.clone();
    let setup = move |part: &mut TableCaption, ctx: &mut BuildContext| {
        part.configure(ctx, &theme)?;
        part.automation_id(id);
        let style = &value["style"];
        if let Some(width) = style["width"].as_f64() {
            part.width(px(width as f32));
        }
        if let Some(max) = style["maxWidth"].as_f64() {
            part.max_width(px(max as f32));
        }
        let label = value.as_str().or_else(|| value["text"].as_str()).unwrap();
        text(&part.handle(), label, TextWrap::Word)
    };
    if let Some(flow) = flow {
        host.push_with::<LayoutDirectionProvider<TableCaption>, _>(move |scope, ctx| {
            scope.configure(ctx, flow)?;
            setup(scope.root.as_mut(), ctx)
        })
        .map_err(anyhow::Error::from)?;
    } else {
        host.push_with::<TableCaption, _>(move |part, ctx| setup(part.as_mut(), ctx))
            .map_err(anyhow::Error::from)?;
    }
    Ok(())
}

fn direction(value: &Value) -> Option<LayoutDirection> {
    match value.as_str() {
        Some("rtl") => Some(LayoutDirection::Rtl),
        Some("ltr") => Some(LayoutDirection::Ltr),
        _ => None,
    }
}

fn fixture_length(value: &Value) -> anyhow::Result<LengthPercentageAuto> {
    if let Some(pixels) = value.as_f64() {
        return Ok(LengthPercentageAuto::length(pixels as f32));
    }
    match value.as_str() {
        None | Some("auto") => Ok(LengthPercentageAuto::auto()),
        Some(percent) => {
            let part = percent
                .strip_suffix('%')
                .ok_or_else(|| anyhow::anyhow!("Expected a percentage"))?;
            Ok(LengthPercentageAuto::percent(part.parse::<f32>()? * 0.01))
        }
    }
}

fn inline_sizing(value: &Value) -> anyhow::Result<Option<TableInlineSizing>> {
    value
        .get("inlineSizing")
        .map(|value| {
            TableInlineSizing::new(
                value.get("width").map(fixture_length).transpose()?,
                fixture_length(&value["minWidth"])?,
                fixture_length(&value["maxWidth"])?,
            )
        })
        .transpose()
}

fn block_sizing(value: &Value) -> anyhow::Result<Option<TableBlockSizing>> {
    value
        .get("blockSizing")
        .map(|value| {
            TableBlockSizing::new(
                value.get("height").map(fixture_length).transpose()?,
                fixture_length(&value["minHeight"])?,
                fixture_length(&value["maxHeight"])?,
            )
        })
        .transpose()
}
pub fn viewport_height() -> u32 {
    if matches!(
        capture_name(),
        "table-caption-sizing" | "table-column-collapse"
    ) {
        1344
    } else {
        1100
    }
}

fn keyboard_sentinel(
    host: &DynChildrenHandle,
    theme: Theme,
    prefix: &str,
    label: &'static str,
) -> gfx_ui::errors::Result<()> {
    let id = format!("{prefix}-keyboard-{}", label.to_ascii_lowercase());
    host.push_with::<Button, _>(move |button, ctx| {
        button.automation_id(id);
        button.configure(
            ctx,
            &theme,
            ButtonProps {
                label,
                ..Default::default()
            },
            ButtonEvents::default(),
        )
    })
    .map_err(anyhow::Error::from)?;
    Ok(())
}

pub fn populate(root: &mut DynChildren, style: Style) -> gfx_ui::errors::Result<()> {
    let height = viewport_height() as f32;
    root.width(px(1040.0))
        .min_height(px(height))
        .flex_direction(flex_row())
        .align_items(align_stretch());
    for (mode, prefix) in [(Mode::Light, "light"), (Mode::Dark, "dark")] {
        let theme = Theme::new(mode, style);
        root.handle()
            .push_with::<DynChildren, _>(move |panel, _| {
                panel
                    .width(px(520.0))
                    .min_height(px(height))
                    .pad(px(24.0))
                    .flex_direction(flex_column())
                    .gap(px(24.0))
                    .align_items(align_start());
                panel.surface_mut().color(theme.tokens.get_val().background);
                let keyboard = matches!(
                    capture_name(),
                    "table-keyboard" | "table-scrollbar" | "table-nested-scroll"
                );
                if keyboard {
                    keyboard_sentinel(&panel.handle(), theme.clone(), prefix, "Before")?;
                }
                for node in cases().as_array().unwrap() {
                    let (node, t, p) = (node.clone(), theme.clone(), prefix.to_owned());
                    panel
                        .handle()
                        .push_with::<DynChildren, _>(move |section, _| {
                            section
                                .width(px(node["width"].as_f64().unwrap_or(472.0) as f32))
                                .flex_direction(flex_column())
                                .gap(px(8.0))
                                .flex_shrink(0.0);
                            let title = node["id"].as_str().unwrap().to_owned();
                            let color = t.tokens.get_val().foreground;
                            section
                                .handle()
                                .push_with::<Text, _>(move |text, _| {
                                    text.text(title.clone())
                                        .font_size(16.0)
                                        .line_height(24.0)
                                        .weight(TextWeight::MEDIUM)
                                        .color(color);
                                    Ok(())
                                })
                                .map_err(anyhow::Error::from)?;
                            table(
                                &section.handle(),
                                &node,
                                &t,
                                &format!("{p}-{}", node["id"].as_str().unwrap()),
                            )
                        })
                        .map_err(anyhow::Error::from)?;
                }
                if keyboard {
                    keyboard_sentinel(&panel.handle(), theme, prefix, "After")?;
                }
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
    }
    Ok(())
}
