//! The source className customizes the existing inner div, independently of outer Panel styles.
use super::*;
use gfx_ui_shadcn::{
    gfx_ui::{lib::taffy::LengthPercentage, var::StateCell},
    style::Style,
};

fn configure(f: &mut Fixture, ctx: &mut BuildContext, padding: &StateCell<LengthPercentage>) {
    let mounts = f.mounts.clone();
    let padding = padding.clone();
    f.entry
        .content
        .panel
        .configure_with_inner::<Text, _>(
            ctx,
            &f.theme,
            &f.entry.context(),
            AccordionContentProps::default(),
            move |inner, body, _| {
                mounts.set(mounts.get() + 1);
                inner
                    .pad_left(&padding)
                    .pad_top(px(6.))
                    .pad_bottom(px(4.))
                    .automation_id("source-inner");
                body.text("Custom inner content".to_owned())
                    .font_size(14.)
                    .line_height(20.)
                    .width(pct(100.))
                    .automation_id("inner-child");
                Ok(())
            },
        )
        .unwrap();
}

fn bounds(
    snapshot: &AutomationSnapshot,
    id: &str,
) -> gfx_ui_shadcn::gfx_ui::semantics::AutomationBounds {
    snapshot.unique_node_by_automation_id(id).unwrap().bounds
}

#[test]
fn inner_container_padding_and_outer_panel_size_are_independent() {
    with_build_context(|ctx| {
        let mut f = Fixture::new(ctx, true, false);
        f.entry.content.panel.width(px(320.));
        configure(&mut f, ctx, &StateCell::new(LengthPercentage::length(12.)));
        let snapshot = f.frame(ctx);
        let inner = bounds(&snapshot, "source-inner");
        let child = bounds(&snapshot, "inner-child");
        let panel = snapshot
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Region)
            .unwrap()
            .bounds;
        assert_eq!(inner.width, 320.);
        assert_eq!(panel.width, 320.);
        assert_eq!(inner.height, 30.);
        assert_eq!(panel.height, 30.);
        assert_eq!(child.x - inner.x, 12.);
        assert_eq!(child.y - inner.y, 6.);
        assert_eq!(inner.width - child.width, 12.);
        assert_eq!(f.mounts.get(), 1);
    });
}

#[test]
fn live_inner_property_bindings_and_theme_changes_retain_the_same_body() {
    with_build_context(|ctx| {
        let mut f = Fixture::new(ctx, true, false);
        let padding = StateCell::new(LengthPercentage::length(12.));
        configure(&mut f, ctx, &padding);
        let first = f.frame(ctx);
        let inner_id = first
            .unique_node_by_automation_id("source-inner")
            .unwrap()
            .id;
        let child_id = first
            .unique_node_by_automation_id("inner-child")
            .unwrap()
            .id;
        padding.set(LengthPercentage::length(28.));
        f.theme.style.set(Style::Vega);
        let next = f.frame(ctx);
        assert_eq!(
            next.unique_node_by_automation_id("source-inner")
                .unwrap()
                .id,
            inner_id
        );
        assert_eq!(
            next.unique_node_by_automation_id("inner-child").unwrap().id,
            child_id
        );
        let inner = bounds(&next, "source-inner");
        let child = bounds(&next, "inner-child");
        assert_eq!(child.x - inner.x, 28.);
        assert_eq!(
            inner.height, 30.,
            "theme reinstalled its bottom padding over an explicit inner declaration"
        );
        assert_eq!(
            f.mounts.get(),
            1,
            "live styles reran the application mount factory"
        );
    });
}

#[test]
fn inner_factory_is_lazy_and_default_reopen_recreates_both_native_owners() {
    with_build_context(|ctx| {
        let mut f = Fixture::new(ctx, false, false);
        configure(&mut f, ctx, &StateCell::new(LengthPercentage::length(12.)));
        f.frame(ctx);
        assert_eq!(f.mounts.get(), 0);
        f.state.value.set(vec!["entry".into()]);
        let first = f.frame(ctx);
        let old_inner = first
            .unique_node_by_automation_id("source-inner")
            .unwrap()
            .id;
        let old_child = first
            .unique_node_by_automation_id("inner-child")
            .unwrap()
            .id;
        f.state.value.set(vec![]);
        let closed = f.frame(ctx);
        assert!(
            closed
                .unique_node_by_automation_id("source-inner")
                .is_none()
        );
        f.state.value.set(vec!["entry".into()]);
        let next = f.frame(ctx);
        assert_ne!(
            next.unique_node_by_automation_id("source-inner")
                .unwrap()
                .id,
            old_inner
        );
        assert_ne!(
            next.unique_node_by_automation_id("inner-child").unwrap().id,
            old_child
        );
        assert_eq!(f.mounts.get(), 2);
        assert_eq!(bounds(&next, "source-inner").height, 30.);
    });
}

#[test]
fn retained_closed_body_keeps_its_inner_owner_and_live_application_bindings() {
    with_build_context(|ctx| {
        let mut f = Fixture::new(ctx, true, true);
        let padding = StateCell::new(LengthPercentage::length(12.));
        configure(&mut f, ctx, &padding);
        let first = f.frame(ctx);
        let old_inner = first
            .unique_node_by_automation_id("source-inner")
            .unwrap()
            .id;
        let old_child = first
            .unique_node_by_automation_id("inner-child")
            .unwrap()
            .id;
        f.state.value.set(vec![]);
        assert!(
            f.frame(ctx)
                .unique_node_by_automation_id("source-inner")
                .is_none()
        );
        padding.set(LengthPercentage::length(28.));
        f.state.value.set(vec!["entry".into()]);
        let next = f.frame(ctx);
        assert_eq!(
            next.unique_node_by_automation_id("source-inner")
                .unwrap()
                .id,
            old_inner
        );
        assert_eq!(
            next.unique_node_by_automation_id("inner-child").unwrap().id,
            old_child
        );
        assert_eq!(
            bounds(&next, "inner-child").x - bounds(&next, "source-inner").x,
            28.
        );
        assert_eq!(f.mounts.get(), 1);
    });
}

#[test]
fn custom_inner_uses_the_existing_wrapper_instead_of_adding_a_layout_node() {
    fn count(custom: bool) -> usize {
        with_build_context(|ctx| {
            let mut f = Fixture::new(ctx, true, false);
            if custom {
                configure(&mut f, ctx, &StateCell::new(LengthPercentage::length(12.)));
            }
            f.frame(ctx);
            layout_node_count(ctx)
        })
    }
    assert_eq!(count(true), count(false));
}

#[test]
fn rejected_foreign_inner_configuration_preserves_the_working_factory() {
    with_build_context(|ctx| {
        let mut f = Fixture::new(ctx, false, false);
        configure(&mut f, ctx, &StateCell::new(LengthPercentage::length(12.)));
        let invoked = Rc::new(Cell::new(false));
        let called = invoked.clone();
        with_build_context(|other| {
            assert!(
                f.entry
                    .content
                    .panel
                    .configure_with_inner::<Text, _>(
                        other,
                        &f.theme,
                        &f.entry.context(),
                        AccordionContentProps::default(),
                        move |_, _, _| {
                            called.set(true);
                            Ok(())
                        },
                    )
                    .is_err()
            );
        });
        f.state.value.set(vec!["entry".into()]);
        let snapshot = f.frame(ctx);
        assert!(
            snapshot
                .unique_node_by_automation_id("inner-child")
                .is_some()
        );
        assert!(!invoked.get());
        assert_eq!(f.mounts.get(), 1);
    });
}
