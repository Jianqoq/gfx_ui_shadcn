use super::Choice;
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    checkable::{ChangeDecision, CheckableEvents},
    direction::{Direction, DirectionProvider},
    dropdown_menu::*,
    gfx_ui::{
        Color,
        build::{BuildContext, Widget},
        elements::{DynChildren, Rect},
        layout::StyleExt,
        lib::taffy::FlexDirection,
        macros::component,
        prelude::*,
        var::StateCell,
    },
    theme::Theme,
};
use std::sync::Mutex;

pub static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub(super) fn note(event: impl Into<String>) {
    EVENTS
        .lock()
        .expect("fixture event journal")
        .push(event.into());
}
fn menu_events(part: &'static str) -> DropdownMenuEvents {
    let veto_first_press =
        std::cell::Cell::new(part == "root" && std::env::var_os("SHADCN_DROPDOWN_PRESS").is_some());
    DropdownMenuEvents::new(move |open, event| {
        if open
            && event.reason == DropdownMenuChangeReason::TriggerPress
            && veto_first_press.replace(false)
        {
            event.cancel();
        }
        let reason = match event.reason {
            DropdownMenuChangeReason::TriggerPress => "trigger-press",
            DropdownMenuChangeReason::CancelOpen => "cancel-open",
            DropdownMenuChangeReason::TriggerHover => "trigger-hover",
            DropdownMenuChangeReason::ListNavigation => "list-navigation",
            DropdownMenuChangeReason::ItemPress => "item-press",
            DropdownMenuChangeReason::EscapeKey => "escape-key",
            DropdownMenuChangeReason::OutsidePress => "outside-press",
            DropdownMenuChangeReason::FocusOut => "focus-out",
            _ => "other",
        };
        note(format!("{part}:{open}:{reason}"));
        Ok(())
    })
}
fn activated(id: &'static str) -> DropdownMenuItemEvents {
    DropdownMenuItemEvents::new(move |_| {
        note(id);
        Ok(ChangeDecision::Accept)
    })
}

#[component(hierarchy:root)]
pub struct Scene {
    #[child]
    root: DirectionProvider<Page>,
}
#[component(hierarchy:root {bar {owner trigger outside}})]
struct Page {
    #[child]
    root: Rect,
    #[child]
    bar: Rect,
    #[child]
    owner: DropdownMenu,
    #[child]
    trigger: DropdownMenuTrigger<Button>,
    #[child]
    outside: Button,
}
impl Scene {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        choice: &Choice,
    ) -> anyhow::Result<()> {
        let direction = StateCell::new(choice.direction);
        self.root.configure(ctx, Some(&direction))?;
        let page = &mut self.root.root;
        page.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .flex_direction(flex_column())
            .color(theme.tokens.get_val().background);
        page.bar
            .color(Color::TRANSPARENT)
            .align_items(align_center())
            .gap(px(16.0))
            .flex_direction(if choice.direction == Direction::Rtl {
                FlexDirection::RowReverse
            } else {
                FlexDirection::Row
            });
        let menu = page.owner.context();
        let state = DropdownMenuState::default();
        if !choice.modal {
            state.modal.set(DropdownMenuModal::NonModal);
        }
        let body_theme = theme.clone();
        let body_direction = direction.clone();
        page.owner.configure::<DynChildren, _>(
            ctx,
            theme,
            &state,
            DropdownMenuProps {
                layout_direction: Some(&direction),
                ..Default::default()
            },
            menu_events("root"),
            move |popup, _, menu| compose(popup, &body_theme, menu, &body_direction),
        )?;
        page.trigger.configure(
            ctx,
            theme,
            &menu,
            ButtonProps {
                label: "Actions",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            DropdownMenuTriggerEvents::default(),
        )?;
        page.trigger.automation_id("trigger");
        page.outside.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Outside",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::new(|_| {
                note("outside");
                Ok(())
            }),
        )?;
        page.outside.automation_id("outside");
        Ok(())
    }
}

