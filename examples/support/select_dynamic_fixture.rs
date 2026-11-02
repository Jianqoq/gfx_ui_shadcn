//! Application-owned mutations of the same native Select tree, without rebuilding the popup.
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{DynChildId, DynChildren, DynChildrenHandle},
        layout::StyleExt,
        lib::taffy::Dimension,
        var::StateCell,
    },
    select::{SelectContext, SelectItem, SelectItemProps},
    theme::Theme,
};
fn item_setup(
    item: &mut SelectItem<String>,
    ctx: &mut BuildContext,
    theme: &Theme,
    context: &SelectContext<String>,
    prefix: &str,
    props: SelectItemProps<'_, String>,
    height: &StateCell<Dimension>,
) -> gfx_ui::errors::Result<()> {
    let id = format!("{prefix}-{}", props.value);
    item.configure(ctx, theme, context, props)?;
    item.automation_id(id).height(height);
    Ok(())
}
fn push(
    handle: &DynChildrenHandle,
    theme: &Theme,
    context: &SelectContext<String>,
    prefix: &str,
    index: usize,
    height: StateCell<Dimension>,
) -> gfx_ui::errors::Result<DynChildId> {
    let (theme, context, prefix) = (theme.clone(), context.clone(), prefix.to_owned());
    handle
        .push_with::<SelectItem<String>, _>(move |item, ctx| {
            let label = if index == 1 {
                "Zebra".to_owned()
            } else {
                format!("Option {index}")
            };
            item_setup(
                item,
                ctx,
                &theme,
                &context,
                &prefix,
                SelectItemProps::new(format!("option-{index}"), &label),
                &height,
            )
        })
        .map(|result| result.0)
        .map_err(|error| anyhow::Error::from(error).into())
}
pub(super) fn configure(
    ctx: &mut BuildContext,
    root: &mut DynChildren,
    items: &DynChildren,
    theme: &Theme,
    context: &SelectContext<String>,
    prefix: &str,
) -> gfx_ui::errors::Result<()> {
    let handle = items.handle();
    let heights = [
        StateCell::new(Dimension::length(40.)),
        StateCell::new(Dimension::length(64.)),
    ];
    let mut keys = Vec::new();
    for index in 0..60 {
        let height = heights
            .get(index)
            .cloned()
            .unwrap_or_else(|| StateCell::new(Dimension::length(40.)));
        keys.push(push(&handle, theme, context, prefix, index, height)?);
    }
    root.register_command(
        ctx,
        &gfx_ui::Command::new(
            format!("{prefix}.dynamic.reheight"),
            "Change row heights",
            move |_| {
                heights[0].set(Dimension::length(64.));
                heights[1].set(Dimension::length(40.));
                Ok(())
            },
        ),
    )?;
    let list = handle.clone();
    let first = keys[0];
    root.register_command(
        ctx,
        &gfx_ui::Command::new(
            format!("{prefix}.dynamic.reorder"),
            "Reorder stable rows",
            move |_| {
                list.move_child(first, 59)?;
                Ok(())
            },
        ),
    )?;
    let list = handle.clone();
    let (palette, owner, id) = (theme.clone(), context.clone(), prefix.to_owned());
    let replaced = keys[5];
    root.register_command(
        ctx,
        &gfx_ui::Command::new(
            format!("{prefix}.dynamic.replace"),
            "Replace one row",
            move |_| {
                let (palette, owner, id) = (palette.clone(), owner.clone(), id.clone());
                list.replace_with::<SelectItem<String>, _>(replaced, move |item, ctx| {
                    item_setup(
                        item,
                        ctx,
                        &palette,
                        &owner,
                        &id,
                        SelectItemProps::new("replacement".into(), "Replacement"),
                        &StateCell::new(Dimension::length(40.)),
                    )
                })?;
                Ok(())
            },
        ),
    )?;
    let list = handle.clone();
    let removed = keys[10];
    root.register_command(
        ctx,
        &gfx_ui::Command::new(
            format!("{prefix}.dynamic.remove"),
            "Remove one row",
            move |_| {
                list.remove(removed)?;
                Ok(())
            },
        ),
    )?;
    let (palette, owner, id) = (theme.clone(), context.clone(), prefix.to_owned());
    root.register_command(
        ctx,
        &gfx_ui::Command::new(
            format!("{prefix}.dynamic.append"),
            "Append rows",
            move |_| {
                for index in 60..63 {
                    push(
                        &handle,
                        &palette,
                        &owner,
                        &id,
                        index,
                        StateCell::new(Dimension::length(40.)),
                    )?;
                }
                Ok(())
            },
        ),
    )?;
    Ok(())
}
