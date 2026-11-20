use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    button_group::{
        ButtonGroup, ButtonGroupHandle, ButtonGroupProps, ButtonGroupState, Orientation,
    },
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{DynChildId, Rect},
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::StateCell,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    theme::Theme,
};

#[component(hierarchy:root {inherited local})]
pub struct Scene {
    #[child]
    root: LayoutDirectionProvider<Rect>,
    #[child]
    inherited: ButtonGroup,
    #[child]
    local: LayoutDirectionProvider<ButtonGroup>,
    #[default(StateCell::new(LayoutDirection::Ltr))]
    pub direction: StateCell<LayoutDirection>,
}

impl Scene {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        orientation: Orientation,
    ) -> anyhow::Result<[[DynChildId; 3]; 2]> {
        self.root.configure(ctx, &self.direction)?;
        self.root
            .root
            .width(pct(100.))
            .height(pct(100.))
            .flex_direction(flex_column())
            .align_items(align_start())
            .pad(px(20.))
            .gap(px(16.))
            .color(theme.tokens.get_val().background);
        self.local.configure(ctx, LayoutDirection::Ltr)?;
        let state = ButtonGroupState {
            orientation: StateCell::new(orientation),
        };
        for (name, group) in [
            ("inherited", &mut self.inherited),
            ("local", &mut self.local.root),
        ] {
            group.configure(theme, &state, ButtonGroupProps::default());
            group.automation_id(name);
        }
        let handles = self.handles();
        Ok([
            populate(&handles[0], theme, "inherited")?,
            populate(&handles[1], theme, "local")?,
        ])
    }

    pub fn handles(&self) -> [ButtonGroupHandle; 2] {
        [self.inherited.handle(), self.local.root.handle()]
    }
}

fn populate(
    group: &ButtonGroupHandle,
    theme: &Theme,
    prefix: &str,
) -> anyhow::Result<[DynChildId; 3]> {
    fn member(
        group: &ButtonGroupHandle,
        theme: &Theme,
        prefix: &str,
        label: &'static str,
    ) -> anyhow::Result<DynChildId> {
        let theme = theme.clone();
        let id = format!("{prefix}-{label}");
        Ok(group
            .push_with::<Button, _>(move |button, ctx| {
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
            })?
            .0)
    }
    Ok([
        member(group, theme, prefix, "First")?,
        member(group, theme, prefix, "Second")?,
        member(group, theme, prefix, "Last")?,
    ])
}
