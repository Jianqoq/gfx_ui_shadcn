use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    checkable::{ChangeDecision, CheckableEvents},
    context_menu::*,
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        Command, Shortcut,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        errors::Result,
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        lib::peniko::kurbo::Affine,
        macros::component,
        prelude::*,
        props::{BorderRadius, BorderWidths},
        semantics::SemanticRole,
        var::StateCell,
    },
    theme::{FONT_FAMILY, Theme},
};
use std::sync::Mutex;

pub static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
fn note(value: impl Into<String>) {
    EVENTS
        .lock()
        .expect("context menu journal")
        .push(value.into());
}
fn events(owner: &'static str) -> ContextMenuEvents {
    ContextMenuEvents::new(move |open, event| {
        let reason = match event.reason {
            ContextMenuChangeReason::TriggerPress => "trigger-press",
            ContextMenuChangeReason::TriggerHover => "trigger-hover",
            ContextMenuChangeReason::ListNavigation => "list-navigation",
            ContextMenuChangeReason::EscapeKey => "escape-key",
            ContextMenuChangeReason::OutsidePress => "outside-press",
            ContextMenuChangeReason::ItemPress => "item-press",
            ContextMenuChangeReason::FocusOut => "focus-out",
            _ => "other",
        };
        note(format!("{owner}:{open}:{reason}"));
        Ok(())
    })
}
fn item(id: &'static str) -> ContextMenuItemEvents {
    ContextMenuItemEvents::new(move |_| {
        note(id);
        Ok(ChangeDecision::Accept)
    })
}

#[component(hierarchy:root)]
pub struct Scene {
    #[child]
    root: DirectionProvider<Page>,
}
#[component(hierarchy:root {menu outside zone edge})]
struct Page {
    #[child]
    root: Rect,
    #[child]
    menu: ContextMenu,
    #[child]
    outside: Button,
    #[child]
    zone: ContextMenuTrigger<Text>,
    #[child]
    edge: ContextMenuTrigger<Text>,
}

struct RegionSpec {
    id: &'static str,
    label: &'static str,
    rect: (f32, f32, f32, f32),
}
fn region(
    trigger: &mut ContextMenuTrigger<Text>,
    ctx: &mut BuildContext,
    theme: &Theme,
    menu: &ContextMenuContext,
    spec: RegionSpec,
) -> Result<()> {
    let tokens = theme.tokens.get_val();
    trigger.configure(
        ctx,
        menu,
        ContextMenuTriggerProps {
            focusable: std::env::var_os("SHADCN_MENU_ACTIONS").is_none(),
            accessible_name: Some(spec.label),
        },
    )?;
    let (x, y, width, height) = spec.rect;
    trigger
        .area_mut()
        .position(absolute())
        .inset_left(px(x))
        .inset_top(px(y))
        .width(px(width))
        .height(px(height))
        .align_items(align_center())
        .justify_content(justify_center())
        .color(tokens.card)
        .border_widths(BorderWidths::all(1.0))
        .border_color(tokens.border)
        .border_radius(BorderRadius::all(8.0))
        .automation_id(spec.id);
    trigger
        .body_mut()
        .text(spec.label.to_owned())
        .family(FONT_FAMILY)
        .font_size(14.0)
        .line_height(20.0)
        .color(tokens.foreground);
    if spec.id == "zone" {
        let child = trigger.body_mut();
        child
            .automation_id("zone-content")
            .semantic_role(SemanticRole::Button)
            .accessible_name(spec.label);
        let id = child.id();
        child.interaction_handle().set_focus_target(true);
        child.interaction_handle().set_tab_stop(false);
        if std::env::var_os("SHADCN_MENU_ACTIONS").is_some() {
            child.register_command(
                ctx,
                &Command::new("child.command", "Child action", |_| {
                    note("child-command");
                    Ok(())
                })
                .shortcut(Shortcut::new(Key::Named(NamedKey::F10)).shift()),
            )?;
        }
        child.on_activated(ctx, |_| {
            note("child");
            Ok(())
        });
        child.on_mouse_down(ctx, MouseButton::Right, move |event| {
            event.request_focus_with_visibility(id, false);
            Ok(())
        });
    }
    Ok(())
}

impl Scene {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        direction: Direction,
    ) -> anyhow::Result<()> {
        let direction = StateCell::new(direction);
        self.root.configure(ctx, Some(&direction))?;
        let page = &mut self.root.root;
        page.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background);
        let state = ContextMenuState::default();
        let menu = page.menu.context();
        let body_theme = theme.clone();
        let disable_inside = state.disabled.clone();
        page.menu.configure::<Rows, _>(
            ctx,
            theme,
            &state,
            Default::default(),
            events("root"),
            move |popup, ctx, menu| {
                let disabled = disable_inside.clone();
                popup.surface_mut().automation_id("menu").register_command(
                    ctx,
                    &Command::new("context.disable", "Disable menu", move |_| {
                        disabled.set(true);
                        Ok(())
                    }),
                )?;
                popup.body_mut().configure(ctx, &body_theme, menu)
            },
        )?;
        region(
            &mut page.zone,
            ctx,
            theme,
            &menu,
            RegionSpec {
                id: "zone",
                label: "Context actions",
                rect: (24.0, 24.0, 336.0, 180.0),
            },
        )?;
        region(
            &mut page.edge,
            ctx,
            theme,
            &menu,
            RegionSpec {
                id: "edge",
                label: "Edge",
                rect: (520.0, 332.0, 96.0, 64.0),
            },
        )?;
        if std::env::var_os("SHADCN_CAPTURE").is_some() {
            let offset = StateCell::new(Affine::IDENTITY);
            page.zone.body_mut().bind_interaction_transform(&offset);
            page.root.register_command(
                ctx,
                &Command::new("context.move-child", "Offset focused button", move |_| {
                    offset.set(Affine::translate((-41., -22.25)));
                    Ok(())
                }),
            )?;
        }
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
        page.outside
            .position(absolute())
            .inset_left(px(24.0))
            .inset_top(px(244.0))
            .automation_id("outside");
        for (name, value) in [("context.disable", true), ("context.enable", false)] {
            let disabled = state.disabled.clone();
            page.root.register_command(
                ctx,
                &Command::new(name, name, move |_| {
                    disabled.set(value);
                    Ok(())
                }),
            )?;
        }
        Ok(())
    }
}

