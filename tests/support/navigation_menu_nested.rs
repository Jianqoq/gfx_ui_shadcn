use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        errors::Result,
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::batch,
    },
    navigation_menu::*,
    theme::Theme,
};
use std::sync::Mutex;

pub static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
pub type SetPanels = Box<dyn Fn(bool, bool)>;

#[derive(Clone, Copy, PartialEq)]
enum Destination {
    Browse,
}

type OuterMenu = NavigationMenu<Destination, NavigationMenuList<OuterList>>;
type InnerMenu = NavigationMenu<u8, NavigationMenuList<InnerList>>;

#[component(hierarchy:root {menu})]
pub struct NestedScene {
    #[child]
    root: Rect,
    #[child]
    menu: OuterMenu,
}

#[component(hierarchy:root {browse archive})]
struct OuterList {
    #[child]
    root: Rect,
    #[child]
    browse: NavigationMenuItem<NavigationMenuTrigger>,
    #[child]
    archive: NavigationMenuItem<NavigationMenuLink>,
}

#[component(hierarchy:root {overview nested support})]
struct OuterPanel {
    #[child]
    root: Rect,
    #[child]
    overview: NavigationMenuLink,
    #[child]
    nested: InnerMenu,
    #[child]
    support: NavigationMenuLink,
}

#[component(hierarchy:root {versions settings})]
struct InnerList {
    #[child]
    root: Rect,
    #[child]
    versions: NavigationMenuItem<NavigationMenuTrigger>,
    #[child]
    settings: NavigationMenuItem<NavigationMenuLink>,
}

#[component(hierarchy:root {current history})]
struct InnerPanel {
    #[child]
    root: Rect,
    #[child]
    current: NavigationMenuLink,
    #[child]
    history: NavigationMenuLink,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Cancel {
    #[default]
    Neither,
    Primary,
    Nested,
}

impl NestedScene {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        cancel: Cancel,
        initially_open: bool,
        keep_outer_mounted: bool,
    ) -> anyhow::Result<SetPanels> {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background)
            .flex_direction(flex_column())
            .align_items(align_start())
            .pad(px(24.0));
        let menu = &mut self.menu;
        menu.root.automation_id("primary");
        let outer = NavigationMenuState::new(initially_open.then_some(Destination::Browse));
        let inner = NavigationMenuState::new(initially_open.then_some(1));
        inner.orientation.set(Orientation::Vertical);
        let inner_panel = inner.clone();
        menu.configure(
            ctx,
            theme,
            &outer,
            NavigationMenuProps {
                accessible_name: Some("Workspace"),
                ..Default::default()
            },
            menu_events("primary", "browse", cancel == Cancel::Primary),
        )?;
        let context = menu.context();
        let items = menu.body_mut().body_mut();
        let browse = items.browse.context(ctx, &context, Destination::Browse)?;
        let trigger = items.browse.body_mut();
        trigger.configure(
            ctx,
            theme,
            &browse,
            NavigationMenuTriggerProps::new("Browse"),
        )?;
        trigger.label(theme, "Browse");
        trigger.inner.root.automation_id("browse");
        link(
            items.archive.body_mut(),
            ctx,
            theme,
            NavigationMenuLinkScope::List(&context),
            "archive",
            "Archive",
            false,
        )?;

        let colors = theme.clone();
        menu.positioner_mut().mount_content::<_, OuterPanel, _>(
            ctx,
            theme,
            &browse,
            keep_outer_mounted,
            move |panel, ctx, content| {
                panel.root.width(px(245.0)).automation_id("browse-panel");
                let body = panel.body_mut();
                link(
                    &mut body.overview,
                    ctx,
                    &colors,
                    NavigationMenuLinkScope::Content(content),
                    "overview",
                    "Overview",
                    false,
                )?;
                configure_inner(&mut body.nested, ctx, &colors, &inner_panel, cancel)?;
                link(
                    &mut body.support,
                    ctx,
                    &colors,
                    NavigationMenuLinkScope::Content(content),
                    "support",
                    "Support",
                    false,
                )
            },
        )?;
        Ok(Box::new(move |outer_open, inner_open| {
            batch(|| {
                inner.value.set(inner_open.then_some(1));
                outer.value.set(outer_open.then_some(Destination::Browse));
            })
        }))
    }
}

