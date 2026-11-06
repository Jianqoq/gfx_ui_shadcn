//! Shared authored inputs for native layout/interaction acceptance, not component implementation.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize},
    card::{
        Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardImage,
        CardProps, CardSectionProps, CardSize, CardTitle,
    },
    data::{Attributes, DataAttributes},
    gfx_ui::{
        self, Brush,
        build::Widget,
        elements::{DynChildId, DynChildren, DynChildrenHandle, Text},
        layout::StyleExt,
        prelude::*,
        text::{TextStyle, TextWeight},
        utils::brush::ImageBrush,
        var::State,
    },
    style::Style,
    theme::{FONT_FAMILY, Mode, Theme},
};
use serde_json::Value;
pub fn cases() -> Value {
    serde_json::from_str(include_str!("../../tests/fixtures/card-cases.json")).unwrap()
}
fn decorate<W: Widget + StyleExt>(widget: &mut W, node: &Value, prefix: &str) {
    widget.automation_id(format!("{prefix}-{}", node["id"].as_str().unwrap()));
    if node["hidden"].as_bool() == Some(true) {
        widget.visible(false);
    }
    if let Some(height) = node["height"].as_f64() {
        widget.height(px(height as f32));
    }
    if let Some(width) = node["width"].as_f64() {
        widget.width(px(width as f32));
    }
}

fn attributes(node: &Value) -> State<Attributes> {
    let mut attributes = Attributes::default();
    for (field, key) in [("slot", "slot"), ("dataSize", "size")] {
        if let Some(value) = node[field].as_str() {
            attributes = attributes.with(key, value);
        }
    }
    State::new(attributes)
}

fn children(
    handle: &DynChildrenHandle,
    node: &Value,
    theme: &Theme,
    prefix: &str,
) -> gfx_ui::errors::Result<()> {
    if let Some(nodes) = node["children"].as_array() {
        for node in nodes {
            append(handle, node, theme, prefix)?;
        }
    }
    Ok(())
}
pub fn append(
    handle: &DynChildrenHandle,
    node: &Value,
    theme: &Theme,
    prefix: &str,
) -> gfx_ui::errors::Result<DynChildId> {
    let kind = node["kind"].as_str().unwrap().to_owned();
    let node = node.clone();
    let theme = theme.clone();
    let prefix = prefix.to_owned();
    macro_rules! part {
        ($ty:ty $(, $props:expr)?) => {{
            let (id, _) = handle
                .push_with::<DataAttributes<$ty>, _>(move |host, ctx| {
                    host.configure(ctx, &attributes(&node))?;
                    let part = host.root.as_mut();
                    part.configure(ctx, &theme $(, $props)?)?;
                    decorate(part, &node, &prefix);
                    children(&part.root.handle(), &node, &theme, &prefix)
                })
                .map_err(anyhow::Error::from)?;
            Ok(id)
        }};
    }
    match kind.as_str() {
        "card" => part!(
            Card,
            CardProps {
                size: if node["size"] == "sm" {
                    CardSize::Sm
                } else {
                    CardSize::Default
                },
                spacing: node["spacing"].as_f64().map(|s| s as f32),
                ..Default::default()
            }
        ),
        "header" => part!(
            CardHeader,
            CardSectionProps {
                border: node["border"].as_bool().unwrap_or(false)
            }
        ),
        "footer" => part!(
            CardFooter,
            CardSectionProps {
                border: node["border"].as_bool().unwrap_or(false)
            }
        ),
        "title" => part!(CardTitle),
        "description" => part!(CardDescription),
        "action" => part!(CardAction),
        "content" => part!(CardContent),
        "button" => {
            let (id, _) = handle
                .push_with::<Button, _>(move |button, ctx| {
                    button.configure(
                        ctx,
                        &theme,
                        ButtonProps {
                            label: node["text"].as_str().unwrap(),
                            size: ButtonSize::Sm,
                            ..Default::default()
                        },
                        ButtonEvents::default(),
                    )?;
                    decorate(button.as_mut(), &node, &prefix);
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
            Ok(id)
        }
        "text" => {
            let (id, _) = handle
                .push_with::<Text, _>(move |text, _| {
                    let label = node["text"].as_str().unwrap();
                    text.text(label.to_owned()).accessible_name(label);
                    decorate(text.as_mut(), &node, &prefix);
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
            Ok(id)
        }
        "image" => {
            let (id, _) = handle
                .push_with::<CardImage, _>(move |image, ctx| {
                    image.configure(ctx, &theme)?;
                    image.width(pct(100.0));
                    image.root.color(Brush::Image(ImageBrush::from_rgba8(
                        1,
                        1,
                        vec![80, 150, 200, 255],
                    )?));
                    decorate(image.as_mut(), &node, &prefix);
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
            Ok(id)
        }
        "box" => {
            let (id, _) = handle
                .push_with::<DataAttributes<DynChildren>, _>(move |host, ctx| {
                    host.configure(ctx, &attributes(&node))?;
                    let root = host.root.as_mut();
                    root.display(gfx_ui::lib::taffy::Display::Block);
                    decorate(root, &node, &prefix);
                    children(&root.handle(), &node, &theme, &prefix)
                })
                .map_err(anyhow::Error::from)?;
            Ok(id)
        }
        other => Err(anyhow::anyhow!("unknown Card acceptance element {other}").into()),
    }
}
pub fn populate(root: &mut DynChildren, style: Style, group: &str) -> gfx_ui::errors::Result<()> {
    root.width(pct(100.0))
        .height(pct(100.0))
        .flex_direction(flex_row());
    let nodes = cases()[group]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("unknown Card acceptance group"))?
        .clone();
    for (prefix, mode) in [("light", Mode::Light), ("dark", Mode::Dark)] {
        let heading = format!("Card · {group}");
        let nodes = nodes.clone();
        let theme = Theme::new(mode, style);
        root.handle()
            .push_with::<DynChildren, _>(move |panel, ctx| {
                panel
                    .width(pct(50.0))
                    .height(pct(100.0))
                    .pad(px(24.0))
                    .flex_direction(flex_column())
                    .gap(px(24.0));
                panel.surface_mut().color(theme.tokens.get_val().background);
                ctx.provide_text_style(
                    panel.id(),
                    TextStyle {
                        family: Some(FONT_FAMILY),
                        font_size: Some(14.0),
                        line_height: Some(20.0),
                        weight: Some(TextWeight::NORMAL),
                        color: Some(Brush::Solid(theme.tokens.get_val().foreground)),
                        ..Default::default()
                    },
                )?;
                panel
                    .handle()
                    .push_with::<Text, _>(move |text, _| {
                        text.text(heading)
                            .font_size(16.0)
                            .line_height(24.0)
                            .weight(TextWeight::MEDIUM);
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                for node in &nodes {
                    append(&panel.handle(), node, &theme, prefix)?;
                }
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
    }
    Ok(())
}
