use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget, WidgetTraceCollect},
        devtools::DevtoolsStyleProperty,
        ids::ElementId,
        motion::MotionPolicy,
        semantics::AutomationSnapshot,
        testing::{settled_semantic_snapshot, with_build_context},
    },
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
    toggle::{
        ToggleEvents, ToggleIconPosition, ToggleProps, ToggleSize, ToggleState, ToggleVariant,
    },
    toggle_group::{
        Orientation, ToggleGroup, ToggleGroupEvents, ToggleGroupProps, ToggleGroupState,
    },
};
use serde_json::Value;
use std::{cell::RefCell, rc::Rc, time::Duration};

const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 12h16m-6-6 6 6-6 6"/></svg>"#;
const VIEWPORT: (f32, f32) = (370.0, 190.0);

struct Item {
    name: &'static str,
    root: ElementId,
    surface: ElementId,
    label: ElementId,
    icon: Option<ElementId>,
}

fn add_items(group: &ToggleGroup, theme: &Theme) -> Rc<RefCell<Vec<Item>>> {
    let items = Rc::new(RefCell::new(Vec::new()));
    let handle = group.handle();
    for (name, label, icon) in [("first", "", Some(ICON)), ("second", "Toggle", None)] {
        let theme = theme.clone();
        let items = items.clone();
        handle
            .push_with(name, move |item, ctx| {
                item.configure(
                    ctx,
                    &theme,
                    &ToggleState::default(),
                    ToggleProps {
                        label,
                        accessible_name: Some(name),
                        icon,
                        icon_position: ToggleIconPosition::InlineStart,
                        ..Default::default()
                    },
                    ToggleEvents::default(),
                )?;
                item.automation_id(name);
                items.borrow_mut().push(Item {
                    name,
                    root: item.id(),
                    surface: item.surface.id(),
                    label: item.label.id(),
                    icon: icon.map(|_| item.leading.id()),
                });
                Ok(())
            })
            .unwrap();
    }
    items
}

fn numbers<const N: usize>(
    phase: &str,
    label: &str,
    native: [f32; N],
    expected: &Value,
    tolerance: f64,
) {
    let browser = expected.as_array().unwrap();
    assert_eq!(browser.len(), N);
    for (index, (native, browser)) in native.into_iter().zip(browser).enumerate() {
        let browser = browser.as_f64().unwrap();
        assert!(
            (f64::from(native) - browser).abs() <= tolerance,
            "{phase}, {label}[{index}] native {native}, Chromium {browser}",
        );
    }
}

fn assert_frame(
    group: &ToggleGroup,
    ctx: &BuildContext,
    snapshot: &AutomationSnapshot,
    items: &[Item],
    expected: &Value,
    phase: &str,
) {
    let traces = group.collect_widget_trace();
    let root = snapshot
        .unique_node_by_automation_id("group")
        .unwrap()
        .bounds;
    for (item, expected) in items.iter().zip(expected["items"].as_array().unwrap()) {
        let name = item.name;
        let layout = ctx.tree.layout(item.surface).unwrap();
        numbers(
            phase,
            &format!("{name} padding"),
            [layout.padding.left, layout.padding.right],
            &expected["padding"],
            0.025,
        );
        let style = traces
            .iter()
            .find(|trace| trace.id == item.surface)
            .unwrap()
            .style;
        let radius = |property| style.value(property).unwrap();
        numbers(
            phase,
            &format!("{name} corners"),
            [
                radius(DevtoolsStyleProperty::RectRadiusTopLeft),
                radius(DevtoolsStyleProperty::RectRadiusTopRight),
                radius(DevtoolsStyleProperty::RectRadiusBottomRight),
                radius(DevtoolsStyleProperty::RectRadiusBottomLeft),
            ],
            &expected["radii"],
            0.025,
        );
        numbers(
            phase,
            &format!("{name} border widths"),
            [
                layout.border.top,
                layout.border.right,
                layout.border.bottom,
                layout.border.left,
            ],
            &expected["borders"],
            0.001,
        );
        if name == "second" {
            let text = traces
                .iter()
                .find(|trace| trace.id == item.label)
                .unwrap()
                .style;
            let actual = text.value(DevtoolsStyleProperty::TextFontSize).unwrap();
            assert!(
                (f64::from(actual) - expected["font"].as_f64().unwrap()).abs() < 0.025,
                "{phase}, font native {actual}, Chromium {}",
                expected["font"],
            );
        }
        if let Some(icon) = item.icon {
            let size = ctx.tree.layout(icon).unwrap().size;
            numbers(
                phase,
                "icon",
                [size.width, size.height],
                &expected["icon"],
                0.025,
            );
        }
        let node = snapshot.unique_node_by_automation_id(name).unwrap();
        let rect = node.bounds;
        numbers(
            phase,
            name,
            [rect.x - root.x, rect.y - root.y, rect.width, rect.height],
            &expected["bounds"],
            0.5,
        );
        assert_eq!(
            node.pressed,
            expected["pressed"].as_bool(),
            "{phase}, {name}"
        );
    }
    numbers(
        phase,
        "group",
        [root.width, root.height],
        &expected["group"],
        0.5,
    );
    let a = snapshot
        .unique_node_by_automation_id("first")
        .unwrap()
        .bounds;
    let b = snapshot
        .unique_node_by_automation_id("second")
        .unwrap()
        .bounds;
    let gap = if (a.x - b.x).abs() < 0.1 {
        b.y - a.y - a.height
    } else {
        b.x - a.x - a.width
    };
    assert!((f64::from(gap) - expected["gap"].as_f64().unwrap()).abs() < 0.025);
}

