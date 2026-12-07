use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::{DynChildrenHandle, Text},
        errors::Result,
        layout::StyleExt,
    },
    table::{
        TableBody, TableCell, TableCellProps, TableHead, TableHeadScope, TableRow, TableRowState,
    },
    theme::Theme,
};
use serde_json::Value;

pub fn add_body(
    host: &DynChildrenHandle,
    theme: &Theme,
    cells: &[Value],
    prefix: &str,
) -> Result<()> {
    let (theme, cells, prefix) = (theme.clone(), cells.to_vec(), prefix.to_owned());
    host.push_with::<TableBody, _>(move |body, ctx| {
        body.configure(ctx, &theme)?;
        let (theme, cells, prefix) = (theme.clone(), cells.clone(), prefix.clone());
        body.handle()
            .push_with::<TableRow, _>(move |row, ctx| {
                row.configure(ctx, &theme, &TableRowState::default())?;
                for (index, cell) in cells.iter().cloned().enumerate() {
                    let id = format!("{prefix}-{index}");
                    let theme = theme.clone();
                    if cell["role"].is_string() {
                        row.handle()
                            .push_with::<TableHead, _>(move |head, ctx| {
                                head.configure(ctx, &theme, TableCellProps::default())?;
                                head.automation_id(&id);
                                let scope = match cell["scope"].as_str() {
                                    Some("row") => TableHeadScope::Row,
                                    Some("rowgroup") => TableHeadScope::RowGroup,
                                    Some("col") => TableHeadScope::Column,
                                    Some("colgroup") => TableHeadScope::ColumnGroup,
                                    None => TableHeadScope::Auto,
                                    Some(scope) => {
                                        return Err(anyhow::anyhow!("Unknown scope {scope}").into());
                                    }
                                };
                                head.set_scope(ctx, scope)?;
                                text(&head.handle(), &cell)
                            })
                            .map_err(anyhow::Error::from)?;
                    } else {
                        row.handle()
                            .push_with::<TableCell, _>(move |data, ctx| {
                                data.configure(ctx, &theme, TableCellProps::default())?;
                                data.automation_id(&id)
                                    .visible(!cell["hidden"].as_bool().unwrap_or(false));
                                text(&data.handle(), &cell)
                            })
                            .map_err(anyhow::Error::from)?;
                    }
                }
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
        Ok(())
    })
    .map_err(anyhow::Error::from)?;
    Ok(())
}

fn text(host: &DynChildrenHandle, cell: &Value) -> Result<()> {
    if let Some(value) = cell["text"].as_str().map(str::to_owned) {
        host.push_with::<Text, _>(move |label, _| {
            label.text(value.clone());
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    }
    Ok(())
}
