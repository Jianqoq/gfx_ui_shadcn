//! The same closed trigger cases as the pinned browser fixture; popup acceptance is separate.
use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{DynChildren, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        text::TextWeight,
    },
    select::*,
    style::Style,
    theme::{Mode, Theme},
};
#[component(hierarchy:root {description select trigger})]
pub struct Case {
    #[child]
    root: DynChildren,
    #[child]
    description: Text,
    #[child]
    pub select: Select<String>,
    #[child]
    pub trigger: SelectTrigger<String, SelectValue>,
}
fn label(value: &str) -> String {
    match value {
        "apple" => "Apple",
        "banana" => "Banana",
        "long" => "A very long selection label with details",
        v => v,
    }
    .into()
}
impl Case {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        spec: &serde_json::Value,
        prefix: &str,
    ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        let name = spec["id"].as_str().unwrap();
        let id = format!("{prefix}-{name}");
        self.root
            .flex_direction(flex_column())
            .align_items(align_start())
            .width(px(220.))
            .gap(px(8.))
            .automation_id(format!("{id}-case"));
        self.description
            .text(name.to_owned())
            .font_size(12.)
            .line_height(16.)
            .weight(TextWeight::NORMAL);
        let state = if spec["multiple"] == true {
            SelectState::multiple_with(
                spec["value"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|v| v.as_str())
                    .map(str::to_owned)
                    .collect(),
                |v: &String| label(v),
            )
        } else {
            SelectState::single_with(spec["value"].as_str().map(str::to_owned), |v: &String| {
                label(v)
            })
        };
        state.disabled.set(spec["disabled"] == true);
        state.read_only.set(spec["readOnly"] == true);
        state.invalid.set(spec["invalid"] == true);
        self.select
            .configure(ctx, &state, SelectEvents::default())?;
        let context = self.select.context();
        self.trigger.configure(
            ctx,
            theme,
            &context,
            SelectTriggerProps {
                size: if spec["size"] == "sm" {
                    SelectSize::Sm
                } else {
                    SelectSize::Default
                },
                accessible_name: Some(name),
            },
        )?;
        self.trigger
            .width(px(220.))
            .automation_id(format!("{id}-trigger"));
        self.trigger
            .content_mut()
            .configure(ctx, &context, "Choose fruit")?;
        self.trigger
            .content_mut()
            .automation_id(format!("{id}-value"));
        Ok(())
    }
}
pub fn populate(root: &mut DynChildren, style: Style) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    root.flex_direction(flex_row())
        .width(px(1040.))
        .height(px(1100.));
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("../../tests/fixtures/select-cases.json")).unwrap();
    for (prefix, mode) in [("light", Mode::Light), ("dark", Mode::Dark)] {
        let theme = Theme::new(mode, style);
        theme
            .motion
            .set(gfx_ui_shadcn::gfx_ui::animation::VisualTransition::Instant);
        let cases = cases.clone();
        root.handle()
            .push_with::<DynChildren, _>(move |column, ctx| {
                column
                    .width(px(520.))
                    .height(px(1100.))
                    .flex_shrink(0.)
                    .flex_direction(flex_column())
                    .align_items(align_start())
                    .gap(px(20.))
                    .pad_left(px(24.))
                    .pad_right(px(24.))
                    .pad_top(px(24.))
                    .pad_bottom(px(24.));
                column
                    .surface_mut()
                    .color(theme.tokens.get_val().background);
                theme.provide_text_style(ctx, column.id())?;
                for spec in cases.as_array().unwrap() {
                    let spec = spec.clone();
                    let theme = theme.clone();
                    column
                        .handle()
                        .push_with::<Case, _>(move |case, ctx| {
                            case.configure(ctx, &theme, &spec, prefix)
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
    }
    Ok(())
}
