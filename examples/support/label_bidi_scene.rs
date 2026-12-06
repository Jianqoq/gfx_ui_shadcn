use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
    },
    label::{Label, LabelProps},
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;

pub const BROWSER_FIXTURE: &str = include_str!("../../tests/fixtures/label-bidi-browser.json");

pub fn appearance(report: &Value) -> Theme {
    Theme::new(
        if report["mode"] == "dark" {
            Mode::Dark
        } else {
            Mode::Light
        },
        if report["style"] == "vega" {
            Style::Vega
        } else {
            Style::Nova
        },
    )
}

#[component(hierarchy:root {arabic hebrew han punctuation})]
struct Column {
    #[child]
    root: Rect,
    #[child]
    arabic: Label,
    #[child]
    hebrew: Label,
    #[child]
    han: Label,
    #[child]
    punctuation: Label,
}

impl Column {
    #[cfg(test)]
    fn labels(&self) -> [&Label; 4] {
        [&self.arabic, &self.hebrew, &self.han, &self.punctuation]
    }

    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        cases: &[Value],
    ) -> anyhow::Result<()> {
        self.root
            .width(px(216.))
            .gap(px(12.))
            .flex_direction(flex_column());
        for (label, case) in [
            &mut self.arabic,
            &mut self.hebrew,
            &mut self.han,
            &mut self.punctuation,
        ]
        .into_iter()
        .zip(cases)
        {
            label.configure(
                ctx,
                theme,
                LabelProps {
                    text: case["text"].as_str().unwrap(),
                    ..Default::default()
                },
            )?;
            label.text.automation_id(case["id"].as_str().unwrap());
        }
        Ok(())
    }
}

#[component(hierarchy:root {ltr rtl})]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    ltr: LayoutDirectionProvider<Column>,
    #[child]
    rtl: LayoutDirectionProvider<Column>,
}

impl Scene {
    #[cfg(test)]
    pub fn labels(&self) -> impl Iterator<Item = &Label> {
        self.ltr
            .root
            .labels()
            .into_iter()
            .chain(self.rtl.root.labels())
    }

    pub fn configure(&mut self, ctx: &mut BuildContext, report: &Value) -> anyhow::Result<()> {
        let theme = appearance(report);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .gap(px(24.))
            .flex_direction(flex_row())
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;
        self.ltr.configure(ctx, LayoutDirection::Ltr)?;
        self.rtl.configure(ctx, LayoutDirection::Rtl)?;
        let cases = report["cases"].as_array().unwrap();
        anyhow::ensure!(cases.len() == 8);
        self.ltr.root.configure(ctx, &theme, &cases[..4])?;
        self.rtl.root.configure(ctx, &theme, &cases[4..])?;
        Ok(())
    }
}
