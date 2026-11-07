//! A control's native labels compose in current authored order, never connect-call order.
#[path = "support/context.rs"]
mod font_context;
use font_context::with_fonts as with_build_context;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{DynChildren, Rect},
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::AutomationSnapshot,
        testing::settled_semantic_snapshot,
    },
    input::{Input, InputEvents, InputProps},
    label::{Label, LabelLink, LabelProps},
    text_field::TextFieldState,
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc};

fn configure_label(
    label: &mut Label,
    ctx: &mut BuildContext,
    text: &str,
    target: gfx_ui_shadcn::gfx_ui::ids::ElementId,
) {
    label
        .configure(
            ctx,
            &Theme::default(),
            LabelProps {
                text,
                target: Some(target),
                ..Default::default()
            },
        )
        .unwrap();
}
fn input(input: &mut Box<Input>, ctx: &mut BuildContext, name: &str) {
    input
        .configure(
            ctx,
            &Theme::default(),
            &TextFieldState::new(""),
            InputProps {
                accessible_name: name,
                ..Default::default()
            },
            InputEvents::default(),
        )
        .unwrap();
    input.automation_id(name);
}
fn check(snapshot: &AutomationSnapshot, control: &str, labels: &[&str]) {
    let expected = labels
        .iter()
        .map(|name| snapshot.unique_node_by_automation_id(name).unwrap().id)
        .collect::<Vec<_>>();
    assert_eq!(
        snapshot
            .unique_node_by_automation_id(control)
            .unwrap()
            .labelled_by,
        expected,
        "{control}: wrong current label order"
    );
}
#[component(hierarchy:root {first second input other})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    first: Label,
    #[child]
    second: Label,
    #[child]
    input: Input,
    #[child]
    other: Input,
}
impl Scene {
    fn configure(&mut self, ctx: &mut BuildContext) {
        self.root
            .width(px(400.))
            .height(px(200.))
            .flex_direction(flex_column());
        input(&mut self.input, ctx, "input");
        input(&mut self.other, ctx, "other");
        configure_label(&mut self.first, ctx, "Account name", self.input.id());
        configure_label(&mut self.second, ctx, "Legal name", self.input.id());
        self.first.automation_id("first");
        self.second.automation_id("second");
        // Opposite connection order must not override current authored order.
        self.second
            .link()
            .connect_text_input(ctx, self.input.as_mut())
            .unwrap();
        self.first
            .link()
            .connect_text_input(ctx, self.input.as_mut())
            .unwrap();
    }
    fn snapshot(&mut self, ctx: &mut BuildContext) -> AutomationSnapshot {
        settled_semantic_snapshot(self, ctx, (400., 200.)).unwrap()
    }
}
#[test]
fn separate_labels_for_one_control_are_combined_in_authored_order() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene.configure(ctx);
        check(&scene.snapshot(ctx), "input", &["first", "second"]);
    });
}
#[test]
fn reordering_retained_labels_reorders_the_relation_without_replacing_the_input() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene.configure(ctx);
        let before = scene.snapshot(ctx);
        ctx.tree
            .set_children(
                scene.root.id(),
                &[
                    scene.second.id(),
                    scene.first.id(),
                    scene.input.id(),
                    scene.other.id(),
                ],
            )
            .unwrap();
        let after = scene.snapshot(ctx);
        check(&after, "input", &["second", "first"]);
        assert_eq!(
            after.unique_node_by_automation_id("input").unwrap().id,
            before.unique_node_by_automation_id("input").unwrap().id
        );
    });
}
#[test]
fn rebinding_one_label_keeps_the_other_label_on_the_original_control() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene.configure(ctx);
        scene
            .first
            .link()
            .connect_text_input(ctx, scene.other.as_mut())
            .unwrap();
        configure_label(
            &mut scene.first,
            ctx,
            "Updated account name",
            scene.other.id(),
        );
        let moved = scene.snapshot(ctx);
        check(&moved, "input", &["second"]);
        check(&moved, "other", &["first"]);
        assert_eq!(
            moved
                .unique_node_by_automation_id("first")
                .unwrap()
                .name
                .as_deref(),
            Some("Updated account name")
        );
    });
}
#[test]
fn connecting_a_label_again_does_not_duplicate_or_erase_other_labels() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene.configure(ctx);
        for _ in 0..3 {
            scene
                .second
                .link()
                .connect_text_input(ctx, scene.input.as_mut())
                .unwrap();
        }
        check(&scene.snapshot(ctx), "input", &["first", "second"]);
    });
}

