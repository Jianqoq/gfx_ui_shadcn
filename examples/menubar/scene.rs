use super::{Case, motion};
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    checkable::{ChangeDecision, CheckableEvents},
    direction::DirectionProvider,
    dropdown_menu::DropdownMenuProps,
    gfx_ui::{
        Color, Command,
        build::{BuildContext, Widget},
        elements::Rect,
        errors::Result,
        input::{ElementState, Key, MouseButton, NamedKey},
        layout::StyleExt,
        lib::taffy::Dimension,
        macros::component,
        prelude::*,
        var::StateCell,
    },
    menubar::*,
    theme::{Mode, Theme, Tokens},
};
use std::{rc::Rc, sync::Mutex};

pub static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn note(value: impl Into<String>) {
    EVENTS.lock().expect("menubar journal").push(value.into());
}
fn menu_events(owner: &'static str) -> MenubarMenuEvents {
    MenubarMenuEvents::new(move |open, event| {
        let reason = match event.reason {
            MenubarChangeReason::TriggerPress => "trigger-press",
            MenubarChangeReason::TriggerHover => "trigger-hover",
            MenubarChangeReason::TriggerFocus => "trigger-focus",
            MenubarChangeReason::ListNavigation => "list-navigation",
            MenubarChangeReason::EscapeKey => "escape-key",
            MenubarChangeReason::OutsidePress => "outside-press",
            MenubarChangeReason::SiblingOpen => "sibling-open",
            MenubarChangeReason::CancelOpen => "cancel-open",
            MenubarChangeReason::FocusOut => "focus-out",
            MenubarChangeReason::ItemPress => "item-press",
            _ => "other",
        };
        note(format!("{owner}:{open}:{reason}"));
        Ok(())
    })
}
fn item_events(id: &'static str) -> MenubarItemEvents {
    MenubarItemEvents::new(move |_| {
        note(id);
        Ok(ChangeDecision::Accept)
    })
}

#[component(hierarchy:root,prepare:prepare)]
pub struct Scene {
    #[child]
    root: DirectionProvider<Page>,
    #[default(Rc::default())]
    motion: Rc<motion::Capture>,
}
#[component(hierarchy:root {blue orange before bar after})]
struct Page {
    #[child]
    root: Rect,
    #[child]
    blue: Rect,
    #[child]
    orange: Rect,
    #[child]
    before: Button,
    #[child]
    bar: Menubar<Strip>,
    #[child]
    after: Button,
}
#[component(hierarchy:root {file_menu file edit_menu edit view_menu view help_menu help})]
struct Strip {
    #[child]
    root: Rect,
    #[child]
    file_menu: MenubarMenu,
    #[child]
    file: MenubarTrigger,
    #[child]
    edit_menu: MenubarMenu,
    #[child]
    edit: MenubarTrigger,
    #[child]
    view_menu: MenubarMenu,
    #[child]
    view: MenubarTrigger,
    #[child]
    help_menu: MenubarMenu,
    #[child]
    help: MenubarTrigger,
}
impl Scene {
    fn prepare(&mut self, ctx: &mut BuildContext) -> Result<()> {
        self.motion.prepare(ctx, self.root.as_ref())
    }

