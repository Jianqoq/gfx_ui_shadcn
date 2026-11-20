use crate::{
    bubble::{Bubble, BubbleGroup, BubbleReactions},
    data::{DataAttributes, Reading, SourceElement},
    navigation_menu::{
        NavigationMenu, NavigationMenuItem, NavigationMenuLink, NavigationMenuLinkEvents,
        NavigationMenuLinkProps, NavigationMenuLinkScope, NavigationMenuList, NavigationMenuState,
        NavigationMenuTrigger, NavigationMenuTriggerProps,
    },
    pagination::{PaginationLink, PaginationLinkProps, PaginationNext, PaginationPrevious},
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
use gfx_ui::{
    build::{BuildContext, Widget},
    layout::StyleExt,
    lib::taffy::Display,
    macros::component,
    prelude::*,
    testing::{settled_semantic_snapshot, with_build_context},
    var::StateCell,
};
use serde_json::Value;
use sha2::{Digest, Sha256};

type TriggerMenu = NavigationMenu<
    usize,
    NavigationMenuList<NavigationMenuItem<DataAttributes<NavigationMenuTrigger>>>,
>;
type LinkMenu = NavigationMenu<usize, NavigationMenuList<NavigationMenuItem<NavigationMenuLink>>>;

#[component(hierarchy:root {trigger_bubble {trigger_row {trigger_menu}} nav_bubble {nav_row {nav_menu}} page_bubble {page_row {page}} previous_bubble {previous_row {previous}} next_bubble {next_row {next}}})]
struct Scene {
    #[child]
    root: BubbleGroup,
    #[child]
    trigger_bubble: Bubble,
    #[child]
    trigger_row: BubbleReactions,
    #[child]
    trigger_menu: TriggerMenu,
    #[child]
    nav_bubble: Bubble,
    #[child]
    nav_row: BubbleReactions,
    #[child]
    nav_menu: LinkMenu,
    #[child]
    page_bubble: Bubble,
    #[child]
    page_row: BubbleReactions,
    #[child]
    page: PaginationLink,
    #[child]
    previous_bubble: Bubble,
    #[child]
    previous_row: BubbleReactions,
    #[child]
    previous: PaginationPrevious,
    #[child]
    next_bubble: Bubble,
    #[child]
    next_row: BubbleReactions,
    #[child]
    next: PaginationNext,
}

impl Scene {
    fn trigger(&mut self) -> &mut DataAttributes<NavigationMenuTrigger> {
        self.trigger_menu.body_mut().body_mut().body_mut().as_mut()
    }

    fn link(&mut self) -> &mut NavigationMenuLink {
        self.nav_menu.body_mut().body_mut().body_mut().as_mut()
    }

    fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) {
        self.root.configure(ctx).unwrap();
        self.root.width(px(420.0)).gap(px(44.0));
        theme.provide_text_style(ctx, self.root.id()).unwrap();
        for bubble in [
            &mut self.trigger_bubble,
            &mut self.nav_bubble,
            &mut self.page_bubble,
            &mut self.previous_bubble,
            &mut self.next_bubble,
        ] {
            bubble.configure(ctx, Default::default()).unwrap();
            bubble.width(px(200.0)).height(px(54.0));
        }
        for row in [
            &mut self.trigger_row,
            &mut self.nav_row,
            &mut self.page_row,
            &mut self.previous_row,
            &mut self.next_row,
        ] {
            row.configure(ctx, theme, Default::default()).unwrap();
        }

        self.trigger_menu
            .configure(
                ctx,
                theme,
                &NavigationMenuState::default(),
                Default::default(),
                Default::default(),
            )
            .unwrap();
        self.nav_menu
            .configure(
                ctx,
                theme,
                &NavigationMenuState::default(),
                Default::default(),
                Default::default(),
            )
            .unwrap();
        let menu = self.nav_menu.context();
        self.link()
            .configure(
                ctx,
                theme,
                NavigationMenuLinkScope::List(&menu),
                NavigationMenuLinkProps::new("Help", "#help"),
                NavigationMenuLinkEvents::default(),
            )
            .unwrap();
        self.link().label(theme, "Help");

        self.previous
            .configure(ctx, theme, Default::default(), Default::default())
            .unwrap();
        self.next
            .configure(ctx, theme, Default::default(), Default::default())
            .unwrap();
    }

    fn probes(&mut self) -> [(gfx_ui::ids::ElementId, gfx_ui::ids::ElementId); 5] {
        [
            (self.trigger_row.id(), self.trigger().id()),
            (self.nav_row.id(), self.link().id()),
            (self.page_row.id(), self.page.id()),
            (self.previous_row.id(), self.previous.id()),
            (self.next_row.id(), self.next.id()),
        ]
    }
}

