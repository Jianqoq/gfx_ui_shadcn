use super::*;
use crate::{button::ButtonEvents, test_frames::idle, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{Rect, Text},
    hit_test::result::BoxHitTestResult,
    layout::StyleExt,
    macros::component,
    motion::MotionPolicy,
    prelude::*,
    semantics::AutomationSnapshot,
    testing::with_build_context,
    var::StateCell,
};
use std::{cell::Cell, rc::Rc};

#[component(hierarchy:root {sidebar main})]
struct Page {
    #[child]
    root: Rect,
    #[child]
    sidebar: Sidebar<Body>,
    #[child]
    main: SidebarInset<SidebarTrigger>,
}

#[component(hierarchy:root {header group {label menu {item {button action badge sub}}} footer rail})]
struct Body {
    #[child]
    root: Rect,
    #[child]
    header: SidebarHeader<Text>,
    #[child]
    group: SidebarGroup<Rect>,
    #[child]
    label: SidebarGroupLabel,
    #[child]
    menu: SidebarMenu<Rect>,
    #[child]
    item: SidebarMenuItem<Rect>,
    #[child]
    button: SidebarMenuButton,
    #[child]
    action: SidebarMenuAction,
    #[child]
    badge: SidebarMenuBadge,
    #[child]
    sub: SidebarMenuSub<SidebarMenuSubButton>,
    #[child]
    footer: SidebarFooter<Text>,
    #[child]
    rail: SidebarRail,
}

