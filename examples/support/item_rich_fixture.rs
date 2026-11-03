//! A real mixed-font ItemDescription, authored through the shared native rich-text source.
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        text::{RichText, TextSpan, TextSpanStyle, TextWeight, TextWrap},
    },
    item::ItemDescription,
    theme::Theme,
};
use serde_json::Value;
#[component(hierarchy:root {description {text}})]
pub struct Page {
    #[child]
    pub root: Rect,
    #[child]
    pub description: ItemDescription,
    #[child]
    pub text: Text,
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
        .unwrap();
    page.root
        .width(px(760.))
        .height(px(540.))
        .pad_left(px(24.))
        .pad_top(px(24.))
        .flex_direction(flex_column());
    page.root.color(theme.tokens.get_val().background);
    theme.provide_text_style(ctx, page.root.id())?;
    page.description.configure(ctx, theme)?;
    page.description
        .width(px(spec["width"].as_f64().unwrap() as f32))
        .automation_id("description");
    if let Some(height) = spec["height"].as_f64() {
        page.description.height(px(height as f32));
    }
    if spec["whiteSpace"] == "nowrap" {
        page.text.wrap(TextWrap::None);
    }
    let spans = spec["runs"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(|(index, run)| {
            anyhow::ensure!(
                run["link"].is_null(),
                "inline links require their own native semantic owners"
            );
            let mut span = TextSpan::new(if run["break"] == true {
                "\n"
            } else {
                run["text"].as_str().unwrap()
            });
            span.metadata = index + 1;
            let size = run["size"].as_f64().map(|value| value as f32);
            span.style = TextSpanStyle {
                font_size: size,
                line_height: size.map(|value| value * 1.5),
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
            Ok::<_, anyhow::Error>(span)
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    page.text.rich_text(RichText::new(spans)?);
    Ok(())
}
