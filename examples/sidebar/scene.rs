use super::Case;
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    gfx_ui::{
        Brush,
        build::{BuildContext, Widget},
        command::Command,
        elements::{Empty, Rect, Text},
        ids::ElementId,
        layout::StyleExt,
        macros::component,
        prelude::*,
        text::TextWeight,
        var::{Derived, StateCell},
    },
    input::{InputEvents, InputProps, InputState},
    sidebar::*,
    theme::Theme,
    tooltip::TooltipTriggerOptions,
};
use std::time::Duration;

const DASHBOARD: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="7" height="9" x="3" y="3" rx="1"/><rect width="7" height="5" x="14" y="3" rx="1"/><rect width="7" height="9" x="14" y="12" rx="1"/><rect width="7" height="5" x="3" y="16" rx="1"/></svg>"#;
const FOLDER: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6A2 2 0 0 1 18.46 20H4a2 2 0 0 1-2-2V6c0-1.1.9-2 2-2h3.9c.7 0 1.3.3 1.7.9l1 1.2c.4.6 1 .9 1.7.9H18a2 2 0 0 1 2 2v1"/></svg>"#;
const MORE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/></svg>"#;
const ADD: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M5 12h14M12 5v14"/></svg>"#;
const SETTINGS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.38a2 2 0 0 0-.73-2.73l-.15-.09a2 2 0 0 1-1-1.74v-.51a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/><circle cx="12" cy="12" r="3"/></svg>"#;

#[component(hierarchy:root {left main right})]
pub struct Page {
    #[child]
    root: Empty,
    #[child]
    left: Sidebar<Panel>,
    #[child]
    main: SidebarInset<Main>,
    #[child]
    right: Sidebar<Panel>,
}
#[component(hierarchy:root {toolbar {toggle title} action_row {outside}})]
struct Main {
    #[child]
    root: Empty,
    #[child]
    toolbar: Rect,
    #[child]
    toggle: SidebarTrigger,
    #[child]
    title: Text,
    #[child]
    action_row: Rect,
    #[child]
    outside: Button,
}
#[component(hierarchy:root {header {brand filter} separator content footer {footer_line {footer_text}} rail})]
struct Panel {
    #[child]
    root: Empty,
    #[child]
    header: SidebarHeader<Rect>,
    #[child]
    brand: Text,
    #[child]
    filter: SidebarInput,
    #[child]
    separator: SidebarSeparator,
    #[child]
    content: SidebarContent<Menu>,
    #[child]
    footer: SidebarFooter<Rect>,
    #[child]
    footer_line: Rect,
    #[child]
    footer_text: Text,
    #[child]
    rail: SidebarRail,
}
#[component(hierarchy:root {group {label add content {menu {overview_row {overview actions} projects_row {projects badge sub} settings_row {settings} loading_row {skeleton}}}} archive {archive_text}})]
struct Menu {
    #[child]
    root: Rect,
    #[child]
    group: SidebarGroup<Rect>,
    #[child]
    label: SidebarGroupLabel,
    #[child]
    add: SidebarGroupAction,
    #[child]
    content: SidebarGroupContent<Rect>,
    #[child]
    menu: SidebarMenu<Rect>,
    #[child]
    overview_row: SidebarMenuItem<Rect>,
    #[child]
    overview: SidebarMenuButton,
    #[child]
    actions: SidebarMenuAction,
    #[child]
    projects_row: SidebarMenuItem<Rect>,
    #[child]
    projects: SidebarMenuButton,
    #[child]
    badge: SidebarMenuBadge,
    #[child]
    sub: SidebarMenuSub<SidebarMenuSubItem<SidebarMenuSubButton>>,
    #[child]
    settings_row: SidebarMenuItem<Rect>,
    #[child]
    settings: SidebarMenuButton,
    #[child]
    loading_row: SidebarMenuItem<Rect>,
    #[child]
    skeleton: SidebarMenuSkeleton,
    #[child]
    archive: Rect,
    #[child]
    archive_text: Text,
}

pub type Scene = SidebarProvider<Page>;

pub fn configure(
    scene: &mut Scene,
    ctx: &mut BuildContext,
    owner: ElementId,
    case: &Case,
) -> anyhow::Result<()> {
    let theme = case.theme();
    let state = InputState::default();
    let actions = StateCell::new(0_u32);
    scene.configure(
        ctx,
        &theme,
        SidebarProviderProps {
            width: if case.scene == "inline" { 220.0 } else { 256.0 },
            ..Default::default()
        },
        SidebarProviderEvents::default(),
    )?;
    scene.root.height(px(540.0));
    let context = scene.context();
    let (left, right) = (&mut scene.content.left, &mut scene.content.right);
    let panel = if case.right() {
        left.visible(false);
        right
    } else {
        right.visible(false);
        left
    };
    let skin = theme.clone();
    let read_context = context.clone();
    let clicks = actions.clone();
    let read = Command::new("sidebar.read", "Read Sidebar state", move |_| {
        super::capture::report(
            read_context.open()?,
            read_context.open_mobile()?,
            read_context.is_mobile()?,
            clicks.get_val(),
        );
        Ok(())
    });
    ctx.register_command(owner, &read)?;
    let inline = case.scene == "inline";
    panel.configure(
        ctx,
        &theme,
        &context,
        case.props(),
        move |body, ctx, panel| {
            ctx.register_command(body.id(), &read)?;
            body.configure(ctx, &skin, panel, &state, actions.clone(), inline)
        },
    )?;
    let main = &mut scene.content.main;
    main.configure(&theme);
    main.automation_id("main");
    main.content
        .toolbar
        .pad(px(16.0))
        .align_items(align_center())
        .gap(px(12.0));
    main.content
        .toggle
        .configure(ctx, &theme, &context, ButtonEvents::default())?;
    main.content.toggle.automation_id("toggle");
    let tokens = theme.tokens.clone();
    main.content
        .title
        .text("Projects".to_owned())
        .font_size(20.0)
        .line_height(28.0)
        .weight(TextWeight::SEMIBOLD)
        .color(Derived::computed_eq([tokens.dependency()], move || {
            Brush::Solid(tokens.get_val().foreground)
        }));
    main.content
        .action_row
        .pad_left(px(16.0))
        .pad_right(px(16.0))
        .align_items(align_start());
    main.content.outside.configure(
        ctx,
        &theme,
        ButtonProps {
            label: "Outside action",
            variant: ButtonVariant::Outline,
            ..Default::default()
        },
        ButtonEvents::default(),
    )?;
    main.content.outside.automation_id("outside");
    Ok(())
}

