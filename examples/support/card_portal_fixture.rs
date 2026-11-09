use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    card::*,
    dialog::DialogPortal,
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::{State, StateCell},
    },
    theme::Theme,
};
#[component(hierarchy:root {
 title {caption} description {description_text} action {action_text} footer {footer_text}
 inner {inner_header {inner_title {inner_caption}} inner_content {inner_text} inner_footer {inner_footer_text}}
})]
pub struct Floating {
    #[child]
    pub root: Rect,
    #[child]
    pub title: CardTitle,
    #[child]
    pub caption: Text,
    #[child]
    pub description: CardDescription,
    #[child]
    pub description_text: Text,
    #[child]
    pub action: CardAction,
    #[child]
    pub action_text: Text,
    #[child]
    pub footer: CardFooter,
    #[child]
    pub footer_text: Text,
    #[child]
    pub inner: Card,
    #[child]
    pub inner_header: CardHeader,
    #[child]
    pub inner_title: CardTitle,
    #[child]
    pub inner_caption: Text,
    #[child]
    pub inner_content: CardContent,
    #[child]
    pub inner_text: Text,
    #[child]
    pub inner_footer: CardFooter,
    #[child]
    pub inner_footer_text: Text,
}
#[component(hierarchy:root {card {header {title {caption} portal} content {copy}} controls {default small spacing_button}}, after_prepare:record_metrics)]
pub struct Host {
    #[child]
    pub root: Rect,
    #[child]
    pub card: Card,
    #[child]
    pub header: CardHeader,
    #[child]
    pub title: CardTitle,
    #[child]
    pub caption: Text,
    #[child]
    pub portal: DialogPortal<Floating>,
    #[child]
    pub content: CardContent,
    #[child]
    pub copy: Text,
    #[child]
    pub controls: Rect,
    #[child]
    pub default: Button,
    #[child]
    pub small: Button,
    #[child]
    pub spacing_button: Button,
    #[default(StateCell::new(CardSize::Default))]
    pub size: StateCell<CardSize>,
    #[default(StateCell::new(CardSpacing::default()))]
    pub spacing: StateCell<CardSpacing>,
    #[default(State::new(String::new()))]
    metrics: State<String>,
}

impl Host {
    pub fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> anyhow::Result<()> {
        theme.provide_window_text_style(ctx)?;
        ctx.provide_window_text_style(gfx_ui::text::TextStyle {
            font_size: Some(14.),
            line_height: Some(20.0.into()),
            ..Default::default()
        })?;
        self.root
            .color(theme.tokens.get_val().background)
            .width(px(900.))
            .height(px(600.))
            .display(flex())
            .flex_direction(flex_column())
            .align_items(align_start())
            .pad_top(px(24.))
            .pad_left(px(24.))
            .pad_right(px(24.))
            .pad_bottom(px(24.));
        let size = self.size.clone();
        let spacing = self.spacing.clone();
        self.card.configure(
            ctx,
            theme,
            CardProps {
                size_source: Some(&size),
                spacing_source: Some(&spacing),
                ..Default::default()
            },
        )?;
        self.card.width(px(320.)).automation_id("card");
        self.header
            .configure(ctx, theme, CardSectionProps::default())?;
        self.header.automation_id("header");
        self.title.configure(ctx, theme)?;
        self.caption.text("Source card".to_owned());
        self.title.automation_id("title");
        self.content.configure(ctx, theme)?;
        self.content.automation_id("content");
        self.copy.text("Source content".to_owned());
        self.portal
            .configure_viewport(Some(&StateCell::new((900., 600.))));
        let body = &mut self.portal.content;
        body.root.automation_id("portal");
        body.root
            .position(absolute())
            .inset_left(px(450.))
            .inset_top(px(72.))
            .width(px(360.))
            .height(gfx_ui::lib::taffy::Dimension::auto())
            .display(flex())
            .flex_direction(flex_column())
            .gap(px(8.));
        body.title.configure(ctx, theme)?;
        body.caption.text("Floating title".to_owned());
        body.description.configure(ctx, theme)?;
        body.description_text
            .text("Outside the source Card".to_owned());
        body.action.configure(ctx, theme)?;
        body.action_text.text("Floating action".to_owned());
        body.footer
            .configure(ctx, theme, CardSectionProps::default())?;
        body.footer_text.text("Floating footer".to_owned());
        body.inner.configure(ctx, theme, CardProps::default())?;
        body.inner_header
            .configure(ctx, theme, CardSectionProps::default())?;
        body.inner_title.configure(ctx, theme)?;
        body.inner_caption.text("Nested card".to_owned());
        body.inner_content.configure(ctx, theme)?;
        body.inner_text.text("Independent content".to_owned());
        body.inner_footer
            .configure(ctx, theme, CardSectionProps::default())?;
        body.inner_footer_text.text("Independent footer".to_owned());
        body.title.automation_id("floating-title");
        body.description.automation_id("floating-description");
        body.action.automation_id("floating-action");
        body.footer.automation_id("floating-footer");
        body.inner.automation_id("inner-card");
        body.inner_header.automation_id("inner-header");
        body.inner_title.automation_id("inner-title");
        body.inner_footer.automation_id("inner-footer");

        self.root
            .automation_id("metrics")
            .semantic_value(&self.metrics);
        self.controls
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(350.))
            .display(flex())
            .gap(px(16.));
        for (button, id, label, phase) in [
            (&mut self.default, "default", "Default", "default"),
            (&mut self.small, "small", "Small", "small"),
            (&mut self.spacing_button, "spacing", "Spacing 32", "spacing"),
        ] {
            let size = self.size.clone();
            let spacing = self.spacing.clone();
            button.configure(
                ctx,
                theme,
                ButtonProps {
                    label,
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    ..Default::default()
                },
                ButtonEvents::new(move |_| {
                    match phase {
                        "default" => {
                            size.set(CardSize::Default);
                            spacing.set(CardSpacing::default());
                        }
                        "small" => {
                            size.set(CardSize::Sm);
                            spacing.set(CardSpacing::default());
                        }
                        _ => spacing.set(CardSpacing::pixels(32.)?),
                    }
                    Ok(())
                }),
            )?;
            button.automation_id(id);
        }
        Ok(())
    }
    fn record_metrics(&mut self, _: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.metrics.set_if_changed(
            serde_json::json!({
                "footer_spacing": self.portal.content.footer.resolved_spacing().get_val(),
                "title_font_size": self.portal.content.caption.get_font_size(),
                "inner_title_font_size": self.portal.content.inner_caption.get_font_size()
            })
            .to_string(),
        );
        Ok(())
    }
}