fn seek(ctx: &mut BuildContext, items: &[Item], milliseconds: f64) {
    for item in items {
        for id in ctx.motion_manager.get_component_animations(&item.root) {
            if !ctx.motion_manager.get(id).unwrap().duration.is_zero() {
                ctx.motion_manager.pause_animation(id);
                ctx.motion_manager
                    .get_mut(id)
                    .unwrap()
                    .seek(Duration::from_secs_f64(milliseconds / 1000.0));
            }
        }
    }
    ctx.motion_manager.update_animations().unwrap();
}

#[test]
fn newly_mounted_items_use_the_current_group_recipe_without_initial_paint_transitions() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            let theme = Theme::new(Mode::Light, style);
            theme
                .motion
                .set(MotionPolicy::Animated(Duration::from_millis(150)));
            let initial = ToggleGroupState::default();
            let configured = ToggleGroupState::default();
            configured.value.set(vec!["second".into()]);
            let mut group = ToggleGroup::build(ctx).unwrap();
            group
                .configure(
                    &theme,
                    &initial,
                    ToggleGroupProps::default(),
                    ToggleGroupEvents::default(),
                )
                .unwrap();
            let items = add_items(&group, &theme);
            group
                .configure(
                    &theme,
                    &configured,
                    ToggleGroupProps {
                        variant: Some(ToggleVariant::Outline),
                        spacing: 0.0,
                        ..Default::default()
                    },
                    ToggleGroupEvents::default(),
                )
                .unwrap();
            let snapshot = settled_semantic_snapshot(group.as_mut(), ctx, VIEWPORT).unwrap();
            assert_eq!(
                snapshot
                    .unique_node_by_automation_id("first")
                    .unwrap()
                    .pressed,
                Some(false)
            );
            assert_eq!(
                snapshot
                    .unique_node_by_automation_id("second")
                    .unwrap()
                    .pressed,
                Some(true)
            );
            ctx.motion_manager.update_animations().unwrap();
            for item in items.borrow().iter() {
                assert!(
                    ctx.motion_manager
                        .get_component_animations(&item.root)
                        .into_iter()
                        .all(|id| !ctx.motion_manager.get(id).unwrap().is_running()),
                    "{style:?} initial recipe started an item transition",
                );
            }
        });
    }
}

#[test]
fn retained_group_geometry_matches_react_spacing_size_and_midflight_reversal() {
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/toggle-group-layout-browser.json")).unwrap();
    let reports = fixture["reports"].as_array().unwrap();
    assert_eq!(reports.len(), 16);
    for sample in reports {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let style = if sample["style"] == "nova" {
                Style::Nova
            } else {
                Style::Vega
            };
            let mode = if sample["mode"] == "light" {
                Mode::Light
            } else {
                Mode::Dark
            };
            let theme = Theme::new(mode, style);
            theme
                .motion
                .set(MotionPolicy::Animated(Duration::from_millis(150)));
            let state = ToggleGroupState::default();
            state.value.set(vec!["second".into()]);
            if sample["orientation"] == "vertical" {
                state.orientation.set(Orientation::Vertical);
            }
            let mut group = ToggleGroup::build(ctx).unwrap();
            group.automation_id("group");
            let size_change = sample["change"] == "size";
            let original = ToggleGroupProps {
                variant: Some(ToggleVariant::Outline),
                size: Some(ToggleSize::Default),
                spacing: if size_change { 2.0 } else { 0.0 },
                ..Default::default()
            };
            let changed = if size_change {
                ToggleGroupProps {
                    size: Some(ToggleSize::Sm),
                    ..original
                }
            } else {
                ToggleGroupProps {
                    spacing: 2.0,
                    ..original
                }
            };
            group
                .configure(&theme, &state, original, ToggleGroupEvents::default())
                .unwrap();
            let items = add_items(&group, &theme);
            let before = settled_semantic_snapshot(group.as_mut(), ctx, VIEWPORT).unwrap();
            let items = items.borrow();
            assert_eq!(items.len(), 2);
            let phase = format!(
                "{:?} {:?} {} {}",
                style, mode, sample["orientation"], sample["change"]
            );
            assert_frame(
                &group,
                ctx,
                &before,
                &items,
                &sample["rest"],
                &format!("{phase} rest"),
            );
            group
                .configure(&theme, &state, changed, ToggleGroupEvents::default())
                .unwrap();
            ctx.motion_manager.update_animations().unwrap();
            for direction in ["forward", "reverse"] {
                if direction == "reverse" {
                    seek(ctx, &items, 37.5);
                    group
                        .configure(&theme, &state, original, ToggleGroupEvents::default())
                        .unwrap();
                    ctx.motion_manager.update_animations().unwrap();
                }
                for frame in sample[direction]["frames"].as_array().unwrap() {
                    let ms = frame["ms"].as_f64().unwrap();
                    seek(ctx, &items, ms);
                    let current = settled_semantic_snapshot(group.as_mut(), ctx, VIEWPORT).unwrap();
                    assert_frame(
                        &group,
                        ctx,
                        &current,
                        &items,
                        frame,
                        &format!("{phase} {direction} {ms} ms"),
                    );
                    for item in items.iter() {
                        assert_eq!(
                            before.unique_node_by_automation_id(item.name).unwrap().id,
                            current.unique_node_by_automation_id(item.name).unwrap().id
                        );
                    }
                }
            }
        });
    }
}

