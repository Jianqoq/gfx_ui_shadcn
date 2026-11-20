#[path = "../examples/support/button_group_input_group_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    button_group::{ButtonGroupState, Orientation},
    gfx_ui::{
        build::Widget, lib::taffy::LengthPercentage, testing::with_build_context, var::StateCell,
    },
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
use serde_json::Value;

#[test]
fn input_group_slot_and_descendants_follow_browser_join_geometry() {
    let reference: Value = serde_json::from_str(include_str!(
        "fixtures/button-group-input-group-browser.json"
    ))
    .unwrap();
    let mut errors = Vec::new();
    for profile in reference["profiles"].as_array().unwrap() {
        let viewports = std::iter::once((520., &profile["groups"])).chain(
            profile["responsive"]
                .as_array()
                .unwrap()
                .iter()
                .map(|entry| (entry["width"].as_f64().unwrap() as f32, &entry["groups"])),
        );
        for (viewport, groups) in viewports {
            with_build_context(|ctx| {
                ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
                let theme = Theme::new(
                    if profile["mode"] == "dark" {
                        Mode::Dark
                    } else {
                        Mode::Light
                    },
                    if profile["style"] == "vega" {
                        Style::Vega
                    } else {
                        Style::Nova
                    },
                );
                let orientation = if profile["orientation"] == "vertical" {
                    Orientation::Vertical
                } else {
                    Orientation::Horizontal
                };
                let state = ButtonGroupState {
                    orientation: StateCell::new(orientation),
                };
                let mut scene = fixture::Scene::build(ctx).unwrap();
                scene.configure(&theme, &state).unwrap();

                let snap = frames::idle(scene.as_mut(), ctx, (viewport, 640.)).unwrap();
                let bounds = |id: &str| {
                    snap.unique_node_by_automation_id(id)
                        .unwrap_or_else(|| panic!("missing native node {id}, profile {profile}"))
                        .bounds
                };
                let mut compare = |key: &str, actual: [f32; 4], expected: [f32; 4]| {
                    if !actual
                        .into_iter()
                        .zip(expected)
                        .all(|(a, b)| (a - b).abs() <= 0.07)
                    {
                        errors.push(format!(
                            "{}/{}/{} {viewport}px {key}: native {actual:?}, source {expected:?}",
                            profile["style"], profile["mode"], profile["orientation"]
                        ));
                    }
                };
                let native_groups = [
                    &scene.first,
                    &scene.middle,
                    &scene.last,
                    &scene.single,
                    &scene.intrinsic,
                ];
                for (native, group) in native_groups.into_iter().zip(groups.as_array().unwrap()) {
                    let [content]: [_; 1] =
                        ctx.tree.children(native.id()).unwrap().try_into().unwrap();
                    let slots = ctx.tree.children(content).unwrap();
                    let members = group["members"].as_array().unwrap();
                    assert_eq!(slots.len(), members.len());
                    let row = group["name"].as_str().unwrap();
                    if fixture::has_narrow_fit_content_difference(viewport, orientation, row) {
                        continue;
                    }
                    let parent = bounds(row);
                    compare(
                        row,
                        [parent.width, 0., 0., 0.],
                        [group["width"].as_f64().unwrap() as f32, 0., 0., 0.],
                    );
                    for (slot, member) in slots.into_iter().zip(members) {
                        let tag = member["name"].as_str().unwrap();
                        let id = format!("{row}-{tag}");
                        let actual = bounds(&id);
                        compare(
                            &id,
                            [
                                actual.x - parent.x,
                                actual.y - parent.y,
                                actual.width,
                                actual.height,
                            ],
                            serde_json::from_value(member["bounds"].clone()).unwrap(),
                        );
                        if tag == "amount" {
                            let borders = ctx.tree.taffy_style(slot).unwrap().border;
                            for (offset, width) in
                                [borders.top, borders.right, borders.bottom, borders.left]
                                    .into_iter()
                                    .enumerate()
                            {
                                let source = member["outline"][4 + offset].as_f64().unwrap() as f32;
                                assert_eq!(
                                    width,
                                    LengthPercentage::length(source),
                                    "{id} {offset}"
                                );
                            }
                            for part in ["input", "addon"] {
                                let id = format!("{row}-{part}");
                                let child = bounds(&id);
                                compare(
                                    &id,
                                    [
                                        child.x - actual.x,
                                        child.y - actual.y,
                                        child.width,
                                        child.height,
                                    ],
                                    serde_json::from_value(member[part].clone()).unwrap(),
                                );
                            }
                        }
                    }
                }
            });
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
#[ignore = "Taffy 0.15.1 measures fit-content against max-content in this row"]
fn fit_content_grid_in_flex_row_shrinks_to_available_width() {
    use gfx_ui_shadcn::gfx_ui::lib::taffy::{self, prelude::*};
    use taffy::{GridTemplateComponent, MaxTrackSizingFunction, MinTrackSizingFunction};

    let size = |width| Size {
        width,
        height: length(32.),
    };
    let mut tree = TaffyTree::<()>::new();
    let action = Style {
        size: size(length(52.)),
        flex_shrink: 0.,
        ..Default::default()
    };
    let prev = tree.new_leaf(action.clone()).unwrap();
    let next = tree.new_leaf(action).unwrap();
    // An out-of-flow leaf makes Taffy run its grid algorithm without in-flow contributions.
    let marker = tree
        .new_leaf(Style {
            position: Position::Absolute,
            ..Default::default()
        })
        .unwrap();
    let editor = tree
        .new_with_children(
            Style {
                display: Display::Grid,
                size: size(percent(1.)),
                min_size: Size {
                    width: length(0.),
                    height: auto(),
                },
                grid_template_columns: vec![
                    GridTemplateComponent::Single(TrackSizingFunction {
                        min: MinTrackSizingFunction::length(0.),
                        max: MaxTrackSizingFunction::length(278.),
                    }),
                    fr(1.),
                ],
                ..Default::default()
            },
            &[marker],
        )
        .unwrap();
    let input = tree
        .new_with_children(
            Style {
                size: size(percent(1.)),
                min_size: Size {
                    width: length(0.),
                    height: auto(),
                },
                ..Default::default()
            },
            &[editor],
        )
        .unwrap();
    let group = tree
        .new_with_children(
            Style {
                size: size(Dimension::fit_content()),
                ..Default::default()
            },
            &[prev, input, next],
        )
        .unwrap();
    let root = tree
        .new_with_children(
            Style {
                size: Size {
                    width: length(280.),
                    height: auto(),
                },
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::START,
                ..Default::default()
            },
            &[group],
        )
        .unwrap();
    tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
    assert_eq!(
        [root, group, input].map(|id| tree.layout(id).unwrap().size.width),
        [280., 280., 176.]
    );
}
