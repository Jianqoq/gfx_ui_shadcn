use super::*;
use crate::select::{Position, PositionOffsets};
use std::cell::Cell;

#[test]
fn select_offsets_update_the_retained_popup_and_recover_from_invalid_geometry() {
    gfx_ui::testing::with_build_context(|ctx| {
        let viewport = (540., 360.);
        ctx.font_system
            .db_mut()
            .load_font_data(crate::theme::FONT_INTER.to_vec());
        let mut host = Host::build(ctx).unwrap();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let state = SelectState::new(Some("apple".to_owned()));
        state.modal.set(false);
        host.select
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let owner = host.select.context();
        host.trigger
            .configure(ctx, &theme, &owner, SelectTriggerProps::default())
            .unwrap();
        host.trigger
            .position(absolute())
            .inset_left(px(100.))
            .inset_top(px(160.))
            .width(px(220.))
            .automation_id("offset-trigger");
        host.trigger
            .content_mut()
            .configure(ctx, &owner, "Choose")
            .unwrap();
        let captured = Rc::new(RefCell::new(None));
        let controls = captured.clone();
        let palette = theme.clone();
        let calls = Rc::new(Cell::new(0));
        let initial_calls = calls.clone();
        host.select
            .set_content::<DynChildren, _>(
                ctx,
                &theme,
                SelectContentProps {
                    position: Position {
                        align_offset: 7.,
                        ..Position::default()
                    },
                    align_item_with_trigger: false,
                    ..Default::default()
                },
                move |content, _, owner| {
                    let offsets = content.position_offsets();
                    let counter = initial_calls.clone();
                    offsets.set(PositionOffsets::default().with_side(move |candidate| {
                        counter.set(counter.get() + 1);
                        candidate.anchor.height / 2.
                    }));
                    controls.replace(Some((
                        offsets,
                        content.layout.matrix.clone(),
                        content.get_base().get_redraw_signal(),
                    )));
                    content.popup_mut().automation_id("offset-popup");
                    let palette = palette.clone();
                    let owner = owner.clone();
                    content
                        .body_mut()
                        .handle()
                        .push_with::<SelectItem<String>, _>(move |item, ctx| {
                            item.configure(
                                ctx,
                                &palette,
                                &owner,
                                SelectItemProps::new("apple".into(), "Apple"),
                            )
                        })
                        .map_err(anyhow::Error::from)?;
                    Ok(())
                },
            )
            .unwrap();
        owner.model().unwrap().force_mount();
        frames::idle(host.as_mut(), ctx, viewport).unwrap();
        let (offsets, matrix, redraw) = captured.take().unwrap();
        assert_eq!(
            calls.get(),
            0,
            "retained closed Popup must not evaluate callbacks"
        );

        state.open.set(true);
        let initial = frames::idle(host.as_mut(), ctx, viewport).unwrap();
        let trigger = initial
            .unique_node_by_automation_id("offset-trigger")
            .unwrap()
            .bounds;
        let popup = initial
            .unique_node_by_automation_id("offset-popup")
            .unwrap();
        let id = popup.id;
        assert_eq!(popup.bounds.x, trigger.x + 7.);
        assert_eq!(popup.bounds.y, trigger.y + trigger.height * 1.5);
        let seen = calls.get();
        assert!(seen > 0);
        frames::idle(host.as_mut(), ctx, viewport).unwrap();
        assert_eq!(
            calls.get(),
            seen,
            "unchanged geometry must not reevaluate authored offsets"
        );

        redraw.set(false);
        offsets.set(
            PositionOffsets::default().with_align(|candidate| candidate.positioner.width / 10.),
        );
        assert!(redraw.get(), "publishing offsets must request a frame");
        let updated = frames::idle(host.as_mut(), ctx, viewport).unwrap();
        let popup = updated
            .unique_node_by_automation_id("offset-popup")
            .unwrap();
        assert_eq!(popup.id, id);
        assert_eq!(popup.bounds.x, trigger.x + 22.);
        assert_eq!(popup.bounds.y, trigger.y + trigger.height + 4.);
        assert_eq!(calls.get(), seen, "replaced callback must not run again");

        let accepted = matrix.get_val();
        offsets.set(PositionOffsets::default().with_side(|_| f64::INFINITY));
        let error = frames::idle(host.as_mut(), ctx, viewport).unwrap_err();
        assert!(error.to_string().contains("invalid anchored geometry"));
        assert_eq!(
            matrix.get_val(),
            accepted,
            "invalid geometry must not replace placement"
        );

        offsets.set(PositionOffsets::default());
        let restored = frames::idle(host.as_mut(), ctx, viewport).unwrap();
        let popup = restored
            .unique_node_by_automation_id("offset-popup")
            .unwrap();
        assert_eq!(popup.id, id);
        assert_eq!(popup.bounds.x, trigger.x + 7.);
        assert_eq!(popup.bounds.y, trigger.y + trigger.height + 4.);

        // A callback can close the Popup while layout considers an updated position.
        let side = owner.model().unwrap().view().popup_side;
        let published_after_close = Rc::new(Cell::new(false));
        let published = published_after_close.clone();
        let open = state.open.clone();
        let _observe = side.watch(move |side| {
            if side.is_some() && !open.get_val() {
                published.set(true);
            }
        });
        let open = state.open.clone();
        offsets.set(PositionOffsets::default().with_side(move |_| {
            open.set_if_changed(false);
            4.
        }));
        host.trigger.inset_top(px(324.));
        frames::idle(host.as_mut(), ctx, viewport).unwrap();
        assert!(!state.open.get_val());
        assert_eq!(side.get_val(), None);
        assert!(!published_after_close.get());
    });
}
