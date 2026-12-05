//! Live source topology and generated Switch label selection.
use crate::{
    checkable::{CheckableEvents, CheckableState},
    data::{Presence, Provider},
    label::{Label, LabelProps},
    switch::{Switch, SwitchProps, SwitchRenderProps},
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::Rect,
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::AutomationNodeId,
    testing::{settled_semantic_snapshot, with_build_context},
    var::StateCell,
};

fn configure_switch(toggle: &mut Switch, ctx: &mut BuildContext, native_button: bool) {
    toggle
        .configure_render(
            ctx,
            &Theme::default(),
            &CheckableState::default(),
            SwitchRenderProps {
                native_button,
                switch: SwitchProps::default(),
                ..Default::default()
            },
            CheckableEvents::default(),
        )
        .unwrap();
    toggle.automation_id("toggle");
}

fn label(label: &mut Label, ctx: &mut BuildContext, toggle: &mut Switch, name: &'static str) {
    label
        .configure(
            ctx,
            &Theme::default(),
            LabelProps {
                text: name,
                target: Some(toggle.id()),
                ..Default::default()
            },
        )
        .unwrap();
    label.automation_id(name);
    label.link().connect(ctx, toggle).unwrap();
}

fn assert_labels(
    root: &mut impl Widget,
    ctx: &mut BuildContext,
    expected: &[&str],
) -> AutomationNodeId {
    let snapshot = settled_semantic_snapshot(root, ctx, (600., 240.)).unwrap();
    let toggle = snapshot.unique_node_by_automation_id("toggle").unwrap();
    let labels: Vec<_> = expected
        .iter()
        .map(|name| snapshot.unique_node_by_automation_id(name).unwrap().id)
        .collect();
    assert_eq!(
        toggle.labelled_by, labels,
        "expected current label names {expected:?}"
    );
    toggle.id
}

fn setup(ctx: &mut BuildContext, root: &mut Rect) {
    ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
    ctx.default_font = FONT_FAMILY;
    root.width(px(600.))
        .height(px(240.))
        .flex_direction(flex_column());
}

#[component(hierarchy:root {first second toggle next blocker})]
struct Ordered {
    #[child]
    root: Rect,
    #[child]
    first: Label,
    #[child]
    second: Label,
    #[child]
    toggle: Switch,
    #[child]
    next: Label,
    #[child]
    blocker: Rect,
}

#[test]
fn generated_switch_names_follow_current_source_order_without_changing_native_button_associations()
{
    with_build_context(|ctx| {
        let mut scene = Ordered::build(ctx).unwrap();
        setup(ctx, scene.root.as_mut());
        configure_switch(scene.toggle.as_mut(), ctx, false);
        // Connect in reverse order deliberately.
        label(scene.next.as_mut(), ctx, scene.toggle.as_mut(), "next");
        label(scene.second.as_mut(), ctx, scene.toggle.as_mut(), "second");
        label(scene.first.as_mut(), ctx, scene.toggle.as_mut(), "first");

        let identity = assert_labels(scene.as_mut(), ctx, &["next"]);
        let [first, second, toggle, next, blocker] = [
            scene.first.id(),
            scene.second.id(),
            scene.toggle.id(),
            scene.next.id(),
            scene.blocker.id(),
        ];
        ctx.tree
            .set_children(scene.root.id(), &[second, first, toggle, blocker, next])
            .unwrap();
        assert_eq!(assert_labels(scene.as_mut(), ctx, &["second"]), identity);

        scene.blocker.visible(false);
        assert_eq!(assert_labels(scene.as_mut(), ctx, &["second"]), identity);
        let present = StateCell::new(false);
        let _presence = Presence::new(ctx, scene.blocker.as_ref(), &present).unwrap();
        assert_eq!(assert_labels(scene.as_mut(), ctx, &["next"]), identity);

        configure_switch(scene.toggle.as_mut(), ctx, true);
        assert_eq!(
            assert_labels(scene.as_mut(), ctx, &["second", "first", "next"]),
            identity
        );
        configure_switch(scene.toggle.as_mut(), ctx, false);
        assert_eq!(assert_labels(scene.as_mut(), ctx, &["next"]), identity);

        scene.toggle.semantic_labelled_by([first]);
        assert_eq!(assert_labels(scene.as_mut(), ctx, &["first"]), identity);
        // CSS-hidden layout nodes remain valid explicit targets. Use an unallocated ID.
        scene
            .toggle
            .semantic_labelled_by([gfx_ui::ids::ElementId::new(u64::MAX)]);
        assert_eq!(assert_labels(scene.as_mut(), ctx, &[]), identity);
        configure_switch(scene.toggle.as_mut(), ctx, true);
        assert_eq!(
            assert_labels(scene.as_mut(), ctx, &["second", "first", "next"]),
            identity
        );
        configure_switch(scene.toggle.as_mut(), ctx, false);
        assert_eq!(assert_labels(scene.as_mut(), ctx, &[]), identity);
        scene.toggle.semantic_labelled_by([]);
        assert_eq!(assert_labels(scene.as_mut(), ctx, &[]), identity);
        scene.toggle.semantics_handle().clear_labelled_by();
        assert_eq!(assert_labels(scene.as_mut(), ctx, &["next"]), identity);
    });
}

#[component(hierarchy:root { earlier wrapper { carrier { toggle } } })]
struct Wrapped {
    #[child]
    root: Rect,
    #[child]
    earlier: Label,
    #[child]
    wrapper: Label,
    #[child]
    carrier: Rect,
    #[child]
    toggle: Switch,
}

#[test]
fn wrapping_priority_skips_only_native_hosts_and_follows_author_overrides() {
    with_build_context(|ctx| {
        let mut scene = Wrapped::build(ctx).unwrap();
        setup(ctx, scene.root.as_mut());
        configure_switch(scene.toggle.as_mut(), ctx, false);
        label(
            scene.earlier.as_mut(),
            ctx,
            scene.toggle.as_mut(),
            "earlier",
        );
        scene
            .wrapper
            .configure(
                ctx,
                &Theme::default(),
                LabelProps {
                    text: "Wrapper",
                    has_custom_content: true,
                    ..Default::default()
                },
            )
            .unwrap();
        scene.wrapper.automation_id("wrapper");

        let identity = assert_labels(scene.as_mut(), ctx, &["earlier"]);
        let assembly = Provider::children_host(ctx, scene.carrier.as_ref()).unwrap();
        // The wrapping Label supplies the name even with no connect call for this control.
        assert_eq!(assert_labels(scene.as_mut(), ctx, &["wrapper"]), identity);
        let authored = Provider::new(ctx, scene.carrier.as_ref()).unwrap();
        assert_eq!(assert_labels(scene.as_mut(), ctx, &["earlier"]), identity);
        drop(authored);
        assert_eq!(assert_labels(scene.as_mut(), ctx, &["wrapper"]), identity);
        drop(assembly);
        assert_eq!(assert_labels(scene.as_mut(), ctx, &["earlier"]), identity);
    });
}
