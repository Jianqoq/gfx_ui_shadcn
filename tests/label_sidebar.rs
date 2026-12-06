//! Sidebar's native button roots participate in standalone HTML-style Label associations.
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    button::ButtonEvents,
    gfx_ui::{
        build::Widget,
        elements::{Empty, Rect},
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::SemanticRole,
        testing::with_build_context,
        var::StateCell,
    },
    label::{Label, LabelProps},
    sidebar::{
        SidebarActionProps, SidebarGroupAction, SidebarMenuAction, SidebarMenuButton,
        SidebarMenuButtonProps, SidebarMenuSubButton, SidebarMenuSubButtonProps, SidebarProvider,
        SidebarProviderEvents, SidebarProviderProps, SidebarTrigger,
    },
    theme::{FONT_INTER, Theme},
};

#[component(hierarchy:root {provider trigger_label trigger menu_label {menu} group_label group})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    provider: SidebarProvider<Empty>,
    #[child]
    trigger_label: Label,
    #[child]
    trigger: SidebarTrigger,
    #[child]
    menu_label: Label,
    #[child]
    menu: SidebarMenuAction,
    #[child]
    group_label: Label,
    #[child]
    group: SidebarGroupAction,
}

#[test]
fn sidebar_labels_bind_buttons_and_restore_the_caption_when_an_authored_name_is_removed() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut scene = Scene::build(ctx).unwrap();
        scene
            .root
            .width(px(960.))
            .height(px(280.))
            .flex_direction(flex_column());
        scene
            .provider
            .configure(
                ctx,
                &theme,
                SidebarProviderProps::default(),
                SidebarProviderEvents::default(),
            )
            .unwrap();
        scene.provider.visible(false);
        scene
            .trigger
            .configure(
                ctx,
                &theme,
                &scene.provider.context(),
                ButtonEvents::default(),
            )
            .unwrap();
        scene
            .menu
            .configure(
                ctx,
                &theme,
                SidebarActionProps::default(),
                ButtonEvents::default(),
            )
            .unwrap();
        scene.menu.position(relative());
        let disabled = StateCell::new(true);
        scene
            .group
            .configure(
                ctx,
                &theme,
                SidebarActionProps {
                    label: "Archive projects",
                    disabled: Some(&disabled),
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        scene.group.position(relative());

        let trigger = scene.trigger.id();
        let group = scene.group.id();
        scene.trigger.automation_id("trigger");
        scene.menu.automation_id("menu");
        scene.group.automation_id("group");
        for (label, key, target) in [
            (&mut scene.trigger_label, "sidebar", Some(trigger)),
            (&mut scene.menu_label, "options", None),
            (&mut scene.group_label, "archive", Some(group)),
        ] {
            label.automation_id(key);
            label
                .configure(
                    ctx,
                    &theme,
                    LabelProps {
                        text: key,
                        target,
                        has_custom_content: target.is_none(),
                        ..Default::default()
                    },
                )
                .unwrap();
        }

        let snapshot = frames::idle(scene.as_mut(), ctx, (960., 280.)).unwrap();
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("trigger")
                .unwrap()
                .name
                .as_deref(),
            Some("Toggle Sidebar")
        );
        for (button, caption) in [("trigger", "sidebar"), ("menu", "options")] {
            let caption = snapshot.unique_node_by_automation_id(caption).unwrap();
            let button = snapshot.unique_node_by_automation_id(button).unwrap();
            assert_eq!(button.labelled_by, [caption.id]);
        }
        let named = snapshot.unique_node_by_automation_id("group").unwrap();
        assert!(named.disabled);
        assert_eq!(named.name.as_deref(), Some("Archive projects"));
        assert!(named.labelled_by.is_empty());
        let identity = named.id;

        scene
            .group
            .configure(
                ctx,
                &theme,
                SidebarActionProps {
                    disabled: Some(&disabled),
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        scene.group.position(relative());
        disabled.set(false);
        let changed = frames::idle(scene.as_mut(), ctx, (960., 280.)).unwrap();
        let named = changed.unique_node_by_automation_id("group").unwrap();
        assert_eq!(named.id, identity);
        assert!(!named.disabled);
        assert_eq!(
            named.labelled_by,
            [changed.unique_node_by_automation_id("archive").unwrap().id]
        );
    });
}

#[component(hierarchy:root {caption primary sub_caption sub})]
struct MenuScene {
    #[child]
    root: Rect,
    #[child]
    caption: Label,
    #[child]
    primary: SidebarMenuButton,
    #[child]
    sub_caption: Label,
    #[child]
    sub: SidebarMenuSubButton,
}

#[test]
fn sidebar_menu_label_follows_the_retained_button_but_excludes_link_roots() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut scene = MenuScene::build(ctx).unwrap();
        scene
            .root
            .width(px(400.))
            .height(px(240.))
            .flex_direction(flex_column());
        scene.primary.automation_id("primary");
        scene.sub.automation_id("sub");
        scene.caption.automation_id("menu-caption");
        let primary = scene.primary.id();
        let sub = scene.sub.id();
        for (label, target) in [(&mut scene.caption, primary), (&mut scene.sub_caption, sub)] {
            label
                .configure(
                    ctx,
                    &theme,
                    LabelProps {
                        text: "External caption",
                        target: Some(target),
                        ..Default::default()
                    },
                )
                .unwrap();
        }
        scene
            .sub
            .configure(
                ctx,
                &theme,
                SidebarMenuSubButtonProps {
                    label: "Child page",
                    href: Some("#child"),
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();

        let mut primary_identity = None;
        for (href, name) in [
            (None, None),
            (None, Some("Open settings")),
            (Some("#settings"), None),
            (None, None),
        ] {
            scene
                .primary
                .configure(
                    ctx,
                    &theme,
                    SidebarMenuButtonProps {
                        label: "Settings",
                        accessible_name: name,
                        href,
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )
                .unwrap();
            let snapshot = frames::idle(scene.as_mut(), ctx, (400., 240.)).unwrap();
            let caption = snapshot
                .unique_node_by_automation_id("menu-caption")
                .unwrap();
            let button = snapshot.unique_node_by_automation_id("primary").unwrap();
            assert_eq!(button.id, *primary_identity.get_or_insert(button.id));
            assert_eq!(button.name.as_deref(), name.or(Some("Settings")));
            if href.is_some() {
                assert_eq!(button.role, SemanticRole::Link);
                assert!(button.labelled_by.is_empty());
            } else {
                assert_eq!(button.role, SemanticRole::Button);
                assert_eq!(
                    button.labelled_by,
                    if name.is_some() {
                        vec![]
                    } else {
                        vec![caption.id]
                    }
                );
            }
            let sub_button = snapshot.unique_node_by_automation_id("sub").unwrap();
            assert_eq!(sub_button.name.as_deref(), Some("Child page"));
            assert_eq!(sub_button.role, SemanticRole::Link);
            assert!(sub_button.labelled_by.is_empty());
        }
    });
}