    pub fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme, case: &Case) -> Result<()> {
        let direction = StateCell::new(case.direction);
        self.root.configure(ctx, Some(&direction))?;
        let page = &mut self.root.root;
        page.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        for (surface, left, color) in [
            (&mut page.blue, 36.0, Color::rgb(58, 100, 228)),
            (&mut page.orange, 112.0, Color::rgb(240, 120, 55)),
        ] {
            surface
                .position(absolute())
                .inset_left(px(left))
                .inset_top(px(98.))
                .width(px(76.))
                .height(px(132.))
                .color(color)
                .visible(case.translucent);
        }
        for (button, id, label, x, y) in [
            (&mut page.before, "before", "Before", 24., 12.),
            (&mut page.after, "after", "After", 330., 68.),
        ] {
            button.configure(
                ctx,
                theme,
                ButtonProps {
                    label,
                    variant: ButtonVariant::Outline,
                    ..Default::default()
                },
                ButtonEvents::new(move |_| {
                    note(id);
                    Ok(())
                }),
            )?;
            button
                .position(absolute())
                .inset_left(px(x))
                .inset_top(px(y))
                .automation_id(id);
        }
        let state = MenubarState {
            modal: StateCell::new(case.modal),
            orientation: StateCell::new(case.orientation),
            translucent: StateCell::new(case.translucent),
            ..Default::default()
        };
        page.bar.configure(
            ctx,
            theme,
            &state,
            MenubarProps {
                accessible_name: Some("Workspace"),
                loop_focus: case.orientation != Orientation::Vertical,
                ..Default::default()
            },
        )?;
        page.bar
            .root
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(68.))
            .automation_id("bar");
        let bar = page.bar.context();
        let strip = page.bar.body_mut();
        let popup_theme = if case.inverted {
            Theme {
                tokens: StateCell::new(Tokens {
                    radius: theme.tokens.get_val().radius,
                    ..Tokens::neutral(Mode::Dark)
                }),
                style: theme.style.clone(),
                motion: theme.motion.clone(),
            }
        } else {
            theme.clone()
        };
        strip.configure(ctx, theme, &popup_theme, &bar, &self.motion)?;
        if case.capture_motion {
            self.motion.install(ctx, page.root.as_ref())?;
        }
        if case.orientation == Orientation::Vertical {
            page.bar
                .root
                .height(Dimension::auto())
                .align_items(align_stretch());
            page.bar
                .body_mut()
                .flex_direction(flex_column())
                .align_items(align_stretch());
        }
        let disabled = state.disabled.clone();
        page.root.register_command(
            ctx,
            &Command::new("menubar.disable", "Disable menu bar", move |_| {
                disabled.set(true);
                Ok(())
            }),
        )?;
        Ok(())
    }
}
impl Strip {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        popup_theme: &Theme,
        bar: &MenubarContext,
        motion: &Rc<motion::Capture>,
    ) -> Result<()> {
        motion.file.set(Some(self.file_menu.id()));
        let capture = motion.clone();
        let (body_theme, body_bar) = (popup_theme.clone(), bar.clone());
        self.file_menu.configure::<FileRows, _>(
            ctx,
            popup_theme,
            bar,
            &Default::default(),
            Default::default(),
            menu_events("file"),
            move |popup, ctx, menu| {
                popup.surface_mut().automation_id("file-menu");
                let rows = popup.body_mut();
                capture.export.set(Some(rows.sub.id()));
                rows.configure(ctx, &body_theme, &body_bar, menu)
            },
        )?;
        let (body_theme, body_bar) = (popup_theme.clone(), bar.clone());
        let selection = EditSelection {
            grid: MenubarCheckboxState::new(false),
            density: MenubarRadioState::new(Some("compact")),
        };
        self.edit_menu.configure::<EditRows, _>(
            ctx,
            popup_theme,
            bar,
            &Default::default(),
            Default::default(),
            menu_events("edit"),
            move |popup, ctx, menu| {
                popup.surface_mut().automation_id("edit-menu");
                popup
                    .body_mut()
                    .configure(ctx, &body_theme, &body_bar, menu, &selection)
            },
        )?;
        let body_theme = popup_theme.clone();
        self.view_menu.configure::<MenubarItem, _>(
            ctx,
            popup_theme,
            bar,
            &Default::default(),
            Default::default(),
            menu_events("view"),
            move |popup, ctx, menu| {
                popup.surface_mut().automation_id("view-menu");
                popup.body_mut().configure(
                    ctx,
                    &body_theme,
                    menu,
                    MenubarItemProps::new("Hidden"),
                    Default::default(),
                )
            },
        )?;
        let body_theme = popup_theme.clone();
        self.help_menu.configure::<BasicRows, _>(
            ctx,
            popup_theme,
            bar,
            &Default::default(),
            Default::default(),
            menu_events("help"),
            move |popup, ctx, menu| {
                popup.surface_mut().automation_id("help-menu");
                popup.body_mut().configure(
                    ctx,
                    &body_theme,
                    menu,
                    [("about", "About"), ("licenses", "Licenses")],
                )
            },
        )?;
        if std::env::var_os("SHADCN_MENU_ACTIONS").is_some() {
            // The application owns these handlers across changes of menu and action.
            let action = self.file.action_mut();
            action.on_keyboard_input(ctx, |event, _| {
                if event.event.state == ElementState::Pressed
                    && event.event.logical_key == Key::Named(NamedKey::ArrowDown)
                {
                    note("author:key");
                }
                Ok(())
            });
            action.on_mouse_down(ctx, MouseButton::Left, |_| {
                note("author:down");
                Ok(())
            });
            action.on_clicked(ctx, MouseButton::Left, |_| {
                note("author:click");
                Ok(())
            });
            self.file.configure(
                ctx,
                theme,
                &self.help_menu.context(),
                MenubarButtonProps::default(),
                Default::default(),
                MenubarTriggerEvents::new(|_| {
                    note("author:retired");
                    Ok(ChangeDecision::Accept)
                }),
            )?;
        }
        for (trigger, menu, id, label) in [
            (&mut self.file, self.file_menu.context(), "file", "File"),
            (&mut self.edit, self.edit_menu.context(), "edit", "Edit"),
            (&mut self.view, self.view_menu.context(), "view", "View"),
            (&mut self.help, self.help_menu.context(), "help", "Help"),
        ] {
            let disabled = StateCell::new(id == "view");
            trigger.configure(
                ctx,
                theme,
                &menu,
                MenubarButtonProps {
                    label,
                    disabled: Some(&disabled),
                    ..Default::default()
                },
                Default::default(),
                Default::default(),
            )?;
            trigger.automation_id(id);
        }
        Ok(())
    }
}

