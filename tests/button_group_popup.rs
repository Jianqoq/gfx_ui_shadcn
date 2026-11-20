#[path = "../examples/support/button_group_popup_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    button_group::{ButtonGroupState, Orientation},
    gfx_ui::{
        build::Widget,
        lib::taffy::LengthPercentage,
        motion::MotionPolicy,
        semantics::{SemanticPopup, SemanticRole},
        testing::with_build_context,
        var::StateCell,
    },
    popover::PopoverStatus,
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
use serde_json::Value;

#[test]
fn popup_triggers_share_the_actual_group_border_and_keep_button_semantics() {
    let reference: Value =
        serde_json::from_str(include_str!("fixtures/button-group-popup-browser.json")).unwrap();
    for profile in reference["profiles"].as_array().unwrap() {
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
            theme.motion.set(MotionPolicy::Instant);
            let state = ButtonGroupState {
                orientation: StateCell::new(if profile["orientation"] == "vertical" {
                    Orientation::Vertical
                } else {
                    Orientation::Horizontal
                }),
            };
            let mut scene = fixture::Scene::build(ctx).unwrap();
            scene.configure(ctx, &theme, &state).unwrap();
            let snap = frames::idle(scene.as_mut(), ctx, (520., 480.)).unwrap();
            let groups = [
                &scene.popover_group,
                &scene.menu_group,
                &scene.bare_group,
                &scene.disabled_group,
            ];
            for (group, source) in groups
                .into_iter()
                .zip(profile["groups"].as_array().unwrap())
            {
                let [content]: [_; 1] = ctx.tree.children(group.id()).unwrap().try_into().unwrap();
                let slots = ctx.tree.children(content).unwrap();
                let members = source["members"].as_array().unwrap();
                assert_eq!(slots.len(), members.len());
                for (slot, member) in slots.into_iter().zip(members) {
                    let label = member["name"].as_str().unwrap();
                    let id = format!("{}-{label}", source["name"].as_str().unwrap());
                    let node = snap.unique_node_by_automation_id(&id).unwrap();
                    assert_eq!(node.role, SemanticRole::Button);
                    assert_eq!(node.disabled, label == "Locked");
                    let has_popup = match member["hasPopup"].as_str() {
                        Some("menu") => Some(SemanticPopup::Menu),
                        Some("dialog") => Some(SemanticPopup::Dialog),
                        None => None,
                        Some(value) => panic!("unexpected popup role {value}"),
                    };
                    assert_eq!(node.has_popup, has_popup, "{id}");
                    let expanded = member["expanded"]
                        .as_str()
                        .map(|value| value.parse().unwrap());
                    assert_eq!(node.expanded, expanded, "{id}");
                    let surface = if label == "Bare" {
                        slot
                    } else {
                        ctx.tree.children(slot).unwrap()[0]
                    };
                    let borders = ctx.tree.taffy_style(surface).unwrap().border;
                    for (edge, width) in [borders.top, borders.right, borders.bottom, borders.left]
                        .into_iter()
                        .enumerate()
                    {
                        assert_eq!(
                            width,
                            LengthPercentage::length(
                                member["outline"][4 + edge].as_f64().unwrap() as f32
                            ),
                            "{id} {edge}"
                        );
                    }
                }
            }
        });
    }
}

#[test]
fn reordering_an_open_trigger_keeps_its_identity_and_moves_the_existing_popup() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let state = ButtonGroupState::default();
        let mut scene = fixture::Scene::build(ctx).unwrap();
        let details = scene.configure(ctx, &theme, &state).unwrap();
        let size = (520., 480.);
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        let [children]: [_; 1] = ctx
            .tree
            .children(scene.popover_group.id())
            .unwrap()
            .try_into()
            .unwrap();
        let slots = ctx.tree.children(children).unwrap();
        assert!(scene.details.context().open(Some(slots[1])).unwrap());
        let before = frames::idle(scene.as_mut(), ctx, size).unwrap();
        // The semantic harness lays out mounted content before native mount events.
        // Check movement at that fixed presentation phase. The real-window scenario
        // checks the actual settled geometry and four-pixel anchor gap.
        assert_eq!(scene.details.context().status(), PopoverStatus::Mounting);
        let handle = scene.popover_group.handle();
        handle.move_child(details, 0).unwrap();
        let reordered = frames::idle(scene.as_mut(), ctx, size).unwrap();
        state.orientation.set(Orientation::Vertical);
        let vertical = frames::idle(scene.as_mut(), ctx, size).unwrap();
        let trigger = before
            .unique_node_by_automation_id("popover-Details")
            .unwrap();
        let popup = before
            .unique_node_by_automation_id("details-popup")
            .unwrap();
        let offset = [
            popup.bounds.x - trigger.bounds.x,
            popup.bounds.y - trigger.bounds.y - trigger.bounds.height,
        ];
        for (phase, snap) in [("reordered", &reordered), ("vertical", &vertical)] {
            let current = snap
                .unique_node_by_automation_id("popover-Details")
                .unwrap();
            let panel = snap.unique_node_by_automation_id("details-popup").unwrap();
            assert_eq!(current.id, trigger.id);
            assert_eq!(panel.id, popup.id);
            let current_offset = [
                panel.bounds.x - current.bounds.x,
                panel.bounds.y - current.bounds.y - current.bounds.height,
            ];
            assert!(
                current_offset
                    .into_iter()
                    .zip(offset)
                    .all(|(a, b)| (a - b).abs() <= 0.52),
                "{phase}: trigger {:?}, panel {:?}, offset {offset:?}",
                current.bounds,
                panel.bounds
            );
        }
        let moved = reordered
            .unique_node_by_automation_id("details-popup")
            .unwrap();
        assert!((popup.bounds.x - moved.bounds.x).abs() > 50.);
    });
}
