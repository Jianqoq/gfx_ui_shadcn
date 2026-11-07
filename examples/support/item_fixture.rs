use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    data::{Attributes, DataAttributes},
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{DynChildren, DynSlot, Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        utils::brush::ImageBrush,
        var::{State, StateCell},
    },
    item::*,
    separator::Orientation,
    theme::Theme,
};
use serde_json::Value;
#[path = "item_fixture/content.rs"]
mod content;
#[path = "item_fixture/parts.rs"]
mod parts;
#[path = "item_fixture/row.rs"]
mod row;
use content::*;
use parts::*;
fn increment(count: &State<String>) -> anyhow::Result<()> {
    let next = count.get_ref().parse::<usize>()? + 1;
    count.set(next.to_string());
    Ok(())
}
fn size(value: Option<&str>) -> ItemSize {
    match value {
        Some("xs") => ItemSize::Xs,
        Some("sm") => ItemSize::Sm,
        _ => ItemSize::Default,
    }
}
fn media_variant(value: Option<&str>) -> ItemMediaVariant {
    match value {
        Some("image") => ItemMediaVariant::Image,
        Some("default") => ItemMediaVariant::Default,
        _ => ItemMediaVariant::Icon,
    }
}
pub fn cases() -> Vec<Value> {
    serde_json::from_str(include_str!("../../tests/fixtures/item-cases.json")).unwrap()
}
pub fn populate(
    root: &mut DynChildren,
    theme: &Theme,
    spec: Value,
    command_owner: gfx_ui::ids::ElementId,
) -> anyhow::Result<()> {
    let theme = theme.clone();
    root.handle()
        .push_with::<Page, _>(move |page, ctx| {
            page.root
                .width(px(spec["width"].as_f64().unwrap_or(480.) as f32))
                .flex_direction(flex_column());
            page.root.configure(
                ctx,
                &State::new(if spec["dropdown"] == true {
                    Attributes::default().with("slot", "dropdown-menu-content")
                } else {
                    Attributes::default()
                }),
            )?;
            ctx.provide_text_style(
                page.root.id(),
                gfx_ui::text::TextStyle {
                    font_size: Some(14.),
                    line_height: Some(20.0.into()),
                    ..Default::default()
                },
            )?;
            page.group.configure(ctx, &theme)?;
            page.group.automation_id("group");
            let count = State::new("0".to_owned());
            page.root.semantic_value(&count).automation_id("item-state");
            if spec["standalone"] == true {
                standalone(page, &theme)?;
            } else {
                let palette = theme.clone();
                let s = spec.clone();
                let counter = count.clone();
                page.group
                    .root
                    .handle()
                    .push_with::<Row, _>(move |row, ctx| {
                        row.configure(ctx, &palette, &s, command_owner, &counter)
                    })
                    .map_err(anyhow::Error::from)?;
                if let Some(group_size) = spec["groupSize"].as_str() {
                    let palette = theme.clone();
                    let sz = size(Some(group_size));
                    page.group
                        .root
                        .handle()
                        .push_with::<ItemSeparator, _>(move |part, ctx| {
                            part.configure(ctx, &palette, Orientation::Horizontal)?;
                            part.automation_id("separator");
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                    let palette = theme.clone();
                    page.group
                        .root
                        .handle()
                        .push_with::<Second, _>(move |part, ctx| {
                            part.root.configure(
                                ctx,
                                &palette,
                                ItemProps {
                                    size: sz,
                                    ..Default::default()
                                },
                                ItemEvents::default(),
                            )?;
                            part.root.automation_id("second-item");
                            part.content.configure(ctx, &palette)?;
                            part.title.root.configure(ctx, &palette)?;
                            part.title.text.text("Another item".to_owned());
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                }
            }
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    Ok(())
}
