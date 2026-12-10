use super::Case;
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        Command,
        build::{BuildContext, Widget},
        elements::Rect,
        errors::Result,
        layout::StyleExt,
        lib::taffy::Dimension,
        macros::component,
        prelude::*,
        var::{State, StateCell},
    },
    navigation_menu::*,
    theme::Theme,
};
use std::{cell::Cell, rc::Rc, sync::Mutex};

pub static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
fn note(value: impl Into<String>) {
    EVENTS
        .lock()
        .expect("navigation journal")
        .push(value.into());
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Explore,
    Guides,
    Disabled,
}

fn value(section: Option<&Section>) -> &'static str {
    match section {
        Some(Section::Explore) => "explore",
        Some(Section::Guides) => "guides",
        Some(Section::Disabled) => "disabled",
        None => "-",
    }
}

#[component(hierarchy:root)]
pub struct Scene {
    #[child]
    root: DirectionProvider<Page>,
}

#[component(hierarchy:root {before navigation after})]
struct Page {
    #[child]
    root: Rect,
    #[child]
    before: Button,
    #[child]
    navigation: NavigationMenu<Section, DirectionProvider<NavigationMenuList<Strip>>>,
    #[child]
    after: Button,
}
#[component(hierarchy:root {explore guides disabled docs})]
struct Strip {
    #[child]
    root: Rect,
    #[child]
    explore: DirectionProvider<NavigationMenuItem<Explore>>,
    #[child]
    guides: NavigationMenuItem<NavigationMenuTrigger>,
    #[child]
    disabled: NavigationMenuItem<NavigationMenuTrigger>,
    #[child]
    docs: NavigationMenuItem<NavigationMenuLink>,
}
#[component(hierarchy:root {trigger indicator})]
struct Explore {
    #[child]
    root: Rect,
    #[child]
    trigger: DirectionProvider<NavigationMenuTrigger>,
    #[child]
    indicator: NavigationMenuIndicator,
}