#[component(hierarchy:root {group {label copy rename delete} separator grid radio {recent alphabetical} sub more})]
struct Rows {
    #[child]
    root: Rect,
    #[child]
    group: ContextMenuGroup,
    #[child]
    label: ContextMenuLabel,
    #[child]
    copy: ContextMenuItem,
    #[child]
    rename: ContextMenuItem,
    #[child]
    delete: ContextMenuItem,
    #[child]
    separator: ContextMenuSeparator,
    #[child]
    grid: ContextMenuCheckboxItem,
    #[child]
    radio: ContextMenuRadioGroup<&'static str>,
    #[child]
    recent: ContextMenuRadioItem,
    #[child]
    alphabetical: ContextMenuRadioItem,
    #[child]
    sub: ContextMenuSub,
    #[child]
    more: ContextMenuSubTrigger,
}
impl Rows {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        menu: &ContextMenuContext,
    ) -> Result<()> {
        self.label.configure(theme, "Editing", false);
        self.label.automation_id("label");
        self.group.label_by(self.label.id());
        self.copy.configure(
            ctx,
            theme,
            menu,
            ContextMenuItemProps::new("Copy"),
            item("copy"),
        )?;
        self.copy.automation_id("copy");
        let shortcut_theme = theme.clone();
        self.copy
            .adornments()
            .push_with::<ContextMenuShortcut, _>(move |shortcut, _| {
                shortcut.configure(&shortcut_theme, "Ctrl+C");
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
        self.rename.configure(
            ctx,
            theme,
            menu,
            ContextMenuItemProps {
                inset: true,
                disabled: Some(&StateCell::new(true)),
                ..ContextMenuItemProps::new("Rename")
            },
            item("disabled"),
        )?;
        self.rename.automation_id("disabled");
        self.delete.configure(
            ctx,
            theme,
            menu,
            ContextMenuItemProps {
                variant: ContextMenuItemVariant::Destructive,
                ..ContextMenuItemProps::new("Delete")
            },
            item("delete"),
        )?;
        self.delete.automation_id("delete");
        self.separator.configure(theme);
        self.separator.automation_id("separator");
        self.grid.configure(
            ctx,
            theme,
            menu,
            ContextMenuItemProps::new("Show grid"),
            &ContextMenuCheckboxState::new(true),
            CheckableEvents::new(|value, _| {
                note(format!("grid:{value}"));
                Ok(ChangeDecision::Accept)
            }),
        )?;
        self.grid.automation_id("grid");
        self.radio.configure(
            ctx,
            menu,
            &ContextMenuRadioState::new(Some("recent")),
            ContextMenuRadioEvents::new(|value, _| {
                note(format!("sort:{value}"));
                Ok(ChangeDecision::Accept)
            }),
        )?;
        let group = self.radio.context();
        self.recent.configure(
            ctx,
            theme,
            &group,
            "recent",
            ContextMenuItemProps::new("Recent"),
        )?;
        self.recent.automation_id("recent");
        self.alphabetical.configure(
            ctx,
            theme,
            &group,
            "alphabetical",
            ContextMenuItemProps::new("Alphabetical"),
        )?;
        self.alphabetical.automation_id("alphabetical");
        let sub_theme = theme.clone();
        self.sub.configure::<SubRows, _>(
            ctx,
            theme,
            menu,
            &Default::default(),
            Default::default(),
            events("sub"),
            move |popup, ctx, menu| {
                popup.surface_mut().automation_id("submenu");
                let rows = popup.body_mut();
                rows.export.configure(
                    ctx,
                    &sub_theme,
                    menu,
                    ContextMenuItemProps::new("Export"),
                    item("export"),
                )?;
                rows.export.automation_id("export");
                rows.archive.configure(
                    ctx,
                    &sub_theme,
                    menu,
                    ContextMenuItemProps::new("Archive"),
                    item("archive"),
                )?;
                rows.archive.automation_id("archive");
                Ok(())
            },
        )?;
        self.more.configure(
            ctx,
            theme,
            menu,
            &self.sub.context(),
            ContextMenuItemProps::new("More"),
            Default::default(),
            Default::default(),
        )?;
        self.more.automation_id("more");
        Ok(())
    }
}

#[component(hierarchy:root {export archive})]
struct SubRows {
    #[child]
    root: Rect,
    #[child]
    export: ContextMenuItem,
    #[child]
    archive: ContextMenuItem,
}
