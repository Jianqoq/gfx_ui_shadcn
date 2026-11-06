//! A native consumer of the same live spacing and edge-to-edge Card sample as Chromium.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    card::{
        Card, CardContent, CardDescription, CardFooter, CardHeader, CardProps, CardSectionProps,
        CardSize, CardSpacing, CardTitle,
    },
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{DynChildren, Rect, Text},
        layout::StyleExt,
        lib::taffy::{Display, JustifyContent, LengthPercentage, LengthPercentageAuto},
        macros::component,
        prelude::*,
        var::{DerivedCell, StateCell},
    },
    theme::Theme,
};
use serde_json::Value;

#[component(hierarchy:root {
    controls
    card {
        header { title { title_text } description { description_text } }
        content { sheet { body } }
        footer { accept }
    }
})]
pub(super) struct SpacingDemo {
    #[child]
    root: Rect,
    #[child]
    controls: DynChildren,
    #[child]
    card: Card,
    #[child]
    header: CardHeader,
    #[child]
    title: CardTitle,
    #[child]
    title_text: Text,
    #[child]
    description: CardDescription,
    #[child]
    description_text: Text,
    #[child]
    content: CardContent,
    #[child]
    sheet: Rect,
    #[child]
    body: Text,
    #[child]
    footer: CardFooter,
    #[child]
    accept: Button,
    #[default(None)]
    padding: Option<DerivedCell<LengthPercentage>>,
    #[default(None)]
    bleed: Option<DerivedCell<LengthPercentageAuto>>,
}

impl SpacingDemo {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        node: &Value,
        prefix: &str,
    ) -> gfx_ui::errors::Result<()> {
        let source = StateCell::new(CardSpacing::default());
        self.card.configure(
            ctx,
            theme,
            CardProps {
                size: if prefix == "dark" {
                    CardSize::Sm
                } else {
                    CardSize::Default
                },
                spacing_source: Some(&source),
                ..Default::default()
            },
        )?;
        let border = CardSectionProps { border: true };
        self.header.configure(ctx, theme, border)?;
        self.title.configure(ctx, theme)?;
        self.description.configure(ctx, theme)?;
        self.content.configure(ctx, theme)?;
        self.footer.configure(ctx, theme, border)?;
        self.footer.justify_content(JustifyContent::FLEX_END);
        self.title_text
            .text(node["title"].as_str().unwrap().to_owned());
        self.description_text
            .text(node["description"].as_str().unwrap().to_owned());
        self.body.text(node["body"].as_str().unwrap().to_owned());
        self.accept.configure(
            ctx,
            theme,
            ButtonProps {
                label: node["accept"].as_str().unwrap(),
                size: ButtonSize::Sm,
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;

        let id = |name: &str| format!("{prefix}-spacing-{name}");
        self.root
            .width(px(node["width"].as_f64().unwrap() as f32))
            .flex_direction(flex_column())
            .gap(px(16.0))
            .automation_id(id("scene"));
        self.controls
            .flex_direction(flex_row())
            .gap(px(6.0))
            .automation_id(id("controls"));
        self.card.automation_id(id("card"));
        self.header.automation_id(id("header"));
        self.title.automation_id(id("title"));
        self.description.automation_id(id("description"));
        self.content.automation_id(id("content"));
        self.sheet.automation_id(id("sheet"));
        self.body.automation_id(id("body"));
        self.footer.automation_id(id("footer"));
        self.accept.automation_id(id("accept"));

        let spacing = self.content.resolved_spacing();
        let inset = spacing.clone();
        let padding = DerivedCell::computed_eq([spacing.dependency()], move || {
            LengthPercentage::length(inset.get_val())
        });
        let bleed = DerivedCell::computed_eq([spacing.dependency()], move || {
            LengthPercentageAuto::length(-spacing.get_val())
        });
        self.content.margin_bottom(&bleed);
        self.sheet
            .display(Display::Block)
            .margin_left(&bleed)
            .margin_right(&bleed)
            .pad_left(&padding)
            .pad_right(&padding)
            .pad_top(px(12.0))
            .pad_bottom(px(12.0))
            .color(theme.tokens.get_val().muted);
        self.padding = Some(padding);
        self.bleed = Some(bleed);

        let presets = std::iter::once(None).chain(
            node["presets"]
                .as_array()
                .unwrap()
                .iter()
                .map(|value| Some(value.as_u64().unwrap())),
        );
        for preset in presets {
            let (key, label, spacing) = match preset {
                Some(pixels) => (
                    pixels.to_string(),
                    format!("{pixels}px"),
                    CardSpacing::pixels(pixels as f32)?,
                ),
                None => (
                    "theme".to_owned(),
                    "Theme".to_owned(),
                    CardSpacing::default(),
                ),
            };
            let automation_id = id(&key);
            let theme = theme.clone();
            let source = source.clone();
            self.controls
                .handle()
                .push_with::<Button, _>(move |button, ctx| {
                    button.configure(
                        ctx,
                        &theme,
                        ButtonProps {
                            label: &label,
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            ..Default::default()
                        },
                        ButtonEvents::new(move |_| {
                            source.set_if_changed(spacing);
                            Ok(())
                        }),
                    )?;
                    button.automation_id(automation_id);
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
        }
        Ok(())
    }
}
