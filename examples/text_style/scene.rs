use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    card::{
        Card, CardContent, CardDescription, CardHeader, CardProps, CardSectionProps, CardSize,
        CardTitle,
    },
    gfx_ui::{
        Brush, Color,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        lib::cosmic_text::Family as BufferFamily,
        macros::component,
        prelude::*,
        semantics::{AutomationValue, SemanticValue},
        text::{Family, TextColorReading, TextColorScope, TextStyle, TextWeight},
        var::{Derived, State, StateCell},
    },
    label::{Label, LabelProps},
    theme::{Mode, Theme},
};
#[component(hierarchy:root {controls {apply reset palette size} card {header {title {heading} description {copy}} content {label}}},after_prepare:record_metrics)]
pub struct Scene {
    #[child]
    pub root: Rect,
    #[child]
    pub controls: Rect,
    #[child]
    pub apply: Button,
    #[child]
    pub reset: Button,
    #[child]
    pub palette: Button,
    #[child]
    pub size: Button,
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
    pub label: Label,
    #[default(State::new(String::new()))]
    metrics: State<String>,
    #[default(Vec::new())]
    colors: Vec<TextColorReading>,
}
impl Scene {
    pub fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> anyhow::Result<()> {
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .gap(px(16.))
            .flex_direction(flex_column());
        let tokens = theme.tokens.clone();
        self.root
            .color(Derived::computed_eq([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().background)
            }));
        theme.provide_text_style(ctx, self.id())?;
        let metrics = self.metrics.clone();
        self.root
            .automation_id("metrics")
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(metrics.get_ref().clone())
            }));
        self.controls.gap(px(8.)).flex_direction(flex_row());
        let card_size = StateCell::new(CardSize::Default);
        self.card.configure(
            ctx,
            theme,
            CardProps {
                size_source: Some(&card_size),
                ..Default::default()
            },
        )?;
        self.header
            .configure(ctx, theme, CardSectionProps::default())?;
        self.title.configure(ctx, theme)?;
        self.description.configure(ctx, theme)?;
        self.content.configure(ctx, theme)?;
        self.heading
            .width(pct(100.))
            .text("Account settings".to_owned())
            .automation_id("title-text");
        self.copy
            .width(pct(100.))
            .text("Only the supplied properties change.".to_owned());
        self.label.configure(
            ctx,
            theme,
            LabelProps {
                text: "Notifications",
                ..Default::default()
            },
        )?;
        self.label.width(pct(100.));
        self.label.text.width(pct(100.)).automation_id("label-text");
        for (widget, id) in [
            (&mut self.card.root, "card"),
            (&mut self.header.root, "header"),
            (&mut self.title.root, "title"),
            (&mut self.description.root, "description"),
            (&mut self.content.root, "content"),
        ] {
            widget.automation_id(id);
        }
        self.label.automation_id("label");
        // The same sparse source can style independent owners without copying either recipe.
        let custom = StateCell::new(false);
        let size_step = StateCell::new(0u8);
        let (chosen_custom, chosen_size) = (custom.clone(), size_step.clone());
        let authored =
            Derived::computed_eq([custom.dependency(), size_step.dependency()], move || {
                let step = chosen_size.get_val();
                let custom = chosen_custom.get_val();
                TextStyle {
                    font_size: match step {
                        1 | 5 => Some(18.),
                        2 | 3 => Some(24.),
                        _ => None,
                    },
                    family: custom.then_some(Family::Serif),
                    weight: custom.then_some(TextWeight::BOLD),
                    color: custom.then_some(Brush::Solid(Color::rgb(20, 60, 180))),
                    ..Default::default()
                }
            });
        // Each provider owns a clone of the shared producer, not only its current state.
        ctx.provide_text_style(self.title.id(), authored.clone())?;
        ctx.provide_text_style(self.label.id(), authored)?;
        let chosen_size = size_step.clone();
        let child = Derived::computed_eq([size_step.dependency()], move || TextStyle {
            font_size: (chosen_size.get_val() == 3).then_some(28.),
            ..Default::default()
        });
        ctx.provide_text_style(self.heading.id(), child.clone())?;
        ctx.provide_text_style(self.label.text.id(), child)?;
        self.colors = vec![
            ctx.text_color_reader(self.title.id(), TextColorScope::SelfAndAncestors)?,
            ctx.text_color_reader(self.label.id(), TextColorScope::SelfAndAncestors)?,
        ];
        for (button, id, caption) in [
            (&mut self.apply, "apply", "Customize"),
            (&mut self.reset, "reset", "Reset"),
            (&mut self.palette, "palette", "Theme"),
            (&mut self.size, "size", "Size"),
        ] {
            let chosen_custom = custom.clone();
            let chosen_size = size_step.clone();
            let card_size = card_size.clone();
            let selected = theme.clone();
            button.configure(
                ctx,
                theme,
                ButtonProps {
                    label: caption,
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    ..Default::default()
                },
                ButtonEvents::new(move |_| {
                    match id {
                        "apply" => chosen_custom.set(true),
                        "reset" => chosen_custom.set(false),
                        "size" => {
                            let step = (chosen_size.get_val() + 1) % 7;
                            chosen_size.set(step);
                            card_size.set_if_changed(if matches!(step, 4 | 5) {
                                CardSize::Sm
                            } else {
                                CardSize::Default
                            });
                        }
                        _ => selected.set_mode(if selected.tokens.get_val().mode == Mode::Light {
                            Mode::Dark
                        } else {
                            Mode::Light
                        }),
                    }
                    Ok(())
                }),
            )?;
            button.automation_id(id);
        }
        Ok(())
    }
    fn record_metrics(&mut self, ctx: &BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        let mut rows = Vec::new();
        for ((part, text), reading) in [("title", &self.heading), ("label", &self.label.text)]
            .into_iter()
            .zip(&self.colors)
        {
            reading.prepare(ctx)?;
            let buffer = text.get_buffer();
            let attrs = buffer.lines[0].attrs_list().defaults();
            let face_name = match attrs.family {
                BufferFamily::Name(name) => name.to_owned(),
                BufferFamily::Serif => "serif".to_owned(),
                other => format!("{other:?}").to_lowercase(),
            };
            let family = if face_name.starts_with("Shadcn Optical ") {
                "Inter"
            } else {
                &face_name
            };
            let color = match reading.source().get_ref().as_ref() {
                Some(Brush::Solid(color)) => [color.r, color.g, color.b],
                _ => return Err(anyhow::anyhow!("Example expects solid resolved text ink").into()),
            };
            let faces = text
                .with_prepared_layout(|layout| {
                    layout
                        .runs()
                        .flat_map(|run| run.glyphs)
                        .filter_map(|glyph| ctx.font_system.db().face(glyph.font_id))
                        .map(|face| (&face.families[0].0, &face.post_script_name))
                        .collect::<std::collections::BTreeSet<_>>()
                })
                .unwrap_or_default();
            let fonts: Vec<_> = faces.into_iter().map(|(family, post_script)|
                serde_json::json!({"family":family,"post_script":post_script})).collect();
            rows.push(serde_json::json!({
                "part":part,"family":family,"face":face_name,"weight":attrs.weight.0,"color":color,"fonts":fonts,
                "font_size":text.get_font_size(),"line_height":text.get_line_height()
            }));
        }
        self.metrics
            .set_if_changed(serde_json::Value::Array(rows).to_string());
        Ok(())
    }
}
