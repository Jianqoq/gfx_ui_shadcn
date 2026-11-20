use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    gfx_ui::{
        Command,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        lib::taffy::Dimension,
        macros::component,
        prelude::*,
        var::StateCell,
    },
    input::{DEFAULT_INPUT_COLUMNS, Input, InputEvents, InputProps, InputState},
    input_group::{
        InputGroup, InputGroupAddon, InputGroupAddonEvents, InputGroupAddonProps, InputGroupAlign,
        InputGroupInput, InputGroupText,
    },
    theme::Theme,
};
use std::num::NonZeroU32;

pub const EDITORS: [&str; 3] = ["standalone", "grouped", "fixed"];
pub const LONG_VALUE: &str = "Cash in this account, including funds held for settlement.";

#[component(hierarchy:root {
    standalone_width { standalone }
    grouped_width { group { grouped addon { label { units } } } }
    fixed_width { fixed }
    toggle
})]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    standalone_width: Rect,
    #[child]
    standalone: Input,
    #[child]
    grouped_width: Rect,
    #[child]
    group: InputGroup,
    #[child]
    grouped: InputGroupInput,
    #[child]
    addon: InputGroupAddon,
    #[child]
    label: InputGroupText,
    #[child]
    units: Text,
    #[child]
    fixed_width: Rect,
    #[child]
    fixed: Input,
    #[child]
    toggle: Button,
}

impl Scene {
    pub fn columns(&self) -> [StateCell<NonZeroU32>; 3] {
        [
            self.standalone.columns(),
            self.grouped.columns(),
            self.fixed.columns(),
        ]
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        values: &[InputState; 3],
    ) -> anyhow::Result<()> {
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background)
            .flex_direction(flex_column())
            .align_items(align_start())
            .pad(px(20.))
            .gap(px(12.));
        self.standalone_width.width(Dimension::fit_content());
        self.grouped_width.width(Dimension::fit_content());
        self.fixed_width.width(px(128.));
        self.group.configure(ctx, theme)?;
        self.standalone.configure(
            ctx,
            theme,
            &values[0],
            InputProps {
                accessible_name: "Name",
                ..Default::default()
            },
            InputEvents::default(),
        )?;
        self.grouped.configure(
            ctx,
            theme,
            &values[1],
            InputProps {
                accessible_name: "Amount",
                ..Default::default()
            },
            InputEvents::default(),
        )?;
        self.fixed.configure(
            ctx,
            theme,
            &values[2],
            InputProps {
                accessible_name: "Fixed width",
                placeholder: "Fixed width",
            },
            InputEvents::default(),
        )?;
        self.standalone.automation_id(EDITORS[0]);
        self.grouped.automation_id(EDITORS[1]);
        self.fixed.automation_id(EDITORS[2]);
        self.addon.configure(
            ctx,
            theme,
            InputGroupAddonProps {
                align: InputGroupAlign::InlineEnd,
                ..Default::default()
            },
            InputGroupAddonEvents::default(),
        )?;
        self.label.configure(ctx, theme)?;
        self.units.text("USD".to_owned());

        let columns = self.columns();
        let toggle = move || {
            let next = if columns[0].get_val() == DEFAULT_INPUT_COLUMNS {
                NonZeroU32::new(10).unwrap()
            } else {
                DEFAULT_INPUT_COLUMNS
            };
            columns
                .iter()
                .for_each(|columns| columns.set_if_changed(next));
            Ok(())
        };
        let trigger = toggle.clone();
        self.toggle.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Toggle columns",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::new(move |_| trigger()),
        )?;
        self.root.register_command(
            ctx,
            &Command::new("input.toggle-columns", "Toggle columns", move |_| toggle()),
        )?;
        Ok(())
    }
}

pub fn values() -> [InputState; 3] {
    [
        InputState::new("Cash"),
        InputState::new("Cash"),
        InputState::default(),
    ]
}
