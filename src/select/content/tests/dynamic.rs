//! A popup's total height is not a revision of its individual rows.
use super::*;
use gfx_ui::{
    elements::{DynChildId, DynChildrenHandle},
    ids::ElementId,
    lib::taffy::Dimension,
    var::StateCell,
};

fn with_menu(
    aligned: bool,
    check: impl FnOnce(
        &mut Host,
        &mut BuildContext,
        &Scroll,
        &DynChildrenHandle,
        &[DynChildId],
        &[StateCell<Dimension>],
    ),
) {
    gfx_ui::testing::with_build_context(|ctx| {
        ctx.font_system
            .db_mut()
            .load_font_data(crate::theme::FONT_INTER.to_vec());
        let mut host = Host::build(ctx).unwrap();
        host.width(px(760.)).height(px(360.));
        let theme = Theme::default();
        theme.motion.set(VisualTransition::Instant);
        let state = SelectState::new(Some("0".to_owned()));
        host.select
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let context = host.select.context();
        host.trigger
            .configure(ctx, &theme, &context, SelectTriggerProps::default())
            .unwrap();
        host.trigger
            .width(px(220.))
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(48.));
        host.trigger
            .content_mut()
            .configure(ctx, &context, "Choose")
            .unwrap();
        let heights: Vec<_> = (0..30)
            .map(|i| StateCell::new(Dimension::length(if i == 1 { 56. } else { 28. })))
            .collect();
        let row_heights = heights.clone();
        let captured = Rc::new(RefCell::new(None));
        let output = captured.clone();
        let palette = theme.clone();
        host.select
            .set_content::<DynChildren, _>(
                ctx,
                &theme,
                SelectContentProps {
                    align_item_with_trigger: aligned,
                    ..Default::default()
                },
                move |content, _ctx, context| {
                    let handle = content.body_mut().handle();
                    let mut keys = Vec::new();
                    for (index, height) in row_heights.iter().cloned().enumerate() {
                        let context = context.clone();
                        let theme = palette.clone();
                        keys.push(
                            handle
                                .push_with::<SelectItem<String>, _>(move |item, ctx| {
                                    let label = format!("Option {index}");
                                    item.configure(
                                        ctx,
                                        &theme,
                                        &context,
                                        SelectItemProps::new(index.to_string(), &label),
                                    )?;
                                    item.height(&height);
                                    Ok(())
                                })
                                .map_err(anyhow::Error::from)?
                                .0,
                        );
                    }
                    output.replace(Some((content.scroll.clone(), handle, keys)));
                    Ok(())
                },
            )
            .unwrap();
        state.open.set(true);
        frames::idle(host.as_mut(), ctx, (760., 360.)).unwrap();
        let (scroll, handle, keys) = captured.borrow_mut().take().unwrap();
        check(host.as_mut(), ctx, &scroll, &handle, &keys, &heights);
    });
}

#[test]
fn redistributing_heights_with_the_same_total_updates_rows_and_keyboard_reveal() {
    for aligned in [false, true] {
        with_menu(aligned, |host, ctx, scroll, _, _, heights| {
            let content = scroll.0.content.get();
            let before = scroll.0.rows.borrow().clone();
            assert_eq!((before[0].height, before[1].height), (28., 56.));
            heights[0].set(Dimension::length(56.));
            heights[1].set(Dimension::length(28.));
            frames::idle(host, ctx, (760., 360.)).unwrap();
            let rows = scroll.0.rows.borrow().clone();
            assert_eq!(scroll.0.content.get(), content);
            assert_eq!((rows[0].height, rows[1].height), (56., 28.));
            assert_eq!(rows[1].top, before[1].top + 28.);
            scroll.move_by(10000.).unwrap();
            scroll.reveal(rows[1].id).unwrap();
            assert_eq!(scroll.0.offset.get_val(), rows[1].top.min(scroll.range()));
        });
    }
}

#[test]
fn reordering_without_changing_total_height_refreshes_stable_row_identity_and_offsets() {
    for aligned in [false, true] {
        with_menu(aligned, |host, ctx, scroll, handle, keys, _| {
            let content = scroll.0.content.get();
            let before: Vec<ElementId> = scroll.0.rows.borrow().iter().map(|r| r.id).collect();
            handle.move_child(keys[0], keys.len() - 1).unwrap();
            frames::idle(host, ctx, (760., 360.)).unwrap();
            let rows = scroll.0.rows.borrow().clone();
            assert_eq!(scroll.0.content.get(), content);
            let expected: Vec<_> = before[1..].iter().chain(&before[..1]).copied().collect();
            assert_eq!(rows.iter().map(|r| r.id).collect::<Vec<_>>(), expected);
            assert_eq!(rows.last().unwrap().top, rows[0].top + content - 28.);
        });
    }
}

#[test]
fn a_membership_count_change_releases_height_without_realigning_selected_text() {
    with_menu(true, |host, ctx, scroll, handle, keys, _| {
        let before = scroll.0.aligned.get().unwrap();
        handle.remove(keys[10]).unwrap();
        frames::idle(host, ctx, (760., 360.)).unwrap();
        let after = scroll.0.aligned.get().unwrap();
        let expected_height = scroll.0.content.get().min(scroll.0.max_height.get());
        assert_eq!(after.height, expected_height);
        assert_eq!(after.edge, before.edge);
        assert!(scroll.0.auto_height.get());
        assert!(!scroll.0.up.get_val() && !scroll.0.down.get_val());
        if before.edge == crate::select::position::Edge::Bottom {
            assert_eq!(after.y + after.height, before.y + before.height);
        } else {
            assert_eq!(after.y, before.y);
        }
    });
}
