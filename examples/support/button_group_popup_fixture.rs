use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    button_group::{ButtonGroup, ButtonGroupHandle, ButtonGroupProps, ButtonGroupState},
    checkable::ChangeDecision,
    dialog::DialogButtonProps,
    dropdown_menu::{
        DropdownMenu, DropdownMenuEvents, DropdownMenuGroup, DropdownMenuItem,
        DropdownMenuItemEvents, DropdownMenuItemProps, DropdownMenuProps, DropdownMenuState,
        DropdownMenuTrigger, DropdownMenuTriggerEvents,
    },
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{DynChildId, DynChildren, Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::{State, StateCell},
    },
    popover::{
        Align, Popover, PopoverActionEvents, PopoverEvents, PopoverProps, PopoverState,
        PopoverTrigger, PopoverTriggerProps, Position,
    },
    theme::{FONT_FAMILY, Theme},
};

#[component(hierarchy:root {popover_group menu_group bare_group disabled_group details menu bare disabled result})]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    pub popover_group: ButtonGroup,
    #[child]
    pub menu_group: ButtonGroup,
    #[child]
    pub bare_group: ButtonGroup,
    #[child]
    pub disabled_group: ButtonGroup,
    #[child]
    pub details: Popover,
    #[child]
    menu: DropdownMenu,
    #[child]
    bare: Popover,
    #[child]
    disabled: Popover,
    #[child]
    result: Text,
}
impl Scene {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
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
        for (name, group) in [
            ("popover", &mut self.popover_group),
            ("menu", &mut self.menu_group),
            ("bare", &mut self.bare_group),
            ("disabled", &mut self.disabled_group),
        ] {
            group.configure(theme, state, ButtonGroupProps::default());
            group.automation_id(name);
        }

        configure_popover(ctx, theme, &mut self.details, "details-popup")?;
        configure_popover(ctx, theme, &mut self.bare, "bare-popup")?;
        configure_popover(ctx, theme, &mut self.disabled, "disabled-popup")?;
        let result = State::new(String::new());
        self.result
            .automation_id("result")
            .position(absolute())
            .inset_left(px(350.))
            .inset_top(px(20.))
            .family(FONT_FAMILY)
            .font_size(14.)
            .color(theme.tokens.get_val().foreground)
            .semantic_value(&result)
            .text(&result);
        configure_menu(ctx, theme, &mut self.menu, result)?;

        let group = self.popover_group.handle();
        action(&group, theme, "popover-Prev", "Prev")?;
        let details = styled_popover_trigger(
            &group,
            theme,
            &self.details,
            "popover-Details",
            "Details",
            false,
        )?;
        action(&group, theme, "popover-Next", "Next")?;

        let group = self.menu_group.handle();
        action(&group, theme, "menu-Follow", "Follow")?;
        let menu_theme = theme.clone();
        let menu = self.menu.context();
        group.push_with::<DropdownMenuTrigger<Button>, _>(move |trigger, ctx| {
            trigger.configure(
                ctx,
                &menu_theme,
                &menu,
                ButtonProps {
                    label: "Menu",
                    variant: ButtonVariant::Outline,
                    ..Default::default()
                },
                DropdownMenuTriggerEvents::default(),
            )?;
            trigger.automation_id("menu-Menu");
            Ok(())
        })?;

        let group = self.bare_group.handle();
        action(&group, theme, "bare-Prev", "Prev")?;
        let bare_theme = theme.clone();
        let bare = self.bare.context();
        group.push_with::<PopoverTrigger, _>(move |trigger, ctx| {
            trigger.configure(
                ctx,
                &bare_theme,
                &bare,
                PopoverTriggerProps::new(DialogButtonProps {
                    label: "Bare",
                    ..Default::default()
                }),
                PopoverActionEvents::default(),
            )?;
            trigger.automation_id("bare-Bare");
            Ok(())
        })?;

        let group = self.disabled_group.handle();
        styled_popover_trigger(
            &group,
            theme,
            &self.disabled,
            "disabled-Locked",
            "Locked",
            true,
        )?;
        action(&group, theme, "disabled-End", "End")?;
        Ok(details)
    }
}

fn configure_popover(
    ctx: &mut BuildContext,
    theme: &Theme,
    popover: &mut Popover,
    id: &'static str,
) -> anyhow::Result<()> {
    let body_theme = theme.clone();
    popover.configure::<Button, _>(
        ctx,
        theme,
        &PopoverState::default(),
        PopoverProps {
            position: Position {
                align: Align::Start,
                ..Default::default()
            },
            ..Default::default()
        },
        PopoverEvents::default(),
        move |content, ctx, _| {
            content.inner.popup.automation_id(id);
            content.body_mut().configure(
                ctx,
                &body_theme,
                ButtonProps {
                    label: "Inside",
                    variant: ButtonVariant::Outline,
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            content.body_mut().automation_id(format!("{id}-Inside"));
            Ok(())
        },
    )?;
    Ok(())
}

fn configure_menu(
    ctx: &mut BuildContext,
    theme: &Theme,
    menu: &mut DropdownMenu,
    result: State<String>,
) -> anyhow::Result<()> {
    let body_theme = theme.clone();
    menu.configure::<DynChildren, _>(
        ctx,
        theme,
        &DropdownMenuState::default(),
        DropdownMenuProps::default(),
        DropdownMenuEvents::default(),
        move |popup, _, context| {
            popup
                .surface_mut()
                .automation_id("open-menu")
                .width(px(128.));
            let theme = body_theme.clone();
            let context = context.clone();
            let result = result.clone();
            popup
                .body()
                .push_with::<DropdownMenuGroup, _>(move |group, _| {
                    let body = group.body();
                    for label in ["Profile", "Settings"] {
                        let theme = theme.clone();
                        let context = context.clone();
                        let result = result.clone();
                        body.push_with::<DropdownMenuItem, _>(move |row, ctx| {
                            row.configure(
                                ctx,
                                &theme,
                                &context,
                                DropdownMenuItemProps::new(label),
                                DropdownMenuItemEvents::new(move |_| {
                                    result.set(label.to_owned());
                                    Ok(ChangeDecision::Accept)
                                }),
                            )?;
                            row.automation_id(format!("open-menu-{label}"));
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                    }
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
            Ok(())
        },
    )?;
    Ok(())
}

fn styled_popover_trigger(
    group: &ButtonGroupHandle,
    theme: &Theme,
    popover: &Popover,
    id: &'static str,
    label: &'static str,
    disabled: bool,
) -> anyhow::Result<DynChildId> {
    let theme = theme.clone();
    let owner = popover.context();
    let (id, _) = group.push_with::<PopoverTrigger<Button>, _>(move |trigger, ctx| {
        trigger.configure(
            ctx,
            &theme,
            &owner,
            PopoverTriggerProps::new(ButtonProps {
                label,
                variant: ButtonVariant::Outline,
                disabled: Some(&StateCell::new(disabled)),
                ..Default::default()
            }),
            PopoverActionEvents::default(),
        )?;
        trigger.automation_id(id);
        Ok(())
    })?;
    Ok(id)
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
