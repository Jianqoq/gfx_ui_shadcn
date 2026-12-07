//! Shared authored inputs for native layout/interaction acceptance, not component implementation.
#[path = "card_container_fixture.rs"]
mod container_fixture;
#[path = "card_spacing_fixture.rs"]
mod spacing_fixture;
use container_fixture::ContainerDemo;
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize},
    card::{
        Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardImage,
        CardProps, CardSectionProps, CardSize, CardTitle,
    },
    data::{Attributes, DataAttributes},
    gfx_ui::{
        self, Brush,
        build::{BuildContext, Widget},
        elements::{DynChildId, DynChildren, DynChildrenHandle, Text},
        layout::StyleExt,
        prelude::*,
        semantics::{AutomationNode, AutomationSnapshot, SemanticRole},
        text::{Family, TextSpanStyle, TextStyle, TextWeight},
        utils::brush::ImageBrush,
        var::{State, StateCell},
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    prose::{InlineContent, InlineLink, InlineNode, InlineText, TextLinkEvents, TextNode},
    style::Style,
    theme::{FONT_FAMILY, Mode, Theme},
};
use serde_json::Value;
use spacing_fixture::SpacingDemo;
pub fn cases() -> Value {
    serde_json::from_str(include_str!("../../tests/fixtures/card-cases.json")).unwrap()
}
pub fn inline_anchor<'a>(snapshot: &'a AutomationSnapshot, id: &str) -> Option<&'a AutomationNode> {
    let (mode, part) = id.split_once('-')?;
    let group = if matches!(part, "inline-link" | "inline-placeholder") {
        "inline"
    } else {
        "direction"
    };
    let panel = snapshot
        .unique_node_by_automation_id(&format!("{mode}-{group}-panel"))?
        .id;
    snapshot.nodes.iter().find(|node| {
        let matches = match part {
            "inline-link" => node.role == SemanticRole::Link,
            "inline-placeholder" => {
                node.role == SemanticRole::Label && node.name.as_deref() == Some("status indicator")
            }
            _ => {
                node.role == SemanticRole::Link
                    && node.url.as_deref().and_then(|url| url.strip_prefix('#')) == Some(part)
            }
        };
        matches
            && std::iter::successors(node.parent, |id| snapshot.node(*id)?.parent)
                .any(|id| id == panel)
    })
}

