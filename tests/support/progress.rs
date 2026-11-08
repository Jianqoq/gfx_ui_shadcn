//! An authored label/value composition for value-contract tests, not a component template.
use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Text,
        layout::StyleExt,
        macros::component,
        var::StateCell,
    },
    progress::{Progress, ProgressLabel, ProgressProps, ProgressValue, ProgressValueProps},
    theme::Theme,
};
#[component(hierarchy:progress {label {label_text} value})]
pub struct Case {
    #[child]
    pub progress: Progress,
    #[child]
    pub label: ProgressLabel,
    #[child]
    pub label_text: Text,
    #[child]
    pub value: ProgressValue,
}
impl Case {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        input: &StateCell<Option<f64>>,
        props: ProgressProps<'_>,
        label: &str,
        show_value: bool,
    ) -> anyhow::Result<()> {
        theme.provide_text_style(ctx, self.id())?;
        self.progress.configure(ctx, theme, input, props)?;
        self.label.configure(ctx, theme)?;
        self.label_text.text(label.to_owned());
        self.label.visible(!label.is_empty());
        self.value
            .configure(ctx, theme, ProgressValueProps::default())?;
        self.value.visible(show_value);
        Ok(())
    }
}
