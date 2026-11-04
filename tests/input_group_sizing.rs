//! Single-line native controls use the actual font-content box, not a generic paragraph box.
#[path = "support/context.rs"]
mod font_context;
use font_context::with_fonts as with_build_context;
use gfx_ui_shadcn::{
    gfx_ui::{
        animation::VisualTransition,
        build::Widget,
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::settled_semantic_snapshot,
        var::StateCell,
    },
    input::{InputEvents, InputProps, InputState},
    input_group::{
        InputGroup, InputGroupAddon, InputGroupAddonEvents, InputGroupAddonProps, InputGroupAlign,
        InputGroupInput,
    },
    style::Style,
    theme::{Mode, Theme},
};
#[component(hierarchy:root {group {input addon {label}}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    group: InputGroup,
    #[child]
    input: InputGroupInput,
    #[child]
    addon: InputGroupAddon,
    #[child]
    label: Text,
}
fn control_case(width: f32, normal: f32, style: Style) {
    for value in ["", "AAPL"] {
        with_build_context(|ctx| {
            let mut scene = Scene::build(ctx).unwrap();
            scene
                .root
                .width(px(width))
                .height(px(540.0))
                .flex_direction(flex_column());
            // Match a real mounted window: viewport is known before the editor is configured.
            settled_semantic_snapshot(scene.as_mut(), ctx, (width, 540.0)).unwrap();
            let theme = Theme::new(Mode::Light, style);
            theme.motion.set(VisualTransition::Instant);
            scene.group.configure(ctx, &theme).unwrap();
            scene.group.width(px(320.0));
            scene
                .input
                .configure(
                    ctx,
                    &theme,
                    &InputState::new(value),
                    InputProps {
                        accessible_name: "Amount",
                        placeholder: "Enter a value",
                    },
                    InputEvents::default(),
                )
                .unwrap();
            let align = StateCell::new(InputGroupAlign::BlockEnd);
            scene
                .addon
                .configure(
                    ctx,
                    &theme,
                    InputGroupAddonProps {
                        align_source: Some(&align),
                        ..Default::default()
                    },
                    InputGroupAddonEvents::default(),
                )
                .unwrap();
            scene.label.text("Optional".to_owned());
            let id = scene.input.id();
            for mode in [
                InputGroupAlign::BlockEnd,
                InputGroupAlign::BlockStart,
                InputGroupAlign::InlineEnd,
            ] {
                align.set(mode);
                settled_semantic_snapshot(scene.as_mut(), ctx, (width, 540.0)).unwrap();
                let expected = if mode == InputGroupAlign::InlineEnd {
                    if style == Style::Nova { 32.0 } else { 36.0 }
                } else {
                    normal + 16.0
                };
                assert_eq!(
                    ctx.tree.size(id).unwrap().1,
                    expected,
                    "single-line intrinsic height must follow the font and actual padding"
                );
                assert_eq!(scene.input.root.root.text.get_line_height(), normal);
                assert_eq!(scene.input.root.root.placeholder.get_line_height(), normal);
                assert_eq!(scene.input.root.root.text.editing_handle().text(), value);
                assert_eq!(scene.input.id(), id);
            }
        });
    }
}

#[test]
fn single_line_column_control_uses_font_normal_intrinsics_and_keeps_inline_height() {
    // Source Inter normal boxes are 20px at 16px type and 17px at 14px type.
    for (width, normal, style) in [
        (760.0, 20.0, Style::Nova),
        (760.0, 20.0, Style::Vega),
        (900.0, 17.0, Style::Nova),
    ] {
        control_case(width, normal, style);
    }
}

#[test]
#[ignore = "Taffy 0.15 preserves preferred height for unresolved percentage basis; see docs/input-group.md"]
fn wide_vega_column_uses_content_over_preferred_height() {
    control_case(900.0, 17.0, Style::Vega);
}

#[test]
#[ignore = "Known Taffy 0.15 difference from the paired browser model; see docs/input-group.md"]
fn unresolved_percent_basis_uses_content_instead_of_a_larger_preferred_height() {
    use gfx_ui_shadcn::gfx_ui::lib::taffy::{self, prelude::*};
    let mut tree = taffy::TaffyTree::<()>::new();
    tree.disable_rounding();
    let payload = tree
        .new_leaf(taffy::Style {
            size: Size {
                width: Dimension::auto(),
                height: length(17.0),
            },
            flex_shrink: 0.0,
            ..Default::default()
        })
        .unwrap();
    let input = tree
        .new_with_children(
            taffy::Style {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: percent(0.0),
                size: Size {
                    width: percent(1.0),
                    height: length(36.0),
                },
                padding: taffy::Rect {
                    top: length(12.0),
                    bottom: length(4.0),
                    left: length(0.0),
                    right: length(0.0),
                },
                ..Default::default()
            },
            &[payload],
        )
        .unwrap();
    let parent = tree
        .new_with_children(
            taffy::Style {
                flex_direction: FlexDirection::Column,
                size: Size {
                    width: length(100.0),
                    height: auto(),
                },
                ..Default::default()
            },
            &[input],
        )
        .unwrap();
    tree.compute_layout(parent, Size::MAX_CONTENT).unwrap();
    assert_eq!(
        tree.layout(input).unwrap().size.height,
        33.0,
        "unresolved 0% basis uses the 17px content plus 16px padding, not preferred height 36px"
    );
}
