mod checkable_fieldset;
mod switch_selection;

use super::*;
use crate::{
    button::{Button, ButtonEvents, ButtonProps},
    data::Presence,
    label::{Label, LabelProps},
    theme::Theme,
};
use gfx_ui::{
    elements::Rect,
    layout::StyleExt,
    macros::component,
    prelude::*,
    testing::{settled_semantic_snapshot, with_build_context},
};

#[test]
fn removing_an_explicit_target_disconnects_a_plain_label() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene.configure(ctx);
        // A plain caption has no source descendants to discover when htmlFor is removed.
        for control in [scene.first.id(), scene.second.id()] {
            ctx.tree.remove_child(scene.label.id(), control).unwrap();
            ctx.tree.add_child(scene.root.id(), control).unwrap();
        }
        let theme = Theme::default();
        for (text, target) in [("Connected", Some(scene.first.id())), ("Plain", None)] {
            scene
                .label
                .configure(
                    ctx,
                    &theme,
                    LabelProps {
                        text,
                        target,
                        ..Default::default()
                    },
                )
                .unwrap();
            assert_eq!(scene.target(ctx), target);
        }
    });
}

#[test]
fn absent_explicit_targets_do_not_fall_back_to_wrapped_controls() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene.configure(ctx);
        let first = scene.first.id();
        let present = StateCell::new(true);
        let _presence = Presence::new(ctx, scene.first.as_ref(), &present).unwrap();
        let props = LabelProps {
            text: "Choices",
            target: Some(first),
            has_custom_content: true,
            ..Default::default()
        };
        scene
            .label
            .configure(ctx, &Theme::default(), props)
            .unwrap();
        assert_eq!(scene.target(ctx), Some(first));
        scene
            .label
            .configure(ctx, &Theme::default(), props)
            .unwrap();
        assert_eq!(scene.target(ctx), Some(first));
        present.set(false);
        assert_eq!(scene.target(ctx), None);
        present.set(true);
        assert_eq!(scene.target(ctx), Some(first));
    });
}

#[test]
fn an_unclassified_native_widget_remains_an_explicit_only_target() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene.configure(ctx);
        let custom = scene.root.id();
        let props = LabelProps {
            text: "Choices",
            target: Some(custom),
            has_custom_content: true,
            ..Default::default()
        };
        scene
            .label
            .configure(ctx, &Theme::default(), props)
            .unwrap();
        assert_eq!(scene.target(ctx), Some(custom));
    });
}

#[component(hierarchy:root {label {first second}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    label: Label,
    #[child]
    first: Button,
    #[child]
    second: Button,
}
impl Scene {
    fn configure(&mut self, ctx: &mut BuildContext) {
        let theme = Theme::default();
        self.root
            .width(px(400.))
            .height(px(100.))
            .flex_direction(flex_column());
        self.label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Choices",
                    has_custom_content: true,
                    ..Default::default()
                },
            )
            .unwrap();
        for (button, name) in [(&mut self.first, "First"), (&mut self.second, "Second")] {
            button
                .configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label: name,
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )
                .unwrap();
            button.automation_id(name);
            self.label.link.connect(ctx, button.as_mut()).unwrap();
        }
    }
    fn target(&mut self, ctx: &mut BuildContext) -> Option<ElementId> {
        let snapshot = settled_semantic_snapshot(self, ctx, (400., 100.)).unwrap();
        let target = self.label.link.model.target.get_val();
        let label = snapshot
            .nodes
            .iter()
            .find(|node| node.role == gfx_ui::semantics::SemanticRole::Label)
            .unwrap()
            .id;
        for (name, id) in [("First", self.first.id()), ("Second", self.second.id())] {
            if let Some(node) = snapshot
                .nodes
                .iter()
                .find(|node| node.automation_id.as_deref() == Some(name))
            {
                assert_eq!(
                    node.labelled_by,
                    if target == Some(id) {
                        vec![label]
                    } else {
                        vec![]
                    }
                );
            }
        }
        target
    }
}