fn compare(ctx: &mut BuildContext, theme: &Theme, states: &[Value], failures: &mut Vec<String>) {
    ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
    let mut scene = Scene::build(ctx).unwrap();
    scene.configure(ctx, theme);
    let reading = Reading::new(ctx, std::rc::Weak::new());
    let menu = scene.trigger_menu.context();
    let item = scene
        .trigger_menu
        .body_mut()
        .body_mut()
        .context(ctx, &menu, 1)
        .unwrap();
    let retained = scene.probes();
    let disabled = StateCell::new(false);
    let active_page = StateCell::new(false);
    for state in states {
        let phase = state["phase"].as_str().unwrap();
        let inactive = phase == "disabled";
        disabled.set(inactive);
        active_page.set(inactive);
        scene
            .trigger()
            .root
            .configure(
                ctx,
                theme,
                &item,
                NavigationMenuTriggerProps {
                    disabled: Some(&disabled),
                    ..NavigationMenuTriggerProps::new("Workspace")
                },
            )
            .unwrap();
        scene.trigger().root.label(theme, "Workspace");
        scene
            .trigger()
            .set_source_element(ctx, (phase == "custom").then_some(SourceElement::Other))
            .unwrap();
        scene
            .page
            .configure(
                ctx,
                theme,
                PaginationLinkProps {
                    label: "2",
                    is_active: Some(&active_page),
                    ..Default::default()
                },
                Default::default(),
            )
            .unwrap();

        let display = if phase == "css-hidden" {
            Display::None
        } else {
            Display::Flex
        };
        scene.trigger().display(display);
        scene.link().display(display);
        scene.page.display(display);
        scene.previous.display(display);
        scene.next.display(display);

        settled_semantic_snapshot(scene.as_mut(), ctx, (420.0, 520.0)).unwrap();
        assert_eq!(retained, scene.probes());
        for ((row, control), part) in retained.into_iter().zip(state["parts"].as_array().unwrap()) {
            let name = part["id"].as_str().unwrap();
            let expected_tag = match part["tag"].as_str().unwrap() {
                "a" => SourceElement::Link,
                "button" => SourceElement::Button,
                "span" => SourceElement::Other,
                _ => unreachable!("unexpected Chromium element"),
            };
            if reading.element(ctx, control) != Some(expected_tag) {
                failures.push(format!(
                    "{phase} {name}: missing source tag {}",
                    part["tag"]
                ));
            }
            for attribute in ["slot", "active"] {
                let actual = reading.read(ctx, control, attribute, str::to_owned);
                let expected = part[attribute].as_str();
                if actual.as_deref() != expected {
                    failures.push(format!(
                        "{phase} {name}: {attribute} native {actual:?}, Chromium {expected:?}"
                    ));
                }
            }
            let pads = ctx.tree.layout(row).unwrap().padding;
            let actual = [pads.left, pads.top, pads.right, pads.bottom].map(f64::from);
            let expected: [f64; 4] = std::array::from_fn(|i| part["padding"][i].as_f64().unwrap());
            if actual != expected {
                failures.push(format!(
                    "{phase} {name}: native {actual:?}, Chromium {expected:?}"
                ));
            }
        }
    }
}

#[test]
fn navigation_source_tags_match_browser_reaction_padding() {
    let oracle: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/bubble-navigation-source-tags-browser.json"
    ))
    .unwrap();
    for (relative, hash) in oracle["sources"].as_object().unwrap() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
        let source = std::fs::read(path).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(source)),
            hash.as_str().unwrap(),
            "{relative}"
        );
    }
    let states = oracle["states"].as_array().unwrap();
    assert_eq!(states.len(), 5);
    let profiles = oracle["profiles"].as_array().unwrap();
    assert_eq!(profiles.len(), 4);
    let mut failures = Vec::new();
    for profile in profiles {
        let theme = Theme::new(
            if profile["mode"] == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if profile["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        with_build_context(|ctx| compare(ctx, &theme, states, &mut failures));
    }
    assert!(
        failures.is_empty(),
        "{} mismatches:\n{}",
        failures.len(),
        failures.into_iter().take(35).collect::<Vec<_>>().join("\n")
    );
}
