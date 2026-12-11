use super::*;
use crate::{
    anchored::{Align, Position},
    direction::{Direction, DirectionProvider},
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    select::SelectItemLabel,
    test_frames as frames,
};
use gfx_ui::testing::with_build_context;
use std::cell::Cell;

#[component(hierarchy:root {behavior {authored {select trigger}}})]
struct DirectedSelect {
    #[child]
    root: DynChildren,
    #[child]
    behavior: DirectionProvider<Rect>,
    #[child]
    authored: LayoutDirectionProvider<Rect>,
    #[child]
    select: Select<String>,
    #[child]
    trigger: SelectTrigger<String, SelectValue>,
}

impl DirectedSelect {
    fn fixture(
        ctx: &mut BuildContext,
        layout: &StateCell<LayoutDirection>,
        behavior: &StateCell<Direction>,
        theme: &Theme,
        state: &SelectState<String>,
    ) -> Box<Self> {
        ctx.font_system
            .db_mut()
            .load_font_data(crate::theme::FONT_INTER.to_vec());
        let mut scene = Self::build(ctx).unwrap();
        scene.behavior.configure(ctx, Some(behavior)).unwrap();
        scene.authored.configure(ctx, layout).unwrap();
        scene.authored.root.width(px(520.)).height(px(400.));
        theme.motion.set(MotionPolicy::Instant);
        scene
            .select
            .configure(ctx, state, Default::default())
            .unwrap();
        let owner = scene.select.context();
        scene
            .trigger
            .configure(ctx, theme, &owner, Default::default())
            .unwrap();
        scene
            .trigger
            .content_mut()
            .configure(ctx, &owner, "Choose")
            .unwrap();
        scene
            .trigger
            .position(absolute())
            .inset_left(px(260.))
            .inset_top(px(60.))
            .width(px(120.));
        scene.trigger.automation_id("direction-trigger");
        scene
    }
}

#[test]
fn native_trigger_and_portaled_placement_read_independent_css_directions() {
    with_build_context(|ctx| {
        let layout = StateCell::new(LayoutDirection::Ltr);
        let portal = StateCell::new(LayoutDirection::Ltr);
        let behavior = StateCell::new(Direction::Ltr);
        let theme = Theme::default();
        let state = SelectState::new(Some("apple".to_owned())).with_items(State::new(vec![
            SelectItemLabel::new("apple".to_owned(), "Apple"),
        ]));
        let mut scene = DirectedSelect::fixture(ctx, &layout, &behavior, &theme, &state);
        let palette = theme.clone();
        let item_id = Rc::new(Cell::new(None));
        let captured_item = item_id.clone();
        scene
            .select
            .set_content::<SelectItem<String>, _>(
                ctx,
                &theme,
                SelectContentProps {
                    align_item_with_trigger: false,
                    layout_direction: Some(portal.clone()),
                    position: Position {
                        align: Align::End,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                move |content, ctx, context| {
                    content.popup_mut().automation_id("direction-popup");
                    let item = content.body_mut();
                    captured_item.set(Some(item.id()));
                    item.configure(
                        ctx,
                        &palette,
                        context,
                        SelectItemProps::new("apple".into(), "Apple"),
                    )
                },
            )
            .unwrap();
        state.open.set(true);
        let mut popup_id = None;
        for (css, flow, logic, chevron_left, popup_x) in [
            (
                LayoutDirection::Ltr,
                LayoutDirection::Ltr,
                Direction::Ltr,
                false,
                236.,
            ),
            (
                LayoutDirection::Ltr,
                LayoutDirection::Ltr,
                Direction::Rtl,
                false,
                236.,
            ),
            (
                LayoutDirection::Rtl,
                LayoutDirection::Ltr,
                Direction::Rtl,
                true,
                236.,
            ),
            (
                LayoutDirection::Ltr,
                LayoutDirection::Rtl,
                Direction::Rtl,
                false,
                260.,
            ),
            (
                LayoutDirection::Rtl,
                LayoutDirection::Rtl,
                Direction::Ltr,
                true,
                260.,
            ),
            (
                LayoutDirection::Ltr,
                LayoutDirection::Ltr,
                Direction::Ltr,
                false,
                236.,
            ),
        ] {
            layout.set(css);
            portal.set(flow);
            behavior.set(logic);
            let snapshot = frames::idle(scene.as_mut(), ctx, (520., 400.)).unwrap();
            let popup = snapshot
                .unique_node_by_automation_id("direction-popup")
                .unwrap();
            assert_eq!(*popup_id.get_or_insert(popup.id), popup.id);
            let trigger = scene.trigger.get_base().world_bounds();
            let chevron = scene.trigger.chevron_mut().get_base().world_bounds();
            assert_eq!(
                chevron.x0 < trigger.center().x,
                chevron_left,
                "{css:?} {flow:?} {logic:?}"
            );
            assert!(
                (popup.bounds.x - popup_x).abs() < 0.1,
                "{css:?} {flow:?} {logic:?}: {:?}",
                popup.bounds
            );
            let item = ctx.tree.node(item_id.get().unwrap()).unwrap();
            assert_eq!(item.style().direction, flow);
            let indicator = item
                .child_ids()
                .filter_map(|id| ctx.tree.node(id).ok())
                .find(|child| child.style().position == gfx_ui::lib::taffy::Position::Absolute)
                .unwrap()
                .layout();
            let indicator_right =
                item.layout().size.width - indicator.location.x - indicator.size.width;
            assert!(
                (indicator_right - 8.).abs() < 0.1,
                "physical right: {indicator_right}"
            );
        }
    });
}

#[test]
fn changing_base_direction_realigns_the_open_popup_without_replacing_it() {
    let profiles: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/select-aligned-direction-browser.json"
    ))
    .unwrap();
    for profile in profiles {
        with_build_context(|ctx| check_aligned_direction(ctx, &profile));
    }
}