#[test]
fn render_null_membership_is_distinct_from_hidden_layout_and_live_presence_recovers() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene.configure(ctx);
        let present = StateCell::new(true);
        let _presence = Presence::new(ctx, scene.first.as_ref(), &present).unwrap();
        scene.first.visible(&present);
        assert_eq!(scene.target(ctx), Some(scene.first.id()));
        // Render-null removes the source node; CSS visibility alone does not change label.control.
        present.set(false);
        assert_eq!(scene.target(ctx), Some(scene.second.id()));
        present.set(true);
        assert_eq!(scene.target(ctx), Some(scene.first.id()));
        scene.first.visible(false);
        assert_eq!(scene.target(ctx), Some(scene.first.id()));
    });
}

#[test]
fn a_retired_link_cannot_replace_a_working_controls_association() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene.configure(ctx);
        let retired = Label::build(ctx).unwrap();
        let link = retired.link();
        ctx.remove(retired.id()).unwrap();
        assert!(link.connect(ctx, scene.first.as_mut()).is_err());
        assert_eq!(scene.target(ctx), Some(scene.first.id()));
    });
}

#[test]
fn a_foreign_window_link_is_rejected_before_changing_a_live_control() {
    with_build_context(|first| {
        let foreign = Label::build(first).unwrap();
        let link = foreign.link();
        with_build_context(|second| {
            let mut scene = Scene::build(second).unwrap();
            scene.configure(second);
            assert!(link.connect(second, scene.first.as_mut()).is_err());
            assert_eq!(scene.target(second), Some(scene.first.id()));
        });
    });
}

#[component(hierarchy:root {label {portal {surface {ported}} local}})]
struct PhysicalLabelScene {
    #[child]
    root: Rect,
    #[child]
    label: Label,
    #[child]
    portal: Rect,
    #[child]
    surface: Rect,
    #[child]
    ported: Button,
    #[child]
    local: Button,
}

#[test]
fn implicit_discovery_excludes_contained_portal_surfaces() {
    with_build_context(|ctx| {
        let mut scene = PhysicalLabelScene::build(ctx).unwrap();
        let theme = Theme::default();
        scene.root.width(px(300.)).height(px(160.));
        scene
            .label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Choices",
                    has_custom_content: true,
                    ..Default::default()
                },
            )
            .unwrap();
        scene.label.automation_id("label");
        for (button, name) in [(&mut scene.ported, "ported"), (&mut scene.local, "local")] {
            button
                .configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label: name,
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )
                .unwrap();
            button.automation_id(name);
        }

        let boundary =
            crate::data::source::Portal::new(ctx, &*scene.portal, &*scene.surface).unwrap();
        let bounded = settled_semantic_snapshot(scene.as_mut(), ctx, (300., 160.)).unwrap();
        let label = bounded.unique_node_by_automation_id("label").unwrap().id;
        assert_eq!(
            bounded
                .unique_node_by_automation_id("local")
                .unwrap()
                .labelled_by,
            [label]
        );
        assert!(
            bounded
                .unique_node_by_automation_id("ported")
                .unwrap()
                .labelled_by
                .is_empty()
        );
        drop(boundary);
        let joined = settled_semantic_snapshot(scene.as_mut(), ctx, (300., 160.)).unwrap();
        assert_eq!(
            joined
                .unique_node_by_automation_id("ported")
                .unwrap()
                .labelled_by,
            [label]
        );
        assert!(
            joined
                .unique_node_by_automation_id("local")
                .unwrap()
                .labelled_by
                .is_empty()
        );
    });
}

#[test]
fn label_registers_its_default_slot_on_the_retained_root() {
    with_build_context(|ctx| {
        let mut label = Label::build(ctx).unwrap();
        let root = label.id();
        let reading =
            crate::data::Reading::new(ctx, Rc::downgrade(&label.get_base().get_redraw_signal()));
        label
            .configure(ctx, &Theme::default(), LabelProps::default())
            .unwrap();
        settled_semantic_snapshot(label.as_mut(), ctx, (240., 80.)).unwrap();
        assert_eq!(label.root.id(), root);
        assert_eq!(reading.value(ctx, root, "slot").as_deref(), Some("label"));
    });
}
