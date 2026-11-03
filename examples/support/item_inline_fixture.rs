//! Real inline anchors and mixed source spans inside the untouched native ItemDescription part.
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        lib::peniko::kurbo::Affine,
        macros::component,
        prelude::*,
        semantics::SemanticRole,
        text::{TextSpan, TextSpanStyle, TextStyle, TextWeight, TextWrap},
        var::{State, StateCell},
    },
    item::ItemDescription,
    prose::{InlineContent, InlineLink, InlineNode, InlineText, TextLinkEvents},
    theme::Theme,
};
use serde_json::Value;
#[component(hierarchy:root {description {inline} counter})]
pub struct Page {
    #[child]
    #[view_transform]
    pub root: Rect,
    #[child]
    pub description: ItemDescription,
    #[child]
    pub inline: InlineText,
    #[child]
    counter: Text,
    #[default(StateCell::new(0u32))]
    count: StateCell<u32>,
    #[default(State::new("0".to_owned()))]
    log: State<String>,
}
pub fn outline_viewport() -> Option<&'static str> {
    match std::env::var("SHADCN_OUTLINE").as_deref() {
        Ok("expanded") => Some("expanded"),
        Ok("source") => Some("source"),
        Ok("fractional") => Some("fractional"),
        _ => None,
    }
}
// Authored content scaling tests the shared outline path; it is not a monitor-DPI test.
pub fn outline_scale() -> anyhow::Result<f64> {
    match std::env::var("SHADCN_OUTLINE_SCALE").as_deref() {
        Err(_) | Ok("1") => Ok(1.),
        Ok("1.25") => Ok(1.25),
        Ok("2") => Ok(2.),
        _ => anyhow::bail!("Outline scale must be 1, 1.25 or 2"),
    }
}
pub fn configure_case(
    page: &mut Page,
    ctx: &mut BuildContext,
    theme: &Theme,
    name: &str,
) -> anyhow::Result<()> {
    let cases: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/inline-description-cases.json"
    ))?;
    let spec = cases
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["name"] == name)
        .ok_or_else(|| anyhow::anyhow!("unknown inline case {name}"))?;
    let outline = outline_viewport();
    page.root
        .width(px(760.))
        .height(px(540.))
        .pad_left(px(24.))
        .pad_top(px(24.))
        .flex_direction(flex_column())
        .color(theme.tokens.get_val().background);
    theme.provide_text_style(ctx, page.root.id())?;
    page.description.configure(ctx, theme)?;
    page.description
        .width(px(spec["width"].as_f64().unwrap() as f32))
        .automation_id("description");
    if let Some(height) = spec["height"].as_f64() {
        page.description.height(px(height as f32));
    }
    if outline.is_some() {
        page.root.translate(Affine::scale(outline_scale()?));
    }
    if outline == Some("fractional") {
        page.root.pad_left(px(24.25)).pad_top(px(24.5));
    }
    if matches!(outline, Some("expanded" | "fractional")) {
        page.description.height(px(200.));
    }
    let wrap = (spec["whiteSpace"] == "nowrap").then_some(TextWrap::None);
    if outline.is_some() || wrap.is_some() {
        ctx.provide_text_style(
            page.inline.id(),
            TextStyle {
                color: outline
                    .is_some()
                    .then_some(gfx_ui::Brush::Solid(gfx_ui::Color::TRANSPARENT)),
                wrap,
                ..Default::default()
            },
        )?;
    }
    let mut nodes = Vec::new();
    for (index, run) in spec["runs"].as_array().unwrap().iter().enumerate() {
        if run["break"] == true {
            nodes.push(InlineNode::Break);
            continue;
        }
        let mut span = TextSpan::new(run["text"].as_str().unwrap());
        let size = run["size"].as_f64().map(|value| value as f32);
        span.style = TextSpanStyle {
            font_size: size,
            line_height: size.map(|size| size * 1.5),
            weight: run["weight"].as_u64().map(|value| TextWeight(value as u16)),
            color: run["color"]
                .as_str()
                .map(|value| {
                    let value = u32::from_str_radix(value.trim_start_matches('#'), 16)?;
                    Ok::<_, anyhow::Error>(gfx_ui::Color::rgb(
                        (value >> 16) as u8,
                        (value >> 8) as u8,
                        value as u8,
                    ))
                })
                .transpose()?,
            ..Default::default()
        };
        if outline.is_some() {
            span.style.color = Some(gfx_ui::Color::TRANSPARENT);
        }
        let mut node = InlineNode::styled(span.text, span.style);
        if let Some(href) = run["link"].as_str() {
            node = InlineNode::Link(InlineLink {
                id: format!("link-{index}"),
                href: Some(href.to_owned()),
                accessible_name: None,
                children: vec![node],
            });
            if run["nested"] == true {
                node = InlineNode::Group(vec![node]);
            }
        }
        nodes.push(node);
    }
    let count = page.count.clone();
    let log = page.log.clone();
    page.inline.configure(
        ctx,
        theme,
        Some(&page.description.prose_context()),
        InlineContent::new(nodes)?,
        TextLinkEvents::new(move |_, _| {
            let next = count.get_val() + 1;
            count.set(next);
            log.set(next.to_string());
            Ok(())
        }),
    )?;
    // Counter is an automation-only transparent status; it contributes no reference-image ink.
    page.counter
        .text(&page.log)
        .accessible_name(&page.log)
        .semantic_role(SemanticRole::Status)
        .automation_id("count")
        .color(gfx_ui::Color::TRANSPARENT)
        .position(absolute())
        .inset_left(px(700.))
        .inset_top(px(500.))
        .width(px(1.))
        .height(px(1.));
    Ok(())
}