#[component(hierarchy:root {labels input})]
struct DynamicScene {
    #[child]
    root: Rect,
    #[child]
    labels: DynChildren,
    #[child]
    input: Input,
}
#[test]
fn removing_one_label_preserves_the_other_live_relation() {
    with_build_context(|ctx| {
        let mut scene = DynamicScene::build(ctx).unwrap();
        scene
            .root
            .width(px(400.))
            .height(px(200.))
            .flex_direction(flex_column());
        scene.labels.flex_direction(flex_column());
        input(&mut scene.input, ctx, "input");
        let target = scene.input.id();
        let links = Rc::new(RefCell::new(Vec::<LabelLink>::new()));
        let mut ids = Vec::new();
        for name in ["first", "second"] {
            let output = links.clone();
            ids.push(
                scene
                    .labels
                    .handle()
                    .push_with::<Label, _>(move |label, ctx| {
                        label.configure(
                            ctx,
                            &Theme::default(),
                            LabelProps {
                                text: name,
                                target: Some(target),
                                ..Default::default()
                            },
                        )?;
                        label.automation_id(name);
                        output.borrow_mut().push(label.link());
                        Ok(())
                    })
                    .unwrap()
                    .0,
            );
        }
        settled_semantic_snapshot(scene.as_mut(), ctx, (400., 200.)).unwrap();
        for link in links.borrow().iter() {
            link.connect_text_input(ctx, scene.input.as_mut()).unwrap();
        }
        let before = settled_semantic_snapshot(scene.as_mut(), ctx, (400., 200.)).unwrap();
        check(&before, "input", &["first", "second"]);
        scene.labels.handle().remove(ids[1]).unwrap();
        let after = settled_semantic_snapshot(scene.as_mut(), ctx, (400., 200.)).unwrap();
        check(&after, "input", &["first"]);
        assert_eq!(
            after.unique_node_by_automation_id("input").unwrap().id,
            before.unique_node_by_automation_id("input").unwrap().id
        );
    });
}

#[component(hierarchy:root {first second input})]
struct MixedScene {
    #[child]
    root: Rect,
    #[child]
    first: Label,
    #[child]
    second: gfx_ui_shadcn::field::FieldLabel,
    #[child]
    input: Input,
}
#[test]
fn field_label_and_plain_label_share_one_control_without_replacing_each_other() {
    use gfx_ui_shadcn::field::{FieldContext, FieldLabelProps};
    with_build_context(|ctx| {
        let mut scene = MixedScene::build(ctx).unwrap();
        scene
            .root
            .width(px(400.))
            .height(px(200.))
            .flex_direction(flex_column());
        input(&mut scene.input, ctx, "input");
        configure_label(&mut scene.first, ctx, "Account", scene.input.id());
        scene.first.automation_id("first");
        scene
            .second
            .configure(
                ctx,
                &Theme::default(),
                &FieldContext::default(),
                FieldLabelProps {
                    text: "Required",
                    target: Some(scene.input.id()),
                    ..Default::default()
                },
            )
            .unwrap();
        scene.second.automation_id("second");
        scene
            .first
            .link()
            .connect_text_input(ctx, scene.input.as_mut())
            .unwrap();
        scene
            .second
            .link()
            .connect_text_input(ctx, scene.input.as_mut())
            .unwrap();
        let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (400., 200.)).unwrap();
        check(&snapshot, "input", &["first", "second"]);
    });
}

#[test]
fn a_live_but_detached_label_does_not_join_another_trees_control() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene.configure(ctx);
        let mut detached = Label::build(ctx).unwrap();
        configure_label(&mut detached, ctx, "Detached", scene.input.id());
        detached
            .link()
            .connect_text_input(ctx, scene.input.as_mut())
            .unwrap();
        check(&scene.snapshot(ctx), "input", &["first", "second"]);
    });
}
#[test]
fn label_relationship_indexes_are_isolated_between_windows_with_reused_node_ids() {
    with_build_context(|first| {
        let mut a = Scene::build(first).unwrap();
        a.configure(first);
        check(&a.snapshot(first), "input", &["first", "second"]);
        with_build_context(|second| {
            let mut b = Scene::build(second).unwrap();
            b.configure(second);
            configure_label(&mut b.first, second, "Moved", b.other.id());
            b.first
                .link()
                .connect_text_input(second, b.other.as_mut())
                .unwrap();
            check(&b.snapshot(second), "input", &["second"]);
            check(&a.snapshot(first), "input", &["first", "second"]);
        });
        check(&a.snapshot(first), "input", &["first", "second"]);
    });
}

#[test]
fn connecting_and_reconnecting_a_label_observes_focus_without_granting_focusability() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene.configure(ctx);
        let mut passive = Rect::build(ctx).unwrap();
        passive
            .automation_id("passive")
            .width(px(40.))
            .height(px(20.));
        for retired in [false, true] {
            if retired {
                passive.drop_events(ctx).unwrap();
            }
            scene.first.link().connect(ctx, passive.as_mut()).unwrap();
            scene.first.link().connect(ctx, passive.as_mut()).unwrap();
            let snapshot = settled_semantic_snapshot(passive.as_mut(), ctx, (40., 20.)).unwrap();
            assert!(
                !snapshot
                    .unique_node_by_automation_id("passive")
                    .unwrap()
                    .focusable,
                "Label focus observation promoted an authored passive target"
            );
        }
    });
}