fn page(
    ctx: &mut BuildContext,
    theme: &Theme,
    provider: SidebarProviderProps<'_>,
    props: SidebarProps<'_>,
    mounts: Rc<Cell<usize>>,
    events: SidebarProviderEvents,
) -> Box<SidebarProvider<Page>> {
    let mut root = SidebarProvider::<Page>::build(ctx).unwrap();
    root.configure(ctx, theme, provider, events).unwrap();
    let context = root.context();
    let skin = theme.clone();
    root.content.main.configure(theme);
    root.content
        .main
        .content
        .configure(ctx, theme, &context, ButtonEvents::default())
        .unwrap();
    root.content
        .sidebar
        .configure(ctx, theme, &context, props, move |body, ctx, panel| {
            mounts.set(mounts.get() + 1);
            let context = panel.provider()?;
            body.header.configure(ctx, &skin)?;
            body.header
                .root
                .text("Workspace".to_owned())
                .automation_id("workspace");
            body.group.configure(ctx, &skin)?;
            body.label.configure(ctx, &skin, "Navigation")?;
            body.menu.configure(ctx, &skin)?;
            body.item.configure(ctx, &skin)?;
            body.button.configure(
                ctx,
                &skin,
                SidebarMenuButtonProps {
                    label: "Project",
                    size: SidebarMenuButtonSize::Large,
                    provider: Some(&context),
                    tooltip: Some(SidebarTooltip::new("Project")),
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            body.button.automation_id("project");
            body.action.configure(
                ctx,
                &skin,
                SidebarActionProps {
                    label: "Project actions",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            body.action.automation_id("project-actions");
            body.badge.configure(&skin, "7");
            body.badge.label.automation_id("project-badge");
            body.sub.configure(&skin);
            body.sub.content.configure(
                ctx,
                &skin,
                SidebarMenuSubButtonProps {
                    label: "First project",
                    href: Some("/project"),
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            body.sub.content.automation_id("first-project");
            body.rail.configure(ctx, &skin, panel)?;
            body.footer.configure(ctx, &skin)?;
            body.footer.root.text("Settings".to_owned());
            Ok(())
        })
        .unwrap();
    root
}
fn layout(ctx: &BuildContext, widget: &impl Widget) -> (f32, f32) {
    let l = ctx.tree.layout(widget.id()).unwrap();
    (l.location.x, l.size.width)
}
fn contains(s: &AutomationSnapshot, id: &str) -> bool {
    s.unique_node_by_automation_id(id).is_some()
}

#[test]
fn provider_separates_controlled_desktop_proposals_from_mobile_updates() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let open = StateCell::new(true);
        let changes = Rc::new(Cell::new(0));
        let persisted = Rc::new(Cell::new(0));
        let mut provider = SidebarProvider::<Rect>::build(ctx).unwrap();
        let (proposals, saves) = (changes.clone(), persisted.clone());
        provider
            .configure(
                ctx,
                &theme,
                SidebarProviderProps {
                    open: Some(&open),
                    ..Default::default()
                },
                SidebarProviderEvents {
                    on_open_change: Some(Rc::new(move |requested| {
                        assert!(!requested);
                        proposals.set(proposals.get() + 1);
                        Ok(())
                    })),
                    on_persist_desktop: Some(Rc::new(move |requested| {
                        assert!(!requested);
                        saves.set(saves.get() + 1);
                        Ok(())
                    })),
                },
            )
            .unwrap();
        let context = provider.context();
        context.toggle().unwrap();
        assert!(context.open().unwrap());
        assert_eq!((changes.get(), persisted.get()), (1, 1));
        open.set(false);
        assert!(!context.open().unwrap());
        idle(provider.as_mut(), ctx, (767.0, 480.0)).unwrap();
        assert!(context.is_mobile().unwrap());
        context.toggle().unwrap();
        assert!(context.open_mobile().unwrap());
        assert!(!context.open().unwrap());
        assert_eq!((changes.get(), persisted.get()), (1, 1));
        idle(provider.as_mut(), ctx, (768.0, 480.0)).unwrap();
        assert!(!context.is_mobile().unwrap());
        assert!(context.open_mobile().unwrap());
        ctx.remove(provider.id()).unwrap();
        assert!(context.toggle().is_err());
    });
}

#[test]
fn responsive_branch_mounts_once_and_restores_its_own_open_state() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let mounts = Rc::new(Cell::new(0));
        let mut root = page(
            ctx,
            &theme,
            SidebarProviderProps::default(),
            SidebarProps {
                collapsible: SidebarCollapsible::Icon,
                variant: SidebarVariant::Inset,
                ..Default::default()
            },
            mounts.clone(),
            SidebarProviderEvents::default(),
        );
        let context = root.context();
        let full = idle(root.as_mut(), ctx, (920.0, 540.0)).unwrap();
        assert_eq!(layout(ctx, &*root.content.sidebar), (0.0, 256.0));
        assert_eq!(layout(ctx, &*root.content.main), (256.0, 656.0));
        assert!(contains(&full, "project"));
        assert!(contains(&full, "project-actions"));
        assert!(contains(&full, "first-project"));
        assert_eq!(mounts.get(), 1);

        context.toggle().unwrap();
        let icon = idle(root.as_mut(), ctx, (920.0, 540.0)).unwrap();
        assert_eq!(layout(ctx, &*root.content.sidebar), (0.0, 64.0));
        assert_eq!(layout(ctx, &*root.content.main), (72.0, 840.0));
        assert!(contains(&icon, "project"));
        assert!(!contains(&icon, "project-actions"));
        assert!(!contains(&icon, "first-project"));
        assert_eq!(mounts.get(), 1);

        let narrow = idle(root.as_mut(), ctx, (720.0, 540.0)).unwrap();
        assert_eq!(layout(ctx, &*root.content.sidebar), (0.0, 0.0));
        assert_eq!(layout(ctx, &*root.content.main), (0.0, 720.0));
        assert!(!contains(&narrow, "project"));
        assert_eq!(mounts.get(), 1);
        context.toggle().unwrap();
        let mobile = idle(root.as_mut(), ctx, (720.0, 540.0)).unwrap();
        let sheet = mobile
            .nodes
            .iter()
            .find(|node| {
                node.name.as_deref() == Some("Sidebar")
                    && node.role == gfx_ui::semantics::SemanticRole::Dialog
            })
            .unwrap();
        assert!(sheet.modal && sheet.labelled_by.len() == 1 && sheet.described_by.len() == 1);
        assert_eq!(sheet.bounds.width, 384.0);
        assert!(contains(&mobile, "project"));
        assert!(contains(&mobile, "project-actions"));
        assert!(contains(&mobile, "first-project"));
        assert_eq!(mounts.get(), 2);

        let desktop = idle(root.as_mut(), ctx, (920.0, 540.0)).unwrap();
        assert_eq!(layout(ctx, &*root.content.sidebar).1, 64.0);
        assert!(contains(&desktop, "project"));
        assert!(!contains(&desktop, "project-actions"));
        assert_eq!(mounts.get(), 3);
        assert!(context.open_mobile().unwrap());
        let mobile = idle(root.as_mut(), ctx, (720.0, 540.0)).unwrap();
        assert!(contains(&mobile, "project-actions"));
        assert_eq!(mounts.get(), 4);
    });
}

#[test]
fn inline_branch_does_not_disclose_or_remount_and_width_validation_is_atomic() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mounts = Rc::new(Cell::new(0));
        let mut root = page(
            ctx,
            &theme,
            SidebarProviderProps {
                default_open: false,
                width: 204.0,
                ..Default::default()
            },
            SidebarProps {
                collapsible: SidebarCollapsible::None,
                ..Default::default()
            },
            mounts.clone(),
            SidebarProviderEvents::default(),
        );
        let context = root.context();
        let s = idle(root.as_mut(), ctx, (640.0, 420.0)).unwrap();
        assert!(contains(&s, "project"));
        assert_eq!(layout(ctx, &*root.content.sidebar).1, 204.0);
        context.toggle().unwrap();
        let s = idle(root.as_mut(), ctx, (880.0, 420.0)).unwrap();
        assert!(contains(&s, "project"));
        assert_eq!(mounts.get(), 1);
        assert!(
            root.configure(
                ctx,
                &theme,
                SidebarProviderProps {
                    width: f32::NAN,
                    ..Default::default()
                },
                SidebarProviderEvents::default()
            )
            .is_err()
        );
        assert!(!context.open().unwrap());
        assert_eq!(layout(ctx, &*root.content.sidebar).1, 204.0);
    });
}