#[test]
fn joined_caps_follow_committed_plain_siblings_and_keep_item_selection() {
    use gfx_ui_shadcn::gfx_ui::{elements::Rect, layout::StyleExt, prelude::px};

    for style in [Style::Nova, Style::Vega] {
        for orientation in [Orientation::Horizontal, Orientation::Vertical] {
            with_build_context(|ctx| {
                let theme = Theme::new(Mode::Light, style);
                theme.motion.set(MotionPolicy::Instant);
                let state = ToggleGroupState::default();
                state.orientation.set(orientation);
                state.value.set(vec!["second".into()]);
                let mut group = ToggleGroup::build(ctx).unwrap();
                group
                    .configure(
                        &theme,
                        &state,
                        ToggleGroupProps {
                            spacing: 0.0,
                            variant: Some(ToggleVariant::Outline),
                            ..Default::default()
                        },
                        ToggleGroupEvents::default(),
                    )
                    .unwrap();
                let handle = group.handle();
                let plain = |rect: &mut Box<Rect>, _: &mut BuildContext<'_>| {
                    rect.width(px(8.0)).height(px(16.0));
                    Ok(())
                };
                let (leading, _) = handle.push_plain_with::<Rect, _>(plain).unwrap();
                let items = add_items(&group, &theme);
                let (trailing, _) = handle.push_plain_with::<Rect, _>(plain).unwrap();
                let radius = if style == Style::Nova { 10.0 } else { 8.0 };
                let (outer_start, outer_end, joined) = match orientation {
                    Orientation::Horizontal => (
                        [radius, 0.0, 0.0, radius],
                        [0.0, radius, radius, 0.0],
                        [1.0, 1.0, 1.0, 0.0],
                    ),
                    Orientation::Vertical => (
                        [radius, radius, 0.0, 0.0],
                        [0.0, 0.0, radius, radius],
                        [0.0, 1.0, 1.0, 1.0],
                    ),
                };
                let mut check = |group: &mut ToggleGroup, phase, caps: [bool; 2]| {
                    let snapshot = settled_semantic_snapshot(group, ctx, VIEWPORT).unwrap();
                    let traces = group.collect_widget_trace();
                    for (index, item) in items.borrow().iter().enumerate() {
                        let node = snapshot.unique_node_by_automation_id(item.name).unwrap();
                        assert_eq!(node.pressed, Some(index == 1), "{phase}, {}", item.name);
                        let trace = traces.iter().find(|row| row.id == item.surface).unwrap();
                        let corners = [
                            DevtoolsStyleProperty::RectRadiusTopLeft,
                            DevtoolsStyleProperty::RectRadiusTopRight,
                            DevtoolsStyleProperty::RectRadiusBottomRight,
                            DevtoolsStyleProperty::RectRadiusBottomLeft,
                        ]
                        .map(|property| trace.style.value(property).unwrap());
                        let expected = if !caps[index] {
                            [0.0; 4]
                        } else if index == 0 {
                            outer_start
                        } else {
                            outer_end
                        };
                        assert_eq!(
                            corners, expected,
                            "{style:?} {orientation:?} {phase}, {} corners",
                            item.name
                        );
                        let border = ctx.tree.layout(item.surface).unwrap().border;
                        let expected = if index == 0 && caps[0] {
                            [1.0; 4]
                        } else {
                            joined
                        };
                        assert_eq!(
                            [border.top, border.right, border.bottom, border.left],
                            expected,
                            "{style:?} {orientation:?} {phase}, {} borders",
                            item.name,
                        );
                    }
                };
                check(group.as_mut(), "both plain siblings", [false, false]);
                handle.remove(leading).unwrap();
                check(group.as_mut(), "only trailing sibling", [true, false]);
                handle.remove(trailing).unwrap();
                check(group.as_mut(), "only toggle items", [true, true]);
                let (plain, _) = handle.push_plain_with::<Rect, _>(plain).unwrap();
                check(group.as_mut(), "reinsert trailing sibling", [true, false]);
                handle.move_child(plain, 0).unwrap();
                check(
                    group.as_mut(),
                    "move sibling to leading position",
                    [false, true],
                );
                assert_eq!(state.value.get_ref().as_slice(), ["second"]);
            });
        }
    }
}