fn compose(
    popup: &mut DropdownMenuContent,
    theme: &Theme,
    menu: &DropdownMenuContext,
    direction: &StateCell<Direction>,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    popup.surface_mut().automation_id("menu");
    if super::actions::enabled() {
        return super::actions::rows(popup, theme, menu);
    }
    let rows = popup.body();
    let group_theme = theme.clone();
    let group_menu = menu.clone();
    rows.push_with::<DropdownMenuGroup, _>(move |group, _| {
        let body = group.body();
        let theme = group_theme.clone();
        body.push_with::<DropdownMenuLabel, _>(move |label, _| {
            label.configure(&theme, "Editing", false);
            label.automation_id("group-label");
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
        let theme = group_theme.clone();
        let menu = group_menu.clone();
        body.push_with::<DropdownMenuItem, _>(move |row, ctx| {
            row.configure(
                ctx,
                &theme,
                &menu,
                DropdownMenuItemProps::new("Copy"),
                activated("copy"),
            )?;
            row.automation_id("copy");
            let theme = theme.clone();
            row.adornments()
                .push_with::<DropdownMenuShortcut, _>(move |shortcut, _| {
                    shortcut.configure(&theme, "Ctrl+C");
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
        let theme = group_theme.clone();
        let menu = group_menu.clone();
        body.push_with::<DropdownMenuItem, _>(move |row, ctx| {
            row.configure(
                ctx,
                &theme,
                &menu,
                DropdownMenuItemProps {
                    inset: true,
                    disabled: Some(&StateCell::new(true)),
                    ..DropdownMenuItemProps::new("Rename")
                },
                activated("disabled"),
            )?;
            row.automation_id("disabled");
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
        let theme = group_theme.clone();
        let menu = group_menu.clone();
        body.push_with::<DropdownMenuItem, _>(move |row, ctx| {
            row.configure(
                ctx,
                &theme,
                &menu,
                DropdownMenuItemProps {
                    variant: DropdownMenuItemVariant::Destructive,
                    ..DropdownMenuItemProps::new("Delete")
                },
                activated("delete"),
            )?;
            row.automation_id("delete");
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
        Ok(())
    })
    .map_err(anyhow::Error::from)?;
    let separator_theme = theme.clone();
    rows.push_with::<DropdownMenuSeparator, _>(move |row, _| {
        row.configure(&separator_theme);
        row.automation_id("separator");
        Ok(())
    })
    .map_err(anyhow::Error::from)?;
    let grid_theme = theme.clone();
    let grid_menu = menu.clone();
    rows.push_with::<DropdownMenuCheckboxItem, _>(move |row, ctx| {
        row.configure(
            ctx,
            &grid_theme,
            &grid_menu,
            DropdownMenuItemProps::new("Show grid"),
            &DropdownMenuCheckboxState::new(true),
            CheckableEvents::new(|checked, _| {
                note(format!("grid:{checked}"));
                Ok(ChangeDecision::Accept)
            }),
        )?;
        row.automation_id("grid");
        Ok(())
    })
    .map_err(anyhow::Error::from)?;
    let radio_theme = theme.clone();
    let radio_menu = menu.clone();
    rows.push_with::<DropdownMenuRadioGroup<&'static str>, _>(move |group, ctx| {
        group.configure(
            ctx,
            &radio_menu,
            &DropdownMenuRadioState::new(Some("recent")),
            DropdownMenuRadioEvents::new(|value, _| {
                note(format!("order:{value}"));
                Ok(ChangeDecision::Accept)
            }),
        )?;
        for (id, label) in [("recent", "Recent"), ("alphabetical", "Alphabetical")] {
            let theme = radio_theme.clone();
            let group_context = group.context();
            group
                .body()
                .push_with::<DropdownMenuRadioItem, _>(move |row, ctx| {
                    row.configure(
                        ctx,
                        &theme,
                        &group_context,
                        id,
                        DropdownMenuItemProps::new(label),
                    )?;
                    row.automation_id(id);
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
        }
        Ok(())
    })
    .map_err(anyhow::Error::from)?;
    let (theme, menu, direction) = (theme.clone(), menu.clone(), direction.clone());
    rows.push_with::<Submenu, _>(move |sub, ctx| sub.configure(ctx, &theme, &menu, &direction))
        .map_err(anyhow::Error::from)?;
    Ok(())
}

#[component(hierarchy:root {sub more})]
struct Submenu {
    #[child]
    root: Rect,
    #[child]
    sub: DropdownMenuSub,
    #[child]
    more: DropdownMenuSubTrigger,
}
impl Submenu {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        menu: &DropdownMenuContext,
        direction: &StateCell<Direction>,
    ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        self.root
            .color(Color::TRANSPARENT)
            .flex_direction(flex_column());
        let sub_theme = theme.clone();
        self.sub.configure::<DynChildren, _>(
            ctx,
            theme,
            menu,
            &DropdownMenuState::default(),
            DropdownMenuProps {
                layout_direction: Some(direction),
                ..DropdownMenuProps::submenu()
            },
            menu_events("sub"),
            move |popup, _, menu| {
                popup.surface_mut().automation_id("submenu");
                for (id, label) in [("export", "Export"), ("archive", "Archive")] {
                    let theme = sub_theme.clone();
                    let menu = menu.clone();
                    popup
                        .body()
                        .push_with::<DropdownMenuItem, _>(move |row, ctx| {
                            row.configure(
                                ctx,
                                &theme,
                                &menu,
                                DropdownMenuItemProps::new(label),
                                activated(id),
                            )?;
                            row.automation_id(id);
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            },
        )?;
        let child = self.sub.context();
        self.more.configure(
            ctx,
            theme,
            menu,
            &child,
            DropdownMenuItemProps::new("More"),
            DropdownMenuSubTriggerOptions::default(),
            DropdownMenuItemEvents::default(),
        )?;
        self.more.automation_id("more");
        Ok(())
    }
}
