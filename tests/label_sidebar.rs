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
        testing::with_build_context,
        var::StateCell,
    },
    label::{Label, LabelProps},
    sidebar::{
        SidebarActionProps, SidebarGroupAction, SidebarMenuAction, SidebarProvider,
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