impl Scene {
    pub fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme, case: &Case) -> Result<()> {
        self.root
            .configure(ctx, Some(&StateCell::new(case.direction)))?;
        let page = &mut self.root.root;
        page.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background);
        for (button, id, label, x, y) in [
            (&mut page.before, "before", "Before", 24.0, 12.0),
            (
                &mut page.after,
                "after",
                "After",
                if case.edge { 190.0 } else { 470.0 },
                68.0,
            ),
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
        let committed = State::new(None);
        let pending = Rc::new(Cell::new(None));
        let state = if case.controlled_focus {
            let pending = pending.clone();
            let commit_value = committed.clone();
            page.root.register_command(
                ctx,
                &Command::new("navigation.commit", "Commit navigation value", move |_| {
                    if let Some(value) = pending.take() {
                        commit_value.set(value);
                    }
                    Ok(())
                }),
            )?;
            NavigationMenuState::controlled(committed)
        } else {
            NavigationMenuState::<Section>::default()
        };
        let controlled = case.controlled_focus;
        state.orientation.set(case.orientation);
        let nav = &mut page.navigation;
        nav.configure(
            ctx,
            theme,
            &state,
            NavigationMenuProps {
                accessible_name: Some("Workspace"),
                ..Default::default()
            },
            NavigationMenuEvents::new(move |selected, event| {
                if controlled {
                    pending.set(Some(selected.copied()));
                }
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
                note(format!("{}:{reason}", value(selected)));
                Ok(())
            }),
        )?;
        nav.root
            .position(absolute())
            .inset_left(px(if case.edge { 260.0 } else { 24.0 }))
            .inset_top(px(68.0))
            .automation_id("nav");
        let menu = nav.context();
        let list = nav.body_mut();
        let scoped = if case.scoped_direction {
            Direction::Rtl
        } else {
            case.direction
        };
        list.configure(ctx, Some(&StateCell::new(scoped)))?;
        list.root.root.automation_id("list");
        let strip = list.root.body_mut();
        if case.orientation == Orientation::Vertical {
            strip
                .root
                .flex_direction(flex_column())
                .align_items(align_stretch());
        }
        strip
            .explore
            .configure(ctx, Some(&StateCell::new(scoped)))?;
        let explore_item = &mut strip.explore.root;
        explore_item.root.automation_id("explore-item");
        let explore = explore_item.context(ctx, &menu, Section::Explore)?;
        let trigger = &mut explore_item.body_mut().trigger;
        let trigger_direction = StateCell::new(
            if case.scoped_direction && case.orientation == Orientation::Horizontal {
                Direction::Ltr
            } else {
                scoped
            },
        );
        trigger.configure(ctx, Some(&trigger_direction))?;
        page.root.register_command(
            ctx,
            &Command::new(
                "navigation.flip-direction",
                "Switch trigger direction",
                move |_| {
                    trigger_direction.set(if trigger_direction.get_val() == Direction::Rtl {
                        Direction::Ltr
                    } else {
                        Direction::Rtl
                    });
                    Ok(())
                },
            ),
        )?;
        let trigger = &mut trigger.root;
        trigger.configure(
            ctx,
            theme,
            &explore,
            NavigationMenuTriggerProps::new("Explore"),
        )?;
        trigger.label(theme, "Explore");
        trigger.inner.root.automation_id("explore");
        let indicator = &mut explore_item.body_mut().indicator;
        indicator.configure(theme);
        indicator
            .root
            .position(absolute())
            .width(pct(100.0))
            .inset_top(px(36.0));
        if let Some(height) = super::dimension("SHADCN_INDICATOR_HEIGHT")? {
            indicator.root.height(px(height));
        }
        strip.guides.root.automation_id("guides-item");
        let guides = strip.guides.context(ctx, &menu, Section::Guides)?;
        strip.guides.body_mut().configure(
            ctx,
            theme,
            &guides,
            NavigationMenuTriggerProps::new("Guides"),
        )?;
        strip.guides.body_mut().label(theme, "Guides");
        strip.guides.body_mut().inner.root.automation_id("guides");
        strip.disabled.root.automation_id("disabled-item");
        let disabled = strip.disabled.context(ctx, &menu, Section::Disabled)?;
        let blocked = StateCell::new(true);
        strip.disabled.body_mut().configure(
            ctx,
            theme,
            &disabled,
            NavigationMenuTriggerProps {
                disabled: Some(&blocked),
                ..NavigationMenuTriggerProps::new("Disabled")
            },
        )?;
        strip.disabled.body_mut().label(theme, "Disabled");
        strip
            .disabled
            .body_mut()
            .inner
            .root
            .automation_id("disabled");
        strip.docs.root.automation_id("docs-item");
        let docs = strip.docs.body_mut();
        docs.configure(
            ctx,
            theme,
            NavigationMenuLinkScope::List(&menu),
            NavigationMenuLinkProps {
                style: Some(navigation_menu_trigger_style()),
                ..NavigationMenuLinkProps::new("Docs", "/docs")
            },
            route(),
        )?;
        docs.label(theme, "Docs");
        docs.root.automation_id("docs");

        let positioner = nav.positioner_mut();
        positioner.surface_mut().automation_id("popup");
        positioner.positioner_mut().automation_id("positioner");
        let width = StateCell::new(Dimension::length(220.0));
        let grow = width.clone();
        page.root.register_command(
            ctx,
            &Command::new("navigation.grow", "Grow active panel", move |_| {
                grow.set(Dimension::length(276.0));
                Ok(())
            }),
        )?;
        let colors = theme.clone();
        positioner.mount_content::<_, ExploreLinks, _>(
            ctx,
            theme,
            &explore,
            false,
            move |panel, ctx, content| {
                panel.root.automation_id("explore-content").width(&width);
                let links = panel.body_mut();
                link(
                    &mut links.overview,
                    ctx,
                    &colors,
                    content,
                    Link {
                        id: "overview",
                        name: "Overview",
                        href: "/overview",
                        close: false,
                        active: false,
                    },
                )?;
                link(
                    &mut links.details,
                    ctx,
                    &colors,
                    content,
                    Link {
                        id: "details",
                        name: "Details",
                        href: "/details",
                        close: true,
                        active: false,
                    },
                )
            },
        )?;
        let colors = theme.clone();
        let guide_width = if case.edge { 300.0 } else { 260.0 };
        positioner.mount_content::<_, GuideLinks, _>(
            ctx,
            theme,
            &guides,
            true,
            move |panel, ctx, content| {
                panel
                    .root
                    .automation_id("guides-content")
                    .width(px(guide_width));
                let links = panel.body_mut();
                link(
                    &mut links.start,
                    ctx,
                    &colors,
                    content,
                    Link {
                        id: "start",
                        name: "Quick start",
                        href: "/start",
                        close: false,
                        active: false,
                    },
                )?;
                link(
                    &mut links.releases,
                    ctx,
                    &colors,
                    content,
                    Link {
                        id: "releases",
                        name: "Release notes",
                        href: "/releases",
                        close: false,
                        active: true,
                    },
                )?;
                link(
                    &mut links.examples,
                    ctx,
                    &colors,
                    content,
                    Link {
                        id: "examples",
                        name: "Examples",
                        href: "/examples",
                        close: true,
                        active: false,
                    },
                )
            },
        )?;
        Ok(())
    }
}
#[component(hierarchy:root {overview details})]
struct ExploreLinks {
    #[child]
    root: Rect,
    #[child]
    overview: NavigationMenuLink,
    #[child]
    details: NavigationMenuLink,
}
#[component(hierarchy:root {start releases examples})]
struct GuideLinks {
    #[child]
    root: Rect,
    #[child]
    start: NavigationMenuLink,
    #[child]
    releases: NavigationMenuLink,
    #[child]
    examples: NavigationMenuLink,
}
struct Link {
    id: &'static str,
    name: &'static str,
    href: &'static str,
    close: bool,
    active: bool,
}
fn route() -> NavigationMenuLinkEvents {
    NavigationMenuLinkEvents::new(|href, _| {
        note(href);
        Ok(())
    })
}
fn link(
    row: &mut NavigationMenuLink,
    ctx: &mut BuildContext,
    theme: &Theme,
    content: &NavigationMenuContentContext<Section>,
    link: Link,
) -> Result<()> {
    let active = StateCell::new(link.active);
    row.configure(
        ctx,
        theme,
        NavigationMenuLinkScope::Content(content),
        NavigationMenuLinkProps {
            active: Some(&active),
            close_on_click: link.close,
            ..NavigationMenuLinkProps::new(link.name, link.href)
        },
        route(),
    )?;
    row.label(theme, link.name);
    row.root.automation_id(link.id);
    Ok(())
}