impl Panel {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        panel: &SidebarPanelContext,
        filter: &InputState,
        actions: StateCell<u32>,
        inline: bool,
    ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        let provider = panel.provider()?;
        self.header.configure(ctx, theme)?;
        self.header.automation_id("header");
        self.brand
            .text("Workspace".to_owned())
            .font_size(14.0)
            .line_height(28.0)
            .weight(TextWeight::SEMIBOLD)
            .height(px(28.0));
        // A blinking caret is a repeating animation. Keep this decoration still so the
        // scenario can wait for the Sidebar, Tooltip and Sheet transitions to settle.
        let still = Theme {
            motion: StateCell::new(gfx_ui_shadcn::gfx_ui::motion::MotionPolicy::Instant),
            ..theme.clone()
        };
        self.filter.configure(
            ctx,
            &still,
            filter,
            InputProps {
                accessible_name: "Find projects",
                placeholder: "Find projects",
            },
            InputEvents::default(),
        )?;
        self.filter.automation_id("filter");
        self.separator.configure(theme);
        self.separator.automation_id("separator");
        self.content.configure(ctx, theme)?;
        self.content.automation_id("scroll");
        self.content
            .root
            .content_mut()
            .configure(ctx, theme, &provider, actions)?;
        self.footer.configure(ctx, theme)?;
        self.footer.automation_id("footer");
        self.footer_line
            .height(px(24.0))
            .align_items(align_center());
        self.footer_text
            .text("Signed in".to_owned())
            .font_size(14.0)
            .line_height(20.0)
            .min_width(px(0.0));
        if inline {
            self.rail.visible(false);
        } else {
            self.rail.configure(ctx, theme, panel)?;
        }
        Ok(())
    }
}

impl Menu {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        provider: &SidebarContext,
        actions: StateCell<u32>,
    ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        self.group.configure(ctx, theme)?;
        self.label.configure(ctx, theme, "Navigation")?;
        self.label.automation_id("group-label");
        self.add.configure(
            ctx,
            theme,
            SidebarActionProps {
                label: "Add project",
                icon: Some(ADD),
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.add.automation_id("add");
        self.content.configure(ctx, theme)?;
        self.menu.configure(ctx, theme)?;
        self.overview_row.configure(ctx, theme)?;
        self.overview.configure(
            ctx,
            theme,
            SidebarMenuButtonProps {
                label: "Overview",
                icon: Some(DASHBOARD),
                active: true,
                provider: Some(provider),
                tooltip: Some(SidebarTooltip {
                    trigger: TooltipTriggerOptions {
                        delay: Some(Duration::ZERO),
                        ..Default::default()
                    },
                    ..SidebarTooltip::new("Open overview")
                }),
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.overview.automation_id("overview");
        self.actions.configure(
            ctx,
            theme,
            SidebarActionProps {
                label: "Overview actions",
                icon: Some(MORE),
                show_on_hover: true,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                actions.set(actions.get_val() + 1);
                Ok(())
            }),
        )?;
        self.actions.automation_id("actions");
        self.projects_row.configure(ctx, theme)?;
        self.projects.configure(
            ctx,
            theme,
            SidebarMenuButtonProps {
                label: "Projects",
                icon: Some(FOLDER),
                size: SidebarMenuButtonSize::Small,
                variant: SidebarMenuButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.projects.automation_id("projects");
        self.badge.configure(theme, "12");
        self.badge.automation_id("badge");
        self.sub.configure(theme);
        self.sub.automation_id("submenu");
        self.sub.content.configure(ctx, theme)?;
        self.sub.content.root.configure(
            ctx,
            theme,
            SidebarMenuSubButtonProps {
                label: "Recent projects",
                href: Some("#recent"),
                active: true,
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.sub.content.root.automation_id("recent");
        self.settings_row.configure(ctx, theme)?;
        self.settings.configure(
            ctx,
            theme,
            SidebarMenuButtonProps {
                label: "Settings",
                icon: Some(SETTINGS),
                size: SidebarMenuButtonSize::Large,
                disabled: Some(&StateCell::new(true)),
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.settings.automation_id("settings");
        self.loading_row.configure(ctx, theme)?;
        let loading = Theme {
            motion: StateCell::new(gfx_ui_shadcn::gfx_ui::motion::MotionPolicy::Instant),
            ..theme.clone()
        };
        self.skeleton.configure(ctx, &loading, true, Some(65.0))?;
        self.archive.height(px(380.0)).flex_shrink(0.0).pad(px(8.0));
        self.archive_text
            .text("Projects archive".to_owned())
            .font_size(14.0)
            .line_height(20.0)
            .automation_id("scroll-mark");
        Ok(())
    }
}