fn check_aligned_direction(ctx: &mut BuildContext, profile: &serde_json::Value) {
    let css_direction = |value: &serde_json::Value| {
        if value == "rtl" {
            LayoutDirection::Rtl
        } else {
            LayoutDirection::Ltr
        }
    };
    let logical_direction = |value: &serde_json::Value| {
        if value == "rtl" {
            Direction::Rtl
        } else {
            Direction::Ltr
        }
    };
    let css = StateCell::new(css_direction(&profile["trigger"]));
    let behavior = StateCell::new(logical_direction(&profile["behavior"]));
    let style = if profile["style"] == "vega" {
        crate::style::Style::Vega
    } else {
        crate::style::Style::Nova
    };
    let theme = Theme::new(crate::theme::Mode::Light, style);
    let long = profile["long"] == true;
    let items: Vec<_> = if long {
        (0..30)
            .map(|i| (i.to_string(), format!("Option {i}")))
            .collect()
    } else {
        [("apple", "Apple"), ("banana", "Banana")]
            .into_iter()
            .map(|(value, label)| (value.to_owned(), label.to_owned()))
            .collect()
    };
    let state = SelectState::new(Some(if long { "15" } else { "apple" }.to_owned())).with_items(
        State::new(
            items
                .iter()
                .cloned()
                .map(|(v, label)| SelectItemLabel::new(v, label))
                .collect(),
        ),
    );
    let mut scene = DirectedSelect::fixture(ctx, &css, &behavior, &theme, &state);
    scene
        .trigger
        .inset_top(px(profile["top"].as_f64().unwrap_or(60.) as f32));
    let palette = theme.clone();
    let captured = Rc::new(RefCell::new(None));
    let scroll = captured.clone();
    scene
        .select
        .set_content::<DynChildren, _>(
            ctx,
            &theme,
            SelectContentProps {
                layout_direction: Some(StateCell::new(css_direction(&profile["popup"]))),
                position: Position {
                    align: Align::End,
                    ..Default::default()
                },
                ..Default::default()
            },
            move |content, _, context| {
                content.popup_mut().automation_id("direction-popup");
                scroll.replace(Some(content.scroll.clone()));
                for (value, label) in items.iter().cloned() {
                    let theme = palette.clone();
                    let context = context.clone();
                    content
                        .body_mut()
                        .handle()
                        .push_with::<SelectItem, _>(move |item, ctx| {
                            item.configure(
                                ctx,
                                &theme,
                                &context,
                                SelectItemProps::new(value, &label),
                            )
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            },
        )
        .unwrap();
    let viewport = (520., 400.);
    frames::idle(scene.as_mut(), ctx, viewport).unwrap();
    state.open.set(true);
    let mut identity = None;
    for checkpoint in profile["checkpoints"].as_array().unwrap() {
        behavior.set(logical_direction(&checkpoint["behavior"]));
        let snapshot = frames::idle(scene.as_mut(), ctx, viewport).unwrap();
        let popup = snapshot
            .unique_node_by_automation_id("direction-popup")
            .unwrap();
        let trigger = snapshot
            .unique_node_by_automation_id("direction-trigger")
            .unwrap();
        assert_eq!(*identity.get_or_insert(popup.id), popup.id);
        assert_eq!(trigger.expanded, Some(true));
        let scroll = captured.borrow();
        let scroll = scroll.as_ref().unwrap();
        assert_eq!(
            scroll.0.aligned.get().is_some(),
            checkpoint["side"] == "none"
        );
        for (key, actual) in [
            ("x", f64::from(popup.bounds.x)),
            ("y", f64::from(popup.bounds.y)),
            ("width", f64::from(popup.bounds.width)),
            ("height", f64::from(popup.bounds.height)),
            ("scroll", scroll.0.offset.get_val()),
        ] {
            let expected = checkpoint[key].as_f64().unwrap();
            assert!(
                (actual - expected).abs() < 0.6,
                "{style:?} {key}: expected {expected}, found {actual}, {checkpoint}"
            );
        }
    }
}
