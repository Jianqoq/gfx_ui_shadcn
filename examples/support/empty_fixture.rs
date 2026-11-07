//! Authored Empty trees shared with the installed official browser scene.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize},
    empty::{
        Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaProps,
        EmptyMediaVariant, EmptyTitle,
    },
    gfx_ui::{
        self,
        build::Widget,
        elements::{DynChildren, DynChildrenHandle, Rect, Svg, Text},
        layout::StyleExt,
        prelude::*,
        text::{TextStyle, TextWeight},
    },
    style::Style,
    theme::{FONT_FAMILY, Mode, Theme},
};
use serde_json::Value;
const FOLDER: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9l-.81-1.2A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg>"#;
pub fn cases() -> Value {
    serde_json::from_str(include_str!("../../tests/fixtures/empty-cases.json")).unwrap()
}
fn decorate<W: Widget + StyleExt>(widget: &mut W, node: &Value, prefix: &str) {
    widget.automation_id(format!("{prefix}-{}", node["id"].as_str().unwrap()));
    if let Some(height) = node["height"].as_f64() {
        widget.height(px(height as f32));
    }
    if let Some(width) = node["width"].as_f64() {
        widget.width(px(width as f32));
    }
}
fn children(
    handle: &DynChildrenHandle,
    node: &Value,
    theme: &Theme,
    prefix: &str,
) -> gfx_ui::errors::Result<()> {
    if let Some(children) = node["children"].as_array() {
        for child in children {
            append(handle, child, theme, prefix)?;
        }
    }
    Ok(())
}
fn append(
    handle: &DynChildrenHandle,
    node: &Value,
    theme: &Theme,
    prefix: &str,
) -> gfx_ui::errors::Result<()> {
    let node = node.clone();
    let theme = theme.clone();
    let prefix = prefix.to_owned();
    macro_rules! part {($ty:ty $(,$props:expr)?)=>{{
        handle.push_with::<$ty,_>(move |part,ctx| {
            part.configure(ctx,&theme $(,$props)?)?;
            decorate(part.as_mut(),&node,&prefix);
            children(&part.root.handle(),&node,&theme,&prefix)
        }).map_err(anyhow::Error::from)?;
    }}}
    match node["kind"].as_str().unwrap() {
        "empty" => part!(Empty),
        "header" => part!(EmptyHeader),
        "title" => part!(EmptyTitle),
        "description" => part!(EmptyDescription),
        "content" => part!(EmptyContent),
        "media" => part!(
            EmptyMedia,
            EmptyMediaProps {
                variant: if node["variant"] == "icon" {
                    EmptyMediaVariant::Icon
                } else {
                    EmptyMediaVariant::Default
                },
                ..Default::default()
            }
        ),
        "button" => {
            handle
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
        }
        "text" => {
            handle
                .push_with::<Text, _>(move |text, _| {
                    let label = node["text"].as_str().unwrap();
                    text.text(label.to_owned()).accessible_name(label);
                    decorate(text.as_mut(), &node, &prefix);
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
        }
        "image" => {
            handle
                .push_with::<Rect, _>(move |image, _| {
                    image.color(gfx_ui::Color::rgb(80, 150, 200));
                    decorate(image.as_mut(), &node, &prefix);
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
        }
        "icon" => {
            handle
                .push_with::<Svg, _>(move |icon, _| {
                    icon.data(FOLDER)?;
                    let size = if theme.style.get_val() == Style::Nova {
                        16.0
                    } else {
                        24.0
                    };
                    icon.width(px(size))
                        .height(px(size))
                        .current_color(theme.tokens.get_val().foreground);
                    decorate(icon.as_mut(), &node, &prefix);
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
        }
        other => return Err(anyhow::anyhow!("unknown Empty fixture node {other}").into()),
    }
    Ok(())
}
pub fn populate(root: &mut DynChildren, style: Style) -> gfx_ui::errors::Result<()> {
    root.width(pct(100.0))
        .height(pct(100.0))
        .flex_direction(flex_row());
    for (prefix, mode) in [("light", Mode::Light), ("dark", Mode::Dark)] {
        let theme = Theme::new(mode, style);
        root.handle()
            .push_with::<DynChildren, _>(move |panel, ctx| {
                panel
                    .width(pct(50.0))
                    .height(pct(100.0))
                    .pad(px(24.0))
                    .flex_direction(flex_column())
                    .gap(px(16.0));
                panel.surface_mut().color(theme.tokens.get_val().background);
                ctx.provide_text_style(
                    panel.id(),
                    TextStyle {
                        family: Some(FONT_FAMILY),
                        color: Some(gfx_ui::Brush::Solid(theme.tokens.get_val().foreground)),
                        font_size: Some(14.0),
                        line_height: Some(20.0.into()),
                        weight: Some(TextWeight::NORMAL),
                        ..Default::default()
                    },
                )?;
                panel
                    .handle()
                    .push_with::<Text, _>(|text, _| {
                        text.text("Empty states".to_owned())
                            .font_size(16.0)
                            .line_height(24.0)
                            .weight(TextWeight::MEDIUM);
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                for node in cases().as_array().unwrap() {
                    append(&panel.handle(), node, &theme, prefix)?;
                }
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
    }
    Ok(())
}
