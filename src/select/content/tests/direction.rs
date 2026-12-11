use super::*;
use crate::{
    anchored::{Align, Position},
    direction::{Direction, DirectionProvider},
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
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

#[test]
fn native_trigger_and_portaled_placement_read_independent_css_directions() {
    with_build_context(|ctx| {
        ctx.font_system
            .db_mut()
            .load_font_data(crate::theme::FONT_INTER.to_vec());
        let mut scene = DirectedSelect::build(ctx).unwrap();
        let layout = StateCell::new(LayoutDirection::Ltr);
        let portal = StateCell::new(LayoutDirection::Ltr);
        let behavior = StateCell::new(Direction::Ltr);
        scene.behavior.configure(ctx, Some(&behavior)).unwrap();
        scene.authored.configure(ctx, &layout).unwrap();
        scene.authored.root.width(px(520.)).height(px(400.));
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let state = SelectState::new(Some("apple".to_owned()));
        scene
            .select
            .configure(ctx, &state, Default::default())
            .unwrap();
        let owner = scene.select.context();
        scene
            .trigger
            .configure(ctx, &theme, &owner, Default::default())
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
