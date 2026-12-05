use gfx_ui_shadcn::{
    direction::Direction,
    gfx_ui::{
        build::Widget,
        motion::MotionPolicy,
        semantics::AutomationSnapshot,
        testing::{semantic_snapshot, with_build_context},
        var::StateCell,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{FONT_INTER, Theme},
    toggle::{Toggle, ToggleEvents, ToggleIconPosition, ToggleProps, ToggleState, ToggleVariant},
    toggle_group::{ToggleGroup, ToggleGroupEvents, ToggleGroupProps, ToggleGroupState},
};

const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 12h16m-6-6 6 6-6 6"/></svg>"#;

#[test]
fn toggle_reflows_inline_children_on_live_layout_direction_changes() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let theme = Theme::default();
            theme.style.set(style);
            theme.motion.set(MotionPolicy::Instant);
            let direction = StateCell::new(LayoutDirection::Ltr);
            let mut widget = LayoutDirectionProvider::<Toggle>::build(ctx).unwrap();
            widget.configure(ctx, &direction).unwrap();
            widget
                .root
                .configure(
                    ctx,
                    &theme,
                    &ToggleState::default(),
                    ToggleProps {
                        label: "Buy بيع 12.5",
                        icon: Some(ICON),
                        icon_position: ToggleIconPosition::InlineStart,
                        variant: ToggleVariant::Outline,
                        ..Default::default()
                    },
                    ToggleEvents::default(),
                )
                .unwrap();
            semantic_snapshot(widget.as_mut(), ctx, (400.0, 160.0)).unwrap();
            let id = widget.id();
            let icon = widget.root.leading.id();
            let left = widget.root.leading.get_base().world_bounds().x0;
            assert!(left < widget.root.label.get_base().world_bounds().x0);
            let label_rtl = |toggle: &Toggle| {
                toggle
                    .label
                    .with_prepared_layout(|view| view.runs().next().unwrap().rtl)
                    .unwrap()
            };
            assert!(!label_rtl(&widget.root));

            direction.set(LayoutDirection::Rtl);
            semantic_snapshot(widget.as_mut(), ctx, (400.0, 160.0)).unwrap();
            assert!(
                widget.root.leading.get_base().world_bounds().x0
                    > widget.root.label.get_base().world_bounds().x0,
                "{style:?}: inline-start follows RTL"
            );
            assert!(label_rtl(&widget.root));
            assert_eq!(widget.id(), id);
            assert_eq!(widget.root.leading.id(), icon);

            direction.set(LayoutDirection::Ltr);
            semantic_snapshot(widget.as_mut(), ctx, (400.0, 160.0)).unwrap();
            assert_eq!(widget.root.leading.get_base().world_bounds().x0, left);
            assert!(!label_rtl(&widget.root));
        });
    }
}

fn add_icon_items(group: &ToggleGroup, theme: &Theme) {
    let handle = group.handle();
    for id in ["first", "second"] {
        let theme = theme.clone();
        handle
            .push_with(id, move |item, ctx| {
                item.configure(
                    ctx,
                    &theme,
                    &ToggleState::default(),
                    ToggleProps {
                        label: id,
                        icon: Some(ICON),
                        ..Default::default()
                    },
                    ToggleEvents::default(),
                )?;
                item.automation_id(id);
                item.label.automation_id(format!("{id}-label"));
                item.leading.automation_id(format!("{id}-icon"));
                Ok(())
            })
            .unwrap();
    }
}

fn assert_group_order(snapshot: &AutomationSnapshot, rtl: bool) {
    let x = |id| snapshot.unique_node_by_automation_id(id).unwrap().bounds.x;
    assert_eq!(x("first") > x("second"), rtl);
    assert_eq!(x("first-icon") > x("first-label"), rtl);
}

#[test]
fn toggle_group_layout_scope_overrides_fallback_for_row_and_icons() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let mut group = LayoutDirectionProvider::<ToggleGroup>::build(ctx).unwrap();
        let direction = StateCell::new(LayoutDirection::Rtl);
        group.configure(ctx, &direction).unwrap();
        let state = ToggleGroupState::default();
        group
            .root
            .configure(
                &theme,
                &state,
                ToggleGroupProps::default(),
                ToggleGroupEvents::default(),
            )
            .unwrap();
        add_icon_items(&group.root, &theme);

        for (scope, fallback) in [
            (LayoutDirection::Rtl, Direction::Ltr),
            (LayoutDirection::Ltr, Direction::Rtl),
        ] {
            direction.set(scope);
            state.layout_direction.set(fallback);
            let snapshot = semantic_snapshot(group.as_mut(), ctx, (400., 160.)).unwrap();
            assert_group_order(&snapshot, scope == LayoutDirection::Rtl);
        }
    });
}

#[test]
fn toggle_group_fallback_direction_applies_to_retained_items_without_a_scope() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let mut group = ToggleGroup::build(ctx).unwrap();
        let state = ToggleGroupState::default();
        state.layout_direction.set(Direction::Rtl);
        group
            .configure(
                &theme,
                &state,
                ToggleGroupProps::default(),
                ToggleGroupEvents::default(),
            )
            .unwrap();
        add_icon_items(&group, &theme);
        let rtl = semantic_snapshot(group.as_mut(), ctx, (400.0, 160.0)).unwrap();
        assert_group_order(&rtl, true);

        state.layout_direction.set(Direction::Ltr);
        let ltr = semantic_snapshot(group.as_mut(), ctx, (400.0, 160.0)).unwrap();
        assert_group_order(&ltr, false);
        for id in ["first", "second"] {
            assert_eq!(
                rtl.unique_node_by_automation_id(id).unwrap().id,
                ltr.unique_node_by_automation_id(id).unwrap().id
            );
        }
    });
}
