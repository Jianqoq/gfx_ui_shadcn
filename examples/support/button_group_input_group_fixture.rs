use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    button_group::{
        ButtonGroup, ButtonGroupHandle, ButtonGroupProps, ButtonGroupState, Orientation,
    },
    gfx_ui::{
        build::Widget,
        elements::{DynChildId, Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
    },
    input::{InputEvents, InputProps, InputState},
    input_group::{
        InputGroup, InputGroupAddon, InputGroupAddonEvents, InputGroupAddonProps, InputGroupAlign,
        InputGroupInput, InputGroupText,
    },
    theme::Theme,
};

/// Taffy 0.15.1 overflows the available width for this fit-content flex row.
pub fn has_narrow_fit_content_difference(
    viewport: f32,
    orientation: Orientation,
    row: &str,
) -> bool {
    viewport == 320. && orientation == Orientation::Horizontal && row == "intrinsic"
}

#[component(hierarchy:root {first middle last single intrinsic})]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    pub first: ButtonGroup,
    #[child]
    pub middle: ButtonGroup,
    #[child]
    pub last: ButtonGroup,
    #[child]
    pub single: ButtonGroup,
    #[child]
    pub intrinsic: ButtonGroup,
}
impl Scene {
    pub fn configure(
        &mut self,
        theme: &Theme,
        state: &ButtonGroupState,
    ) -> anyhow::Result<DynChildId> {
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(theme.tokens.get_val().background)
            .pad(px(20.))
            .gap(px(12.));
        let mut middle_amount = None;
        for (name, group, before, after, fixed, invalid) in [
            ("first", &mut self.first, false, true, true, false),
            ("middle", &mut self.middle, true, true, true, false),
            ("last", &mut self.last, true, false, true, true),
            ("single", &mut self.single, false, false, false, false),
            ("intrinsic", &mut self.intrinsic, true, true, false, false),
        ] {
            group.configure(theme, state, ButtonGroupProps::default());
            group.automation_id(name);
            if fixed {
                group.width(px(320.));
            }
            let group = group.handle();
            if before {
                action(&group, theme, name, "Prev")?;
            }
            let child = amount(&group, theme, name, invalid)?;
            if name == "middle" {
                middle_amount = Some(child);
            }
            if after {
                action(&group, theme, name, "Next")?;
            }
        }
        Ok(middle_amount.expect("middle InputGroup"))
    }
}
fn amount(
    group: &ButtonGroupHandle,
    theme: &Theme,
    row: &'static str,
    invalid: bool,
) -> anyhow::Result<DynChildId> {
    let theme = theme.clone();
    let (child, _) = group.push_with::<InputGroup, _>(move |group, ctx| {
        group.configure(ctx, &theme)?;
        group.automation_id(format!("{row}-amount"));
        let parts = group.root.handle();
        let input_theme = theme.clone();
        parts
            .push_with::<InputGroupInput, _>(move |input, ctx| {
                let state = InputState::new("Cash");
                state.invalid.set(invalid);
                input.configure(
                    ctx,
                    &input_theme,
                    &state,
                    InputProps {
                        accessible_name: "Amount",
                        ..Default::default()
                    },
                    InputEvents::default(),
                )?;
                input.automation_id(format!("{row}-input"));
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
        parts
            .push_with::<InputGroupAddon, _>(move |addon, ctx| {
                addon.configure(
                    ctx,
                    &theme,
                    InputGroupAddonProps {
                        align: InputGroupAlign::InlineEnd,
                        ..Default::default()
                    },
                    InputGroupAddonEvents::default(),
                )?;
                addon.automation_id(format!("{row}-addon"));
                addon
                    .root
                    .handle()
                    .push_with::<InputGroupText, _>(move |part, ctx| {
                        part.configure(ctx, &theme)?;
                        part.root
                            .handle()
                            .push_with::<Text, _>(|text, _| {
                                text.text("USD".to_owned());
                                Ok(())
                            })
                            .map_err(anyhow::Error::from)?;
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
        Ok(())
    })?;
    Ok(child)
}
fn action(
    group: &ButtonGroupHandle,
    theme: &Theme,
    row: &str,
    label: &'static str,
) -> anyhow::Result<()> {
    let theme = theme.clone();
    let id = format!("{row}-{label}");
    group.push_with::<Button, _>(move |button, ctx| {
        button.configure(
            ctx,
            &theme,
            ButtonProps {
                label,
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        button.automation_id(id);
        Ok(())
    })?;
    Ok(())
}
