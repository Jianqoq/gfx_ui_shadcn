use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    button_group::{ButtonGroup, ButtonGroupHandle, ButtonGroupProps, ButtonGroupState},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{DynChildren, Rect},
        layout::StyleExt,
        macros::component,
        prelude::*,
    },
    select::{
        Select, SelectContentProps, SelectEvents, SelectItem, SelectItemProps, SelectSize,
        SelectState, SelectTrigger, SelectTriggerProps, SelectValue,
    },
    theme::Theme,
};

#[component(hierarchy:root {first middle last single pair})]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    first: Row,
    #[child]
    middle: Row,
    #[child]
    last: Row,
    #[child]
    single: Row,
    #[child]
    pub pair: Row,
}

#[component(hierarchy:root {group first last})]
pub struct Row {
    #[child]
    root: Rect,
    #[child]
    pub group: ButtonGroup,
    #[child]
    first: Select,
    #[child]
    pub last: Select,
}

impl Scene {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &ButtonGroupState,
    ) -> anyhow::Result<()> {
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(theme.tokens.get_val().background)
            .pad(px(20.))
            .gap(px(12.));

        for (name, row) in [
            ("first", &mut self.first),
            ("middle", &mut self.middle),
            ("last", &mut self.last),
            ("single", &mut self.single),
            ("pair", &mut self.pair),
        ] {
            row.group
                .configure(theme, state, ButtonGroupProps::default());
            row.group.automation_id(name);
        }

        let group = self.first.group.handle();
        choice(
            ctx,
            &group,
            &mut self.first.first,
            theme,
            "first-choice",
            SelectSize::Default,
            false,
        )?;
        action(&group, theme, "first-Next", "Next")?;

        let group = self.middle.group.handle();
        action(&group, theme, "middle-Prev", "Prev")?;
        choice(
            ctx,
            &group,
            &mut self.middle.first,
            theme,
            "middle-middle",
            SelectSize::Sm,
            false,
        )?;
        action(&group, theme, "middle-Next", "Next")?;

        let group = self.last.group.handle();
        action(&group, theme, "last-Prev", "Prev")?;
        choice(
            ctx,
            &group,
            &mut self.last.first,
            theme,
            "last-last",
            SelectSize::Default,
            true,
        )?;

        let group = self.single.group.handle();
        choice(
            ctx,
            &group,
            &mut self.single.first,
            theme,
            "single-single",
            SelectSize::Sm,
            false,
        )?;

        let group = self.pair.group.handle();
        choice(
            ctx,
            &group,
            &mut self.pair.first,
            theme,
            "pair-pair-first",
            SelectSize::Default,
            true,
        )?;
        choice(
            ctx,
            &group,
            &mut self.pair.last,
            theme,
            "pair-pair-last",
            SelectSize::Default,
            false,
        )
    }
}

fn choice(
    ctx: &mut BuildContext,
    group: &ButtonGroupHandle,
    choice: &mut Select,
    theme: &Theme,
    id: &'static str,
    size: SelectSize,
    fixed: bool,
) -> anyhow::Result<()> {
    choice.configure(
        ctx,
        &SelectState::single_with(Some("usd".to_owned()), |v: &String| v.to_uppercase()),
        SelectEvents::default(),
    )?;
    let menu_theme = theme.clone();
    choice.set_content::<DynChildren, _>(
        ctx,
        theme,
        SelectContentProps {
            align_item_with_trigger: false,
            ..Default::default()
        },
        move |content, _, context| {
            content.popup_mut().automation_id(format!("{id}-content"));
            let body = content.body_mut();
            body.flex_direction(flex_column()).width(pct(100.));
            for (value, label) in [("usd", "USD"), ("eur", "EUR")] {
                let theme = menu_theme.clone();
                let context = context.clone();
                body.handle()
                    .push_with::<SelectItem<String>, _>(move |item, ctx| {
                        item.configure(
                            ctx,
                            &theme,
                            &context,
                            SelectItemProps {
                                value: value.to_owned(),
                                label,
                                disabled: None,
                            },
                        )?;
                        item.automation_id(format!("{id}-{value}"));
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
            }
            Ok(())
        },
    )?;
    let owner = choice.context();
    let theme = theme.clone();
    group.push_with::<SelectTrigger<String, SelectValue>, _>(move |trigger, ctx| {
        if fixed {
            trigger.width(px(128.));
        }
        trigger.configure(
            ctx,
            &theme,
            &owner,
            SelectTriggerProps {
                size,
                accessible_name: Some(id),
                ..Default::default()
            },
        )?;
        trigger.content_mut().configure(ctx, &owner, "Currency")?;
        trigger.automation_id(id);
        Ok(())
    })?;
    Ok(())
}

fn action(
    group: &ButtonGroupHandle,
    theme: &Theme,
    id: &'static str,
    label: &'static str,
) -> anyhow::Result<()> {
    let theme = theme.clone();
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
