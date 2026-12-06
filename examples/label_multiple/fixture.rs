use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::{AutomationValue, SemanticValue},
        var::StateCell,
    },
    input::{Input, InputEvents, InputProps},
    label::{Label, LabelProps},
    text_field::TextFieldState,
    theme::Theme,
};
#[component(hierarchy:root {first second input fragments}, prepare:record_metrics)]
pub struct Scene {
    #[child]
    pub root: Rect,
    #[child]
    pub first: Label,
    #[child]
    pub second: Label,
    #[child]
    pub input: Input,
    #[child]
    fragments: Label,
    #[default(StateCell::new(0.0_f32))]
    font_size: StateCell<f32>,
}
impl Scene {
    fn record_metrics(
        &mut self,
        _: &mut BuildContext,
    ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        self.font_size
            .set_if_changed(self.input.root.text.get_font_size());
        Ok(())
    }
    pub fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> anyhow::Result<()> {
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .gap(px(8.))
            .flex_direction(flex_column())
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;
        let font = self.font_size.clone();
        self.root
            .automation_id("metrics")
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Number(f64::from(font.get_val()))
            }));
        self.input.configure(
            ctx,
            theme,
            &TextFieldState::new(""),
            InputProps {
                placeholder: "Name",
                ..Default::default()
            },
            InputEvents::default(),
        )?;
        self.input.automation_id("input");
        for (label, name, text) in [
            (&mut self.first, "first", "Account name"),
            (&mut self.second, "second", "Legal name"),
        ] {
            label.configure(
                ctx,
                theme,
                LabelProps {
                    text,
                    target: Some(self.input.id()),
                    ..Default::default()
                },
            )?;
            label.automation_id(name);
        }
        self.fragments.configure(
            ctx,
            theme,
            LabelProps {
                text: "Billing",
                has_custom_content: true,
                ..Default::default()
            },
        )?;
        let content = self.fragments.content.handle();
        content.push_with::<Text, _>(|text, _| {
            text.text("name".to_owned());
            Ok(())
        })?;
        let theme = theme.clone();
        content.push_with::<Input, _>(move |input, ctx| {
            input.configure(
                ctx,
                &theme,
                &TextFieldState::new("Member"),
                InputProps {
                    placeholder: "Other input",
                    ..Default::default()
                },
                InputEvents::default(),
            )?;
            input.automation_id("other");
            Ok(())
        })?;
        Ok(())
    }
}
