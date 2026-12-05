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
        let target = Rect::build(ctx).unwrap();
        let mut label = Label::build(ctx).unwrap();
        let theme = Theme::default();
        for (text, target) in [("Connected", Some(target.id())), ("Plain", None)] {
            label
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
            assert_eq!(label.link.model.target.get_val(), target);
        }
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
