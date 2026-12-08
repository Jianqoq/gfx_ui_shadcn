//! Release coverage of typed ownership, live geometry and the nonmodal shared popup.
#[path = "support/frames.rs"]
mod frames;
#[path = "support/navigation_menu_nested.rs"]
mod nested;

use gfx_ui_shadcn::{
    direction::{Direction, DirectionProvider, DirectionReading, use_direction},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationSnapshot, SemanticRole},
        testing::with_build_context,
        var::{State, StateCell},
    },
    navigation_menu::*,
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Destination {
    Workspace,
    ReleaseNotes,
}

#[component(hierarchy:root {workspace releases})]
struct Entries {
    #[child]
    root: Rect,
    #[child]
    workspace: NavigationMenuItem<NavigationMenuTrigger>,
    #[child]
    releases: NavigationMenuItem<NavigationMenuTrigger>,
}

type Menu = NavigationMenu<Destination, NavigationMenuList<Entries>>;

fn setup(
    ctx: &mut BuildContext,
    state: &NavigationMenuState<Destination>,
    events: NavigationMenuEvents<Destination>,
    disabled: &StateCell<bool>,
) -> anyhow::Result<Box<Menu>> {
    let theme = Theme::default();
    theme.motion.set(MotionPolicy::Instant);
    let mut menu = Menu::build(ctx)?;
    menu.configure(
        ctx,
        &theme,
        state,
        NavigationMenuProps {
            accessible_name: Some("Workspaces"),
            ..Default::default()
        },
        events,
    )?;
    menu.root.automation_id("menu");
    let context = menu.context();
    let list = menu.body_mut();
    let items = list.body_mut();
    let first = items
        .workspace
        .context(ctx, &context, Destination::Workspace)?;
    let second = items
        .releases
        .context(ctx, &context, Destination::ReleaseNotes)?;
    items.workspace.body_mut().configure(
        ctx,
        &theme,
        &first,
        NavigationMenuTriggerProps::new("Workspace"),
    )?;
    items.workspace.body_mut().label(&theme, "Workspace");
    items
        .workspace
        .body_mut()
        .inner
        .root
        .automation_id("workspace");
    items.releases.body_mut().configure(
        ctx,
        &theme,
        &second,
        NavigationMenuTriggerProps {
            disabled: Some(disabled),
            ..NavigationMenuTriggerProps::new("Releases")
        },
    )?;
    items.releases.body_mut().label(&theme, "Releases");
    items
        .releases
        .body_mut()
        .inner
        .root
        .automation_id("releases");

    let positioner = menu.positioner_mut();
    positioner.surface_mut().automation_id("popup");
    for (item, id, width, current) in [
        (first, "workspace-link", 180.0, false),
        (second, "releases-link", 260.0, true),
    ] {
        let colors = theme.clone();
        positioner.mount_content::<_, NavigationMenuLink, _>(
            ctx,
            &theme,
            &item,
            current,
            move |panel, ctx, content| {
                panel.root.width(px(width));
                let link = panel.body_mut();
                let active = StateCell::new(current);
                link.configure(
                    ctx,
                    &colors,
                    NavigationMenuLinkScope::Content(content),
                    NavigationMenuLinkProps {
                        active: Some(&active),
                        ..NavigationMenuLinkProps::new("Open", "/open")
                    },
                    NavigationMenuLinkEvents::default(),
                )?;
                link.label(&colors, "Open");
                link.root.automation_id(id);
                Ok(())
            },
        )?;
    }
    Ok(menu)
}

fn visible<'a>(
    snapshot: &'a AutomationSnapshot,
    id: &str,
) -> &'a gfx_ui_shadcn::gfx_ui::semantics::AutomationNode {
    snapshot
        .nodes
        .iter()
        .find(|node| node.automation_id.as_deref() == Some(id) && node.visible)
        .unwrap_or_else(|| panic!("missing {id}"))
}

