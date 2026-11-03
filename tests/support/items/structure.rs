use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize},
    data::{Attributes, DataAttributes},
    gfx_ui::{
        build::{BuildContext, Widget},
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::{semantic_snapshot, with_build_context},
        var::State,
    },
    item::*,
    theme::Theme,
};
#[component(hierarchy:root {first {button} second})]
struct Group {
    #[child]
    root: ItemGroup,
    #[child]
    first: Item,
    #[child]
    button: DataAttributes<Button>,
    #[child]
    second: Item,
}
fn gap(ctx: &mut BuildContext, attributes: Attributes) -> f32 {
    let mut group = Group::build(ctx).unwrap();
    let theme = Theme::default();
    theme
        .motion
        .set(gfx_ui_shadcn::gfx_ui::animation::VisualTransition::Instant);
    group.root.configure(ctx, &theme).unwrap();
    group.root.width(px(480.));
    group
        .first
        .configure(ctx, &theme, ItemProps::default(), ItemEvents::default())
        .unwrap();
    group.first.automation_id("first");
    group
        .second
        .configure(ctx, &theme, ItemProps::default(), ItemEvents::default())
        .unwrap();
    group.second.automation_id("second");
    group
        .button
        .root
        .configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Open",
                size: ButtonSize::Sm,
                ..Default::default()
            },
            ButtonEvents::default(),
        )
        .unwrap();
    group
        .button
        .configure(ctx, &State::new(attributes))
        .unwrap();
    let native = semantic_snapshot(group.as_mut(), ctx, (480., 300.)).unwrap();
    let first = native.unique_node_by_automation_id("first").unwrap().bounds;
    let second = native
        .unique_node_by_automation_id("second")
        .unwrap()
        .bounds;
    second.y - first.y - first.height
}
#[test]
fn a_small_button_prop_is_not_a_data_size_attribute() {
    with_build_context(|ctx| assert_eq!(gap(ctx, Attributes::default()), 16.));
}
#[test]
fn explicit_data_size_on_a_non_item_descendant_participates_in_the_group_selector() {
    with_build_context(|ctx| assert_eq!(gap(ctx, Attributes::default().with("size", "xs")), 8.));
}

#[component(hierarchy:root {content {title {text}} actions})]
struct LongTitle {
    #[child]
    root: Item,
    #[child]
    content: ItemContent,
    #[child]
    title: ItemTitle,
    #[child]
    text: gfx_ui_shadcn::gfx_ui::elements::Text,
    #[child]
    actions: ItemActions,
}
// A pure Taffy tree also reports a 400px title inside a 164px content track.
// Preserve the CSS contract without a component-local max-width compensation.
#[test]
#[ignore = "Official Taffy 0.15 fit-content cross-size differs from CSS; see docs/item.md"]
fn title_fit_content_matches_the_browser_available_cross_size() {
    with_build_context(|ctx| {
        let mut row = LongTitle::build(ctx).unwrap();
        let theme = Theme::default();
        row.root
            .configure(ctx, &theme, ItemProps::default(), ItemEvents::default())
            .unwrap();
        row.root.width(px(280.));
        row.content.configure(ctx, &theme).unwrap();
        row.title.configure(ctx, &theme).unwrap();
        row.text.text(
            "This is a very long title which needs to be limited to a single line".to_owned(),
        );
        row.actions.configure(ctx, &theme).unwrap();
        row.actions.width(px(80.)).height(px(26.));
        row.title.automation_id("title");
        row.content.automation_id("content");
        let snapshot = semantic_snapshot(row.as_mut(), ctx, (480., 300.)).unwrap();
        let title = snapshot
            .unique_node_by_automation_id("title")
            .unwrap()
            .bounds;
        let content = snapshot
            .unique_node_by_automation_id("content")
            .unwrap()
            .bounds;
        assert!(
            title.width <= content.width + 0.03,
            "title={title:?}, content={content:?}"
        );
    });
}

#[component(hierarchy:root {separator})]
struct SeparatorRow {
    #[child]
    root: gfx_ui_shadcn::gfx_ui::elements::Rect,
    #[child]
    separator: ItemSeparator,
}
#[test]
fn switching_separator_orientation_restores_parent_cross_axis_alignment() {
    use gfx_ui_shadcn::{gfx_ui::lib::taffy, separator::Orientation};
    with_build_context(|ctx| {
        let mut row = SeparatorRow::build(ctx).unwrap();
        row.root
            .width(px(240.))
            .height(px(100.))
            .align_items(taffy::AlignItems::CENTER);
        row.separator
            .configure(ctx, &Theme::default(), Orientation::Vertical)
            .unwrap();
        row.separator
            .configure(ctx, &Theme::default(), Orientation::Horizontal)
            .unwrap();
        row.separator.automation_id("separator");
        let snapshot = semantic_snapshot(row.as_mut(), ctx, (240., 100.)).unwrap();
        let separator = snapshot.unique_node_by_automation_id("separator").unwrap();
        assert_eq!(separator.bounds.y, 49.5);
        assert_eq!(separator.bounds.height, 1.);
    });
}