#[component(hierarchy:root {outer {inner} outside})]
struct Nested {
    #[child]
    root: Rect,
    #[child]
    outer: SidebarProvider<Rect>,
    #[child]
    inner: SidebarProvider<Rect>,
    #[child]
    outside: Rect,
}

#[test]
fn use_sidebar_resolves_nearest_logical_provider_and_rejects_an_unscoped_widget() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut nested = Nested::build(ctx).unwrap();
        nested
            .outer
            .configure(
                ctx,
                &theme,
                SidebarProviderProps::default(),
                SidebarProviderEvents::default(),
            )
            .unwrap();
        nested
            .inner
            .configure(
                ctx,
                &theme,
                SidebarProviderProps {
                    default_open: false,
                    ..Default::default()
                },
                SidebarProviderEvents::default(),
            )
            .unwrap();
        let outer = use_sidebar(ctx, nested.outer.content.as_ref()).unwrap();
        let inner = use_sidebar(ctx, nested.inner.content.as_ref()).unwrap();
        let outside = use_sidebar(ctx, nested.outside.as_ref()).unwrap();
        outer.prepare(ctx).unwrap();
        inner.prepare(ctx).unwrap();
        outside.prepare(ctx).unwrap();
        assert!(outer.context().unwrap().open().unwrap());
        assert!(!inner.context().unwrap().open().unwrap());
        assert!(outside.context().is_err());
    });
}

#[test]
fn fixed_sidebar_and_rail_only_claim_their_real_pointer_targets() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let mut root = page(
            ctx,
            &theme,
            SidebarProviderProps::default(),
            SidebarProps::default(),
            Rc::new(Cell::new(0)),
            SidebarProviderEvents::default(),
        );
        let view = idle(root.as_mut(), ctx, (920.0, 540.0)).unwrap();
        let action = view
            .unique_node_by_automation_id("project-actions")
            .unwrap();
        let attributes =
            crate::data::Reading::new(ctx, Rc::downgrade(&root.get_base().get_redraw_signal()));
        let mut hits = BoxHitTestResult::new();
        assert!(
            root.hit_test_portals(&mut hits, action.bounds.center().unwrap())
                .unwrap()
        );
        assert!(
            hits.entries().iter().any(|hit| attributes.matches(
                ctx,
                hit.target,
                "slot",
                "sidebar-menu-action"
            )),
            "A viewport-sized carrier intercepted the menu action: {:?}",
            hits.entries()
        );
        assert!(
            !root
                .hit_test_portals(&mut BoxHitTestResult::new(), (520.0, 200.0))
                .unwrap(),
            "A portal carrier intercepted the ordinary workspace"
        );
    });
}

#[component(hierarchy:root {sidebar})]
struct InlinePage {
    #[child]
    root: Rect,
    #[child]
    sidebar: Sidebar<InlineBody>,
}

#[component(hierarchy:root {scroll footer {label}})]
struct InlineBody {
    #[child]
    root: Rect,
    #[child]
    scroll: SidebarContent<Rect>,
    #[child]
    footer: SidebarFooter<Rect>,
    #[child]
    label: Text,
}

#[test]
fn an_inline_sidebar_respects_a_definite_host_height_with_tall_scroll_content() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut provider = SidebarProvider::<InlinePage>::build(ctx).unwrap();
        provider.root.height(px(420.0));
        provider
            .configure(ctx, &theme, Default::default(), Default::default())
            .unwrap();
        let context = provider.context();
        let skin = theme.clone();
        provider
            .content
            .sidebar
            .configure(
                ctx,
                &theme,
                &context,
                SidebarProps {
                    collapsible: SidebarCollapsible::None,
                    ..Default::default()
                },
                move |body, ctx, _| {
                    body.scroll.configure(ctx, &skin)?;
                    body.scroll.root.content_mut().height(px(800.0));
                    body.footer.configure(ctx, &skin)?;
                    body.footer.automation_id("inline-footer");
                    body.label.text("Signed in".to_owned()).height(px(24.0));
                    Ok(())
                },
            )
            .unwrap();
        let view = idle(provider.as_mut(), ctx, (960.0, 420.0)).unwrap();
        let footer = view.unique_node_by_automation_id("inline-footer").unwrap();
        assert_eq!((footer.bounds.y, footer.bounds.height), (380.0, 40.0));
    });
}