#[test]
fn navigation_menu_uses_one_popup_and_an_atomic_controlled_value() {
    with_build_context(|ctx| {
        let external = State::new(None);
        let state = NavigationMenuState::controlled(external.clone());
        let requests = Rc::new(RefCell::new(Vec::new()));
        let completions = Rc::new(RefCell::new(Vec::new()));
        let mut events = NavigationMenuEvents::new({
            let requests = requests.clone();
            move |next: Option<&Destination>, event| {
                requests.borrow_mut().push((next.cloned(), event.reason));
                Ok(())
            }
        });
        events.on_open_change_complete = Some(Rc::new({
            let completions = completions.clone();
            move |open| {
                completions.borrow_mut().push(open);
                Ok(())
            }
        }));
        let mut menu = setup(ctx, &state, events, &StateCell::new(false)).unwrap();
        let root = menu.context();
        let closed = frames::idle(menu.as_mut(), ctx, (640.0, 360.0)).unwrap();
        assert_eq!(visible(&closed, "menu").role, SemanticRole::Navigation);
        assert!(!root.select(Some(Destination::Workspace)).unwrap());
        assert_eq!(*external.get_ref(), None);
        assert_eq!(requests.borrow().len(), 1);

        external.set(Some(Destination::Workspace));
        let one = frames::idle(menu.as_mut(), ctx, (640.0, 360.0)).unwrap();
        let trigger = visible(&one, "workspace");
        let popup = visible(&one, "popup");
        let shared_id = popup.id;
        let first_link = visible(&one, "workspace-link").id;
        assert_eq!(trigger.expanded, Some(true));
        assert_eq!(trigger.controls.as_slice(), &[shared_id]);
        assert_eq!(popup.bounds.width, 180.0);
        assert_eq!(visible(&one, "workspace-link").role, SemanticRole::Link);
        assert!(
            !one.nodes
                .iter()
                .any(|n| n.automation_id.as_deref() == Some("releases-link") && n.visible)
        );

        external.set(Some(Destination::ReleaseNotes));
        let two = frames::idle(menu.as_mut(), ctx, (640.0, 360.0)).unwrap();
        assert_eq!(visible(&two, "popup").id, shared_id);
        assert_eq!(visible(&two, "popup").bounds.width, 260.0);
        assert_eq!(visible(&two, "releases").controls.as_slice(), &[shared_id]);
        assert_eq!(visible(&two, "releases-link").current_page, Some(true));
        assert_eq!(
            root.activation_direction().unwrap().get_val(),
            NavigationMenuActivationDirection::Right
        );
        assert_eq!(requests.borrow().len(), 1);
        let kept_link = visible(&two, "releases-link").id;

        external.set(Some(Destination::Workspace));
        let reopened = frames::idle(menu.as_mut(), ctx, (640.0, 360.0)).unwrap();
        assert_ne!(visible(&reopened, "workspace-link").id, first_link);
        external.set(Some(Destination::ReleaseNotes));
        let kept = frames::idle(menu.as_mut(), ctx, (640.0, 360.0)).unwrap();
        assert_eq!(visible(&kept, "releases-link").id, kept_link);

        external.set(None);
        let closed = frames::idle(menu.as_mut(), ctx, (640.0, 360.0)).unwrap();
        assert!(
            !closed
                .nodes
                .iter()
                .any(|n| n.automation_id.as_deref() == Some("popup") && n.visible)
        );
        assert_eq!(visible(&closed, "releases").expanded, Some(false));
        assert_eq!(completions.borrow().as_slice(), &[true, false]);
    });
}

#[test]
fn navigation_menu_veto_reentry_and_owner_retirement() {
    with_build_context(|ctx| {
        let state = NavigationMenuState::new(Some(Destination::Workspace));
        let external = state.value.clone();
        let disabled = StateCell::new(true);
        let events = NavigationMenuEvents::new(move |next: Option<&Destination>, event| {
            if next.is_none() {
                event.cancel();
            } else if next == Some(&Destination::ReleaseNotes) {
                external.set(None);
            }
            Ok(())
        });
        let mut menu = setup(ctx, &state, events, &disabled).unwrap();
        let context = menu.context();
        let snapshot = frames::idle(menu.as_mut(), ctx, (640.0, 360.0)).unwrap();
        let trigger = visible(&snapshot, "releases");
        assert!(trigger.disabled);
        assert!(trigger.focusable);
        assert!(!trigger.invokable);
        assert!(!context.select(None).unwrap());
        assert_eq!(*state.value.get_ref(), Some(Destination::Workspace));
        assert!(!context.select(Some(Destination::ReleaseNotes)).unwrap());
        assert_eq!(*state.value.get_ref(), None);

        ctx.remove(menu.id()).unwrap();
        assert!(context.value().is_err());
        assert!(context.select(Some(Destination::Workspace)).is_err());
    });
}

#[component(hierarchy:root, initialize:initialize, prepare:prepare)]
struct PortalDirectionProbe {
    #[child]
    root: Rect,
    #[default(None)]
    direction: Option<DirectionReading>,
}
impl PortalDirectionProbe {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        self.direction = Some(use_direction(ctx, self.root.as_ref())?);
        self.root.width(px(120.0)).height(px(32.0));
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)
    }
}

type ScopedEntries =
    NavigationMenuList<DirectionProvider<NavigationMenuItem<NavigationMenuTrigger>>>;

