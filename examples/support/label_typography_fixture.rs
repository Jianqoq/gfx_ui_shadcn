//! Real Label content and shared native declarations; no copied text measurement.
use gfx_ui_shadcn::{
    field::{FieldContext, FieldLabel, FieldLabelProps},
    gfx_ui::{
        Brush, Color, Command,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        text::{TextStyle, TextWeight},
        var::{State, StateCell},
    },
    label::{Label, LabelProps},
    theme::{FONT_FAMILY, Mode, Theme},
};

#[component(hierarchy:root {scalar custom field alternate})]
pub struct Scene {
    #[child]
    pub root: Rect,
    #[child]
    pub scalar: Label,
    #[child]
    pub custom: Label,
    #[child]
    pub field: FieldLabel,
    #[child]
    pub alternate: Label,
}
impl Scene {
    pub fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> anyhow::Result<()> {
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .gap(px(16.))
            .flex_direction(flex_column())
            .color(theme.tokens.get_val().background);
        let body = State::new(TextStyle {
            family: Some(FONT_FAMILY),
            font_size: Some(32.),
            line_height: Some(40.0.into()),
            weight: Some(TextWeight::NORMAL),
            color: Some(Brush::Solid(theme.tokens.get_val().foreground)),
            ..Default::default()
        });
        ctx.provide_text_style(self.id(), &body)?;
        self.scalar.configure(
            ctx,
            theme,
            LabelProps {
                text: "Scalar label",
                ..Default::default()
            },
        )?;
        self.scalar.automation_id("scalar");
        self.scalar.text.automation_id("scalar-text");
        self.custom.configure(
            ctx,
            theme,
            LabelProps {
                has_custom_content: true,
                ..Default::default()
            },
        )?;
        self.custom.automation_id("custom");
        self.field.configure(
            ctx,
            theme,
            &FieldContext::default(),
            FieldLabelProps {
                has_custom_content: true,
                ..Default::default()
            },
        )?;
        self.field.automation_id("field");
        for (handle, entries) in [
            (
                self.custom.content.handle(),
                [("Plain text", "custom-a"), ("Details", "custom-b")],
            ),
            (
                self.field.content.handle(),
                [("Field label", "field-a"), ("Value", "field-b")],
            ),
        ] {
            for (label, id) in entries {
                handle.push_with::<Text, _>(move |text, _| {
                    text.text(label.to_owned()).automation_id(id);
                    Ok(())
                })?;
            }
        }
        self.alternate.configure(
            ctx,
            theme,
            LabelProps {
                text: "Root override",
                ..Default::default()
            },
        )?;
        self.alternate.automation_id("alternate");
        self.alternate.text.automation_id("alternate-text");
        let override_style = State::new(TextStyle {
            font_size: Some(18.),
            line_height: Some(26.0.into()),
            weight: Some(TextWeight(600)),
            ..Default::default()
        });
        ctx.provide_text_style(self.alternate.id(), &override_style)?;
        let mode = theme.tokens.get_val().mode;
        ctx.register_command(
            self.id(),
            &Command::new("label.recolor", "Change parent color", move |_| {
                let mut next = body.get_ref().clone();
                next.color = Some(Brush::Solid(if mode == Mode::Dark {
                    Color::rgb(94, 234, 212)
                } else {
                    Color::rgb(190, 24, 93)
                }));
                body.set_if_changed(next);
                Ok(())
            }),
        )?;
        let content = self.custom.content.handle();
        let appended = StateCell::new(false);
        ctx.register_command(
            self.id(),
            &Command::new("label.append", "Append unstyled native text", move |_| {
                if !appended.get_val() {
                    content
                        .push_with::<Text, _>(|text, _| {
                            text.text("Late child".to_owned()).automation_id("late");
                            Ok(())
                        })
                        .map_err(anyhow::Error::new)?;
                    appended.set(true);
                }
                Ok(())
            }),
        )?;
        ctx.register_command(
            self.id(),
            &Command::new("label.resize", "Change root metrics", move |_| {
                override_style.set_if_changed(TextStyle {
                    font_size: Some(20.),
                    line_height: Some(28.0.into()),
                    weight: Some(TextWeight::BOLD),
                    ..Default::default()
                });
                Ok(())
            }),
        )?;
        Ok(())
    }
}
