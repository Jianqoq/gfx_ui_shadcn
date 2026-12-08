use super::*;
use gfx_ui::testing::{settled_semantic_snapshot, with_build_context};
use std::time::Duration;

#[test]
fn keyboard_focus_does_not_restart_the_items_inflight_hover_color() {
    with_build_context(|ctx| {
        let mut item = Item::build(ctx).unwrap();
        item.configure(
            ctx,
            &Theme::default(),
            ItemProps {
                render: ItemRender::Anchor {
                    href: Some("#notes"),
                },
                variant: ItemVariant::Outline,
                ..Default::default()
            },
            ItemEvents {
                on_navigate: Some(Rc::new(|_, _| Ok(()))),
            },
        )
        .unwrap();
        settled_semantic_snapshot(item.as_mut(), ctx, (260., 110.)).unwrap();
        let id = item.id();
        item.control.state.set(crate::style::Interaction {
            hovered: true,
            ..Default::default()
        });
        ctx.motion_manager.update_animations().unwrap();
        let tracks = ctx.motion_manager.get_component_animations(&id);
        let hover = tracks
            .into_iter()
            .find(|&track| {
                ctx.motion_manager.get(track).unwrap().duration == Duration::from_millis(100)
            })
            .unwrap();
        ctx.motion_manager.pause_animation(hover);
        ctx.motion_manager
            .get_mut(hover)
            .unwrap()
            .seek(Duration::from_millis(50));
        ctx.motion_manager.update_animations().unwrap();
        let half = ctx.motion_manager.get(hover).unwrap().progress();
        assert!(half > 0.0 && half < 1.0);

        item.control.focus_changed(true);
        ctx.motion_manager.update_animations().unwrap();
        assert_eq!(ctx.motion_manager.get(hover).unwrap().progress(), half);
        assert!(
            ctx.motion_manager
                .get_component_animations(&id)
                .into_iter()
                .any(|track| {
                    track != hover
                        && ctx.motion_manager.get(track).unwrap().duration
                            == Duration::from_millis(100)
                }),
            "focus starts its own border track"
        );
    });
}
