//! Ordinary focus neighbors surround the same native Select fixture as the source browser.
use crate::fixture::Case;
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        build::Widget, elements::DynChildren, layout::StyleExt, macros::component, prelude::*,
    },
    style::Style,
    theme::{Mode, Theme},
};
#[component(hierarchy:root {before case after})]
struct Harness {
    #[child]
    root: DynChildren,
    #[child]
    before: Button,
    #[child]
    case: Case,
    #[child]
    after: Button,
}
pub fn populate(root: &mut DynChildren, style: Style) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    root.width(px(1040.)).height(px(1100.));
    let theme = Theme::new(Mode::Light, style);
    theme
        .motion
        .set(gfx_ui_shadcn::gfx_ui::animation::VisualTransition::Instant);
    root.surface_mut().color(theme.tokens.get_val().background);
    root.handle()
        .push_with::<Harness, _>(move |h, ctx| {
            h.root
                .flex_direction(flex_column())
                .align_items(align_start())
                .gap(px(20.))
                .pad_left(px(24.))
                .pad_top(px(24.));
            theme.provide_text_style(ctx, h.root.id())?;
            h.before.configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Before",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            h.before.automation_id("focus-before");
            h.after.configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "After",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            h.after.automation_id("focus-after");
            let specs: serde_json::Value =
                serde_json::from_str(include_str!("../../tests/fixtures/select-cases.json"))
                    .map_err(anyhow::Error::from)?;
            let spec = specs
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["id"] == "selected")
                .unwrap();
            h.case.configure(ctx, &theme, spec, "light")
        })
        .map_err(anyhow::Error::from)?;
    Ok(())
}