fn configure_inner(
    menu: &mut InnerMenu,
    ctx: &mut BuildContext,
    theme: &Theme,
    state: &NavigationMenuState<u8>,
    cancel: Cancel,
) -> Result<()> {
    menu.root.automation_id("nested");
    menu.configure(
        ctx,
        theme,
        state,
        NavigationMenuProps {
            accessible_name: Some("Sections"),
            ..Default::default()
        },
        menu_events("nested", "versions", cancel == Cancel::Nested),
    )?;
    let context = menu.context();
    let list = menu.body_mut().body_mut();
    list.root
        .flex_direction(flex_column())
        .align_items(align_stretch());
    let versions = list.versions.context(ctx, &context, 1)?;
    let trigger = list.versions.body_mut();
    trigger.configure(
        ctx,
        theme,
        &versions,
        NavigationMenuTriggerProps::new("Versions"),
    )?;
    trigger.label(theme, "Versions");
    trigger.inner.root.automation_id("versions");
    link(
        list.settings.body_mut(),
        ctx,
        theme,
        NavigationMenuLinkScope::List(&context),
        "settings",
        "Settings",
        false,
    )?;

    let colors = theme.clone();
    menu.positioner_mut().mount_content::<_, InnerPanel, _>(
        ctx,
        theme,
        &versions,
        false,
        move |panel, ctx, content| {
            panel.root.width(px(190.0)).automation_id("versions-panel");
            let body = panel.body_mut();
            link(
                &mut body.current,
                ctx,
                &colors,
                NavigationMenuLinkScope::Content(content),
                "current",
                "Current version",
                false,
            )?;
            link(
                &mut body.history,
                ctx,
                &colors,
                NavigationMenuLinkScope::Content(content),
                "history",
                "Version history",
                true,
            )
        },
    )?;
    Ok(())
}

fn menu_events<T: Clone + PartialEq + 'static>(
    owner: &'static str,
    key: &'static str,
    cancel: bool,
) -> NavigationMenuEvents<T> {
    NavigationMenuEvents::new(move |value, event| {
        let reason = match event.reason {
            NavigationMenuChangeReason::Programmatic => "programmatic",
            NavigationMenuChangeReason::TriggerHover => "trigger-hover",
            NavigationMenuChangeReason::TriggerPress => "trigger-press",
            NavigationMenuChangeReason::ListNavigation => "list-navigation",
            NavigationMenuChangeReason::EscapeKey => "escape-key",
            NavigationMenuChangeReason::FocusOut => "focus-out",
            NavigationMenuChangeReason::OutsidePress => "outside-press",
            NavigationMenuChangeReason::LinkPress => "link-press",
        };
        let selected = if value.is_some() { key } else { "-" };
        EVENTS
            .lock()
            .unwrap()
            .push(format!("{owner}:{selected}:{reason}"));
        if cancel && event.reason == NavigationMenuChangeReason::LinkPress {
            event.cancel();
        }
        Ok(())
    })
}

fn link<T: Clone + PartialEq + 'static>(
    link: &mut NavigationMenuLink,
    ctx: &mut BuildContext,
    theme: &Theme,
    scope: NavigationMenuLinkScope<'_, T>,
    id: &str,
    label: &str,
    close_on_click: bool,
) -> Result<()> {
    let href = format!("/{id}");
    link.configure(
        ctx,
        theme,
        scope,
        NavigationMenuLinkProps {
            close_on_click,
            ..NavigationMenuLinkProps::new(label, &href)
        },
        NavigationMenuLinkEvents::new(|href, _| {
            EVENTS.lock().unwrap().push(format!("link:{href}"));
            Ok(())
        }),
    )?;
    link.label(theme, label);
    link.root.automation_id(id);
    Ok(())
}