fn decorate<W: Widget + StyleExt>(widget: &mut W, node: &Value, prefix: &str) {
    widget.automation_id(format!("{prefix}-{}", node["id"].as_str().unwrap()));
    if node["hidden"].as_bool() == Some(true) {
        widget.visible(false);
    }
    if let Some(height) = node["height"].as_f64() {
        widget.height(px(height as f32));
    }
    if node["width"] == "max-content" {
        widget.width(gfx_ui::lib::taffy::Dimension::max_content());
    } else if let Some(width) = node["width"].as_f64() {
        widget.width(px(width as f32));
    }
    if let Some(gap) = node["gap"].as_f64() {
        widget.gap(px(gap as f32));
    }
    if let Some(left) = node["marginLeft"].as_f64() {
        widget.margin_left(px(left as f32));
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

fn inline_nodes(
    nodes: &[Value],
    prefix: &str,
    weight: Option<TextWeight>,
) -> anyhow::Result<Vec<InlineNode>> {
    nodes
        .iter()
        .map(|piece| {
            if let Some(text) = piece.as_str() {
                return Ok(InlineNode::styled(
                    text,
                    TextSpanStyle {
                        weight,
                        ..Default::default()
                    },
                ));
            }
            let children = |weight| {
                let items = piece["children"]
                    .as_array()
                    .ok_or_else(|| anyhow::anyhow!("Missing inline children"))?;
                inline_nodes(items, prefix, weight)
            };
            Ok(match piece["kind"].as_str() {
                Some("strong") => InlineNode::Group(children(Some(TextWeight::BOLD))?),
                Some("break") => InlineNode::Break,
                Some("link") => InlineNode::Link(InlineLink {
                    id: format!("{prefix}-{}", piece["id"].as_str().unwrap()),
                    href: piece["href"].as_str().map(str::to_owned),
                    accessible_name: None,
                    children: children(weight)?,
                }),
                _ => anyhow::bail!("Invalid Card inline fixture"),
            })
        })
        .collect()
}

fn authored_family(node: &Value) -> Option<Family> {
    (node["font"] == "Arial").then_some(Family::Name("Arial"))
}

fn append_inline(
    handle: &DynChildrenHandle,
    node: &Value,
    theme: &Theme,
    prefix: &str,
    activations: &StateCell<u32>,
    paragraph: bool,
) -> gfx_ui::errors::Result<DynChildId> {
    let source = InlineContent::new(inline_nodes(
        node["inline"].as_array().unwrap(),
        prefix,
        None,
    )?)?;
    let theme = theme.clone();
    let prefix = prefix.to_owned();
    let node = node.clone();
    let activations = activations.clone();
    let (id, _) = handle
        .push_with::<InlineText, _>(move |text, ctx| {
            text.configure(
                ctx,
                &theme,
                None,
                source,
                TextLinkEvents::new(move |_, _| {
                    activations.set(activations.get_val() + 1);
                    Ok(())
                }),
            )?;
            if let Some(family) = authored_family(&node) {
                ctx.provide_text_style(
                    text.id(),
                    TextStyle {
                        family: Some(family),
                        ..Default::default()
                    },
                )?;
            }
            if paragraph {
                decorate(text.as_mut(), &node, &prefix);
            }
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    Ok(id)
}

fn children(
    handle: &DynChildrenHandle,
    node: &Value,
    theme: &Theme,
    prefix: &str,
    activations: &StateCell<u32>,
) -> gfx_ui::errors::Result<()> {
    if node["inline"].is_array() {
        append_inline(handle, node, theme, prefix, activations, false)?;
    }
    if let Some(nodes) = node["children"].as_array() {
        for node in nodes {
            append(handle, node, theme, prefix, activations)?;
        }
    }
    Ok(())
}

fn append(
    handle: &DynChildrenHandle,
    node: &Value,
    theme: &Theme,
    prefix: &str,
    activations: &StateCell<u32>,
) -> gfx_ui::errors::Result<DynChildId> {
    let kind = node["kind"].as_str().unwrap().to_owned();
    if kind == "inline" {
        return append_inline(handle, node, theme, prefix, activations, true);
    }
    let activations = activations.clone();
    let node = node.clone();
    let theme = theme.clone();
    let prefix = prefix.to_owned();
    let direction = match node["dir"].as_str() {
        Some("ltr") => Some(LayoutDirection::Ltr),
        Some("rtl") => Some(LayoutDirection::Rtl),
        _ => None,
    };
    macro_rules! part {
        ($ty:ty $(, $props:expr)?) => {{
            let configure = move |host: &mut DataAttributes<$ty>, ctx: &mut BuildContext| {
                host.configure(ctx, &attributes(&node))?;
                let part = host.root.as_mut();
                part.configure(ctx, &theme $(, $props)?)?;
                decorate(part, &node, &prefix);
                children(&part.root.handle(), &node, &theme, &prefix, &activations)
            };
            let (id, _) = if let Some(direction) = direction {
                handle.push_with::<LayoutDirectionProvider<DataAttributes<$ty>>, _>(
                    move |host, ctx| {
                        configure(host.root.as_mut(), ctx)?;
                        host.configure(ctx, direction)
                    },
                )
            } else {
                handle.push_with::<DataAttributes<$ty>, _>(move |host, ctx| configure(host.as_mut(), ctx))
            }.map_err(anyhow::Error::from)?;
            Ok(id)
        }};
    }
    match kind.as_str() {
        "container-demo" => Ok(handle
            .push_with::<ContainerDemo, _>(move |demo, ctx| {
                demo.configure(ctx, &theme, &node, &prefix)
            })
            .map_err(anyhow::Error::from)?
            .0),
        "spacing-demo" => Ok(handle
            .push_with::<SpacingDemo, _>(move |demo, ctx| {
                demo.configure(ctx, &theme, &node, &prefix)
            })
            .map_err(anyhow::Error::from)?
            .0),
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
                    if let Some(family) = authored_family(&node) {
                        text.family(family);
                    }
                    decorate(text.as_mut(), &node, &prefix);
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
            Ok(id)
        }
        "raw-text" => {
            let (id, _) = handle
                .push_with::<TextNode, _>(move |text, _| {
                    text.set_text(node["text"].as_str().unwrap())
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
                    children(&root.handle(), &node, &theme, &prefix, &activations)
                })
                .map_err(anyhow::Error::from)?;
            Ok(id)
        }
        other => Err(anyhow::anyhow!("unknown Card acceptance element {other}").into()),
    }
}
pub fn group_nodes(group: &str) -> anyhow::Result<Vec<Value>> {
    if group == "raster" {
        return Ok(serde_json::from_str(include_str!(
            "../../tests/fixtures/card-raster-cases.json"
        ))?);
    }
    cases()[group]
        .as_array()
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("unknown Card acceptance group {group}"))
}

pub fn populate(root: &mut DynChildren, style: Style, group: &str) -> gfx_ui::errors::Result<()> {
    root.width(pct(100.0))
        .height(pct(100.0))
        .flex_direction(flex_row());
    let nodes = group_nodes(group)?;
    for (prefix, mode) in [("light", Mode::Light), ("dark", Mode::Dark)] {
        let heading = format!("Card · {group}");
        let link_panel =
            matches!(group, "inline" | "direction").then(|| format!("{prefix}-{group}-panel"));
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
                let activations = StateCell::new(0u32);
                if let Some(id) = link_panel {
                    panel.automation_id(id).semantic_value(&activations);
                }
                ctx.provide_text_style(
                    panel.id(),
                    TextStyle {
                        family: Some(FONT_FAMILY),
                        font_size: Some(14.0),
                        line_height: Some(20.0.into()),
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
                    append(&panel.handle(), node, &theme, prefix, &activations)?;
                }
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
    }
    Ok(())
}