#[test]
fn relocated_content_tracks_its_source_item_and_respects_nested_overrides() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let state = NavigationMenuState::<u8>::default();
        let mut menu = NavigationMenu::<u8, ScopedEntries>::build(ctx).unwrap();
        menu.configure(ctx, &theme, &state, Default::default(), Default::default())
            .unwrap();
        let root = menu.context();
        let direction = StateCell::new(Direction::Rtl);
        let item_provider = menu.body_mut().body_mut();
        item_provider.configure(ctx, Some(&direction)).unwrap();
        let item = item_provider.root.context(ctx, &root, 1).unwrap();
        let trigger = item_provider.root.body_mut();
        trigger
            .configure(ctx, &theme, &item, NavigationMenuTriggerProps::new("Pages"))
            .unwrap();
        trigger.label(&theme, "Pages");

        let mounted = Rc::new(RefCell::new(None));
        let observed = Rc::clone(&mounted);
        menu.positioner_mut()
            .mount_content::<_, DirectionProvider<PortalDirectionProbe>, _>(
                ctx,
                &theme,
                &item,
                true,
                move |panel, ctx, _| {
                    let panel_direction = use_direction(ctx, panel.root.as_ref())?;
                    let child = panel.body_mut();
                    child.configure(ctx, None)?;
                    let child_direction = child.root.direction.as_ref().unwrap().source();
                    assert!(
                        observed.borrow().is_none(),
                        "the retained panel must mount only once"
                    );
                    observed.replace(Some((panel_direction, child_direction)));
                    Ok(())
                },
            )
            .unwrap();

        root.select(Some(1)).unwrap();
        frames::idle(menu.as_mut(), ctx, (640.0, 360.0)).unwrap();
        let observed = mounted.borrow();
        let (panel, child) = observed.as_ref().expect("native portal mounted");
        panel.prepare(ctx).unwrap();
        assert_eq!(panel.source().get_val(), Direction::Rtl);
        assert_eq!(child.get_val(), Direction::Ltr);

        let topology = ctx.tree.structure_generation();
        direction.set(Direction::Ltr);
        assert_eq!(panel.source().get_val(), Direction::Ltr);
        direction.set(Direction::Rtl);
        assert_eq!(panel.source().get_val(), Direction::Rtl);
        assert_eq!(child.get_val(), Direction::Ltr);
        assert_eq!(ctx.tree.structure_generation(), topology);
    });
}

#[test]
fn nested_menu_in_lazy_native_content_does_not_add_a_navigation_landmark() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let mut scene = nested::NestedScene::build(ctx).unwrap();
        let _set_panels = scene
            .configure(ctx, &theme, nested::Cancel::Neither, true, false)
            .unwrap();
        let snapshot = frames::idle(scene.as_mut(), ctx, (760.0, 540.0)).unwrap();
        assert_eq!(visible(&snapshot, "primary").role, SemanticRole::Navigation);
        assert_eq!(visible(&snapshot, "nested").role, SemanticRole::Generic);
        let versions = visible(&snapshot, "versions").bounds;
        let settings = visible(&snapshot, "settings").bounds;
        assert_eq!(settings.width, versions.width);
    });
}

#[test]
fn simultaneous_panel_close_has_one_native_retirement_per_subtree() {
    for keep_outer_mounted in [false, true] {
        with_build_context(|ctx| {
            let theme = Theme::default();
            theme.motion.set(MotionPolicy::Instant);
            let mut scene = nested::NestedScene::build(ctx).unwrap();
            let set_panels = scene
                .configure(
                    ctx,
                    &theme,
                    nested::Cancel::Neither,
                    true,
                    keep_outer_mounted,
                )
                .unwrap();
            let open = frames::idle(scene.as_mut(), ctx, (760.0, 540.0)).unwrap();
            let child_menu = visible(&open, "nested").id;
            visible(&open, "history");

            set_panels(false, false);
            let closed = frames::idle(scene.as_mut(), ctx, (760.0, 540.0)).unwrap();
            assert_eq!(visible(&closed, "browse").expanded, Some(false));

            set_panels(true, false);
            let reopened = frames::idle(scene.as_mut(), ctx, (760.0, 540.0)).unwrap();
            assert_eq!(
                visible(&reopened, "nested").id == child_menu,
                keep_outer_mounted
            );
            assert_eq!(visible(&reopened, "versions").expanded, Some(false));
            assert!(
                !reopened
                    .nodes
                    .iter()
                    .any(|node| node.visible && node.automation_id.as_deref() == Some("history"))
            );
        });
    }
}
