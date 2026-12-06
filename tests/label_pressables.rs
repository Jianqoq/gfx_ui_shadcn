#[path = "support/label_pressables.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    gfx_ui::{
        build::{Widget, WidgetInit},
        testing::with_build_context,
    },
    theme::{FONT_INTER, Theme},
};

#[test]
fn source_button_relations_distinguish_content_names_authored_names_and_generic_roots() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = fixture::Fixture::build(ctx).unwrap();
        scene.init(ctx, Theme::default()).unwrap();
        let snapshot = frames::idle(scene.as_mut(), ctx, (540., 520.)).unwrap();
        for (id, expects_label) in [
            ("toggle", true),
            ("toggle-disabled", true),
            ("toggle-authored", false),
            ("toggle-nonnative", false),
            ("collapsible", true),
            ("accordion", true),
            ("select", true),
            ("tab", true),
        ] {
            let control = snapshot.unique_node_by_automation_id(id).unwrap();
            let label_id = format!("label-{id}");
            let label = snapshot.unique_node_by_automation_id(&label_id).unwrap();
            assert_eq!(
                control.labelled_by.contains(&label.id),
                expects_label,
                "{id}"
            );
        }
    });
}

#[test]
fn named_disclosure_buttons_offer_accessibility_expansion_while_closed() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = fixture::Fixture::build(ctx).unwrap();
        scene.init(ctx, Theme::default()).unwrap();
        let snapshot = frames::idle(scene.as_mut(), ctx, (540., 520.)).unwrap();
        for id in ["collapsible", "accordion"] {
            let control = snapshot.unique_node_by_automation_id(id).unwrap();
            assert_eq!(control.expanded, Some(false), "{id}");
            assert!(control.controls.is_empty(), "{id}");
            assert!(control.expandable, "{id} needs the native expansion action");
        }
    });
}

#[test]
fn reconfiguring_toggle_source_or_name_reconciles_existing_label() {
    use gfx_ui_shadcn::{
        gfx_ui::{elements::Rect, macros::component},
        label::{Label, LabelProps},
        toggle::{Toggle, ToggleEvents, ToggleProps, ToggleState},
    };

    #[component(hierarchy:root {label toggle})]
    struct Scene {
        #[child]
        root: Rect,
        #[child]
        label: Label,
        #[child]
        toggle: Toggle,
    }

    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut scene = Scene::build(ctx).unwrap();
        let id = scene.toggle.id();
        scene
            .label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Labelled toggle",
                    target: Some(id),
                    ..Default::default()
                },
            )
            .unwrap();
        scene.label.automation_id("label");
        scene.toggle.automation_id("toggle");
        let state = ToggleState::default();
        let mut node_id = None;
        for (native_button, accessible_name, associated) in [
            (true, None, true),
            (false, None, false),
            (true, Some("Author name"), false),
            (true, None, true),
        ] {
            scene
                .toggle
                .configure(
                    ctx,
                    &theme,
                    &state,
                    ToggleProps {
                        label: "Inner toggle",
                        native_button,
                        accessible_name,
                        ..Default::default()
                    },
                    ToggleEvents::default(),
                )
                .unwrap();
            let snapshot = frames::idle(scene.as_mut(), ctx, (540., 520.)).unwrap();
            let label = snapshot.unique_node_by_automation_id("label").unwrap();
            let control = snapshot.unique_node_by_automation_id("toggle").unwrap();
            assert_eq!(*node_id.get_or_insert(control.id), control.id);
            assert_eq!(control.labelled_by.contains(&label.id), associated);
        }
    });
}
