use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    card::{
        Card, CardContent, CardDescription, CardFooter, CardHeader, CardProps, CardSectionProps,
        CardTitle,
    },
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        lib::cosmic_text::Align,
        macros::component,
        prelude::*,
        semantics::{AutomationValue, SemanticValue},
        text::{TextAlign, TextStyle},
        var::{State, StateCell},
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    theme::Theme,
};
#[component(hierarchy:root {controls {center left right clear ltr} parent {card {header {title {heading} description {copy}} content {body} footer {note}}}}, after_prepare:record_metrics)]
pub struct Scene {
    #[child]
    pub root: Rect,
    #[child]
    pub controls: Rect,
    #[child]
    pub center: Button,
    #[child]
    pub left: Button,
    #[child]
    pub right: Button,
    #[child]
    pub clear: Button,
    #[child]
    pub ltr: Button,
    #[child]
    pub parent: LayoutDirectionProvider<Rect>,
    #[child]
    pub card: Card,
    #[child]
    pub header: CardHeader,
    #[child]
    pub title: CardTitle,
    #[child]
    pub heading: Text,
    #[child]
    pub description: CardDescription,
    #[child]
    pub copy: Text,
    #[child]
    pub content: CardContent,
    #[child]
    pub body: Text,
    #[child]
    pub footer: CardFooter,
    #[child]
    pub note: Text,
    #[default(State::new(String::new()))]
    metrics: State<String>,
}
impl Scene {
    fn record_metrics(&mut self, _: &BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        // Child preparation resolves the actual buffer attributes; final painted ink is checked
        // independently from screenshots, outside the pre-layout geometry-readiness boundary.
        let rows: Vec<_> = [
            ("title", &self.heading),
            ("description", &self.copy),
            ("content", &self.body),
            ("footer", &self.note),
        ]
        .into_iter()
        .map(|(part, text)| {
            let buffer = text.get_buffer();
            let align = match buffer.lines.first().and_then(|line| line.align()) {
                Some(Align::Left) => "left",
                Some(Align::Right) => "right",
                Some(Align::Center) => "center",
                _ => "auto",
            };
            serde_json::json!({"part":part,"align":align,"font_size":text.get_font_size()})
        })
        .collect();
        self.metrics
            .set_if_changed(serde_json::Value::Array(rows).to_string());
        Ok(())
    }
    pub fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> anyhow::Result<()> {
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .gap(px(16.))
            .flex_direction(flex_column())
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;
        let metrics = self.metrics.clone();
        self.root
            .automation_id("metrics")
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(metrics.get_ref().clone())
            }));
        self.controls.gap(px(8.)).flex_direction(flex_row());
        let direction = StateCell::new(LayoutDirection::Rtl);
        let alignment = State::new(TextStyle {
            align: Some(TextAlign::Center),
            ..Default::default()
        });
        self.parent.configure(ctx, &direction)?;
        self.parent
            .width(pct(100.))
            .display(gfx_ui_shadcn::gfx_ui::lib::taffy::Display::Block);
        ctx.provide_text_style(self.parent.id(), &alignment)?;
        for (button, id, label, align) in [
            (
                &mut self.center,
                "center",
                "Center",
                Some(TextAlign::Center),
            ),
            (&mut self.left, "left", "Left", Some(TextAlign::Left)),
            (&mut self.right, "right", "Right", Some(TextAlign::Right)),
            (&mut self.clear, "clear", "Default", None),
        ] {
            let input = alignment.clone();
            button.configure(
                ctx,
                theme,
                ButtonProps {
                    label,
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    ..Default::default()
                },
                ButtonEvents::new(move |_| {
                    input.update(|style| style.align = align);
                    Ok(())
                }),
            )?;
            button.automation_id(id);
        }
        self.ltr.configure(
            ctx,
            theme,
            ButtonProps {
                label: "LTR",
                size: ButtonSize::Sm,
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                direction.set(LayoutDirection::Ltr);
                Ok(())
            }),
        )?;
        self.ltr.automation_id("ltr");
        self.card.configure(ctx, theme, CardProps::default())?;
        self.header
            .configure(ctx, theme, CardSectionProps::default())?;
        self.title.configure(ctx, theme)?;
        self.description.configure(ctx, theme)?;
        self.content.configure(ctx, theme)?;
        self.footer
            .configure(ctx, theme, CardSectionProps::default())?;
        for (widget, id) in [
            (&mut self.card.root, "card"),
            (&mut self.header.root, "header"),
            (&mut self.title.root, "title"),
            (&mut self.description.root, "description"),
            (&mut self.content.root, "content"),
            (&mut self.footer.root, "footer"),
        ] {
            widget.automation_id(id);
        }
        for (text, id, caption) in [
            (&mut self.heading, "title-text", "Custom alignment"),
            (
                &mut self.copy,
                "description-text",
                "Native Card composition",
            ),
            (&mut self.body, "content-text", "Content follows parent"),
            (&mut self.note, "footer-text", "Footer follows parent"),
        ] {
            text.width(pct(100.))
                .text(caption.to_owned())
                .automation_id(id);
        }
        Ok(())
    }
}