#[component(hierarchy:root {group {editing open rename delete} separator sub more})]
struct FileRows {
    #[child]
    root: Rect,
    #[child]
    group: MenubarGroup,
    #[child]
    editing: MenubarLabel,
    #[child]
    open: MenubarItem,
    #[child]
    rename: MenubarItem,
    #[child]
    delete: MenubarItem,
    #[child]
    separator: MenubarSeparator,
    #[child]
    sub: MenubarSub,
    #[child]
    more: MenubarSubTrigger,
}
impl FileRows {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        bar: &MenubarContext,
        menu: &MenubarMenuContext,
    ) -> Result<()> {
        self.group.automation_id("file-group");
        self.editing.configure(theme, "Editing", false);
        self.editing.automation_id("editing");
        self.group.label_by(self.editing.id());
        self.open.configure(
            ctx,
            theme,
            menu,
            MenubarItemProps::new("Open"),
            item_events("open"),
        )?;
        self.open.automation_id("open");
        if std::env::var_os("SHADCN_MENU_ACTIONS").is_some() {
            self.open.on_clicked(ctx, MouseButton::Left, |_| {
                note("open:click");
                Ok(())
            });
        }
        let shortcut_theme = theme.clone();
        self.open
            .adornments()
            .push_with::<MenubarShortcut, _>(move |shortcut, _| {
                shortcut.configure(&shortcut_theme, "Ctrl+O");
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
        self.rename.configure(
            ctx,
            theme,
            menu,
            MenubarItemProps {
                disabled: Some(&StateCell::new(true)),
                inset: true,
                ..MenubarItemProps::new("Rename")
            },
            Default::default(),
        )?;
        self.rename.automation_id("rename");
        self.delete.configure(
            ctx,
            theme,
            menu,
            MenubarItemProps {
                variant: MenubarItemVariant::Destructive,
                ..MenubarItemProps::new("Delete")
            },
            item_events("delete"),
        )?;
        self.delete.automation_id("delete");
        self.separator.configure(theme, bar)?;
        self.separator.automation_id("file-separator");
        let sub_theme = theme.clone();
        self.sub.configure::<BasicRows, _>(
            ctx,
            theme,
            menu,
            &Default::default(),
            DropdownMenuProps::submenu(),
            menu_events("export"),
            move |popup, ctx, menu| {
                popup.surface_mut().automation_id("export-menu");
                popup.body_mut().configure(
                    ctx,
                    &sub_theme,
                    menu,
                    [("csv", "CSV"), ("json", "JSON")],
                )
            },
        )?;
        self.more.configure(
            ctx,
            theme,
            menu,
            &self.sub.context(),
            MenubarItemProps::new("Export"),
            Default::default(),
            Default::default(),
        )?;
        self.more.automation_id("more");
        Ok(())
    }
}

struct EditSelection {
    grid: MenubarCheckboxState,
    density: MenubarRadioState<&'static str>,
}

#[component(hierarchy:root {grid separator radio {compact spacious}})]
struct EditRows {
    #[child]
    root: Rect,
    #[child]
    grid: MenubarCheckboxItem,
    #[child]
    separator: MenubarSeparator,
    #[child]
    radio: MenubarRadioGroup<&'static str>,
    #[child]
    compact: MenubarRadioItem,
    #[child]
    spacious: MenubarRadioItem,
}
impl EditRows {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        bar: &MenubarContext,
        menu: &MenubarMenuContext,
        selection: &EditSelection,
    ) -> Result<()> {
        self.grid.configure(
            ctx,
            theme,
            menu,
            MenubarItemProps::new("Grid"),
            &selection.grid,
            CheckableEvents::new(|value, _| {
                note(format!("grid:{value}"));
                Ok(ChangeDecision::Accept)
            }),
        )?;
        self.grid.automation_id("grid");
        self.separator.configure(theme, bar)?;
        self.separator.automation_id("edit-separator");
        self.radio.configure(
            ctx,
            menu,
            &selection.density,
            MenubarRadioEvents::new(|value, _| {
                note(format!("mode:{value}"));
                Ok(ChangeDecision::Accept)
            }),
        )?;
        let group = self.radio.context();
        for (row, id, label) in [
            (&mut self.compact, "compact", "Compact"),
            (&mut self.spacious, "spacious", "Spacious"),
        ] {
            row.configure(ctx, theme, &group, id, MenubarItemProps::new(label))?;
            row.automation_id(id);
        }
        Ok(())
    }
}
#[component(hierarchy:root {first second})]
struct BasicRows {
    #[child]
    root: Rect,
    #[child]
    first: MenubarItem,
    #[child]
    second: MenubarItem,
}
impl BasicRows {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        menu: &MenubarMenuContext,
        rows: [(&'static str, &'static str); 2],
    ) -> Result<()> {
        for (row, (id, label)) in [&mut self.first, &mut self.second].into_iter().zip(rows) {
            row.configure(
                ctx,
                theme,
                menu,
                MenubarItemProps::new(label),
                item_events(id),
            )?;
            row.automation_id(id);
        }
        Ok(())
    }
}
