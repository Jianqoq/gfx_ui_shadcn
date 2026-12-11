//! Drive the real retained popup through close-start, without sleeps or a test-only animation API.
use super::*;
use crate::data::Reading;
use crate::select::{
    Select, SelectEvents, SelectItem, SelectItemProps, SelectState, SelectTrigger,
    SelectTriggerProps, SelectValue,
};
use crate::test_frames as frames;
use gfx_ui::testing::settled_semantic_snapshot;
use std::cell::RefCell;
mod authored;
#[component(hierarchy:root {select trigger})]
struct Host {
    #[child]
    root: DynChildren,
    #[child]
    select: Select<String>,
    #[child]
    trigger: SelectTrigger<String, SelectValue>,
}

#[test]
fn configuring_popup_preserves_authored_wheel_handler() {
    gfx_ui::testing::with_build_context(|ctx| {
        let select = Select::<String>::build(ctx).unwrap();
        let state = SelectState::new(None::<String>);
        select
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let context = select.context();
        let mut popup = SelectContent::<String>::build(ctx).unwrap();
        let popup_id = popup.popup_id();
        popup.popup_mut().on_wheel(ctx, |_| Ok(()));
        for _ in 0..2 {
            popup
                .configure(
                    ctx,
                    &Theme::default(),
                    &context,
                    SelectContentProps::default(),
                )
                .unwrap();
            assert_eq!(
                gfx_ui::testing::pointer_handler_counts(ctx, popup_id).wheel,
                2
            );
        }
    });
}
#[test]
fn a_retained_normal_popup_keeps_its_placement_at_the_start_of_exit() {
    for initially_open in [false, true] {
        check_popup_open_close_and_reversal(initially_open);
    }
}

fn check_popup_open_close_and_reversal(initially_open: bool) {
    gfx_ui::testing::with_build_context(|ctx| {
        ctx.font_system
            .db_mut()
            .load_font_data(crate::theme::FONT_INTER.to_vec());
        let mut host = Host::build(ctx).unwrap();
        host.width(px(760.)).height(px(640.));
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let state = SelectState::new(Some("apple".to_owned()));
        state.open.set(initially_open);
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
            .inset_left(px(100.))
            .inset_top(px(200.));
        host.trigger
            .content_mut()
            .configure(ctx, &context, "Choose")
            .unwrap();
        let paint = Rc::new(RefCell::new(None));
        let captured = paint.clone();
        let palette = theme.clone();
        host.select
            .set_content::<DynChildren, _>(
                ctx,
                &theme,
                SelectContentProps {
                    align_item_with_trigger: false,
                    ..Default::default()
                },
                move |content, _ctx, c| {
                    captured.replace(Some((
                        content.popup_id(),
                        content.layout.matrix.clone(),
                        content.progress.clone(),
                        content.ready.clone(),
                    )));
                    let palette = palette.clone();
                    let c = c.clone();
                    content
                        .body_mut()
                        .handle()
                        .push_with::<SelectItem<String>, _>(move |item, ctx| {
                            item.configure(
                                ctx,
                                &palette,
                                &c,
                                SelectItemProps::new("apple".into(), "Apple"),
                            )
                        })
                        .map_err(anyhow::Error::from)?;
                    Ok(())
                },
            )
            .unwrap();
        state.open.set(true);
        let source = Reading::new(ctx, Rc::downgrade(&host.get_base().get_redraw_signal()));
        let viewport = (760., 640.);
        // The lazy factory and Trigger measurement can span separate frames. Inspect the
        // first ready frame, before its queued callback can clear the starting marker.
        for _ in 0..64 {
            settled_semantic_snapshot(host.as_mut(), ctx, viewport).unwrap();
            if paint
                .borrow()
                .as_ref()
                .is_some_and(|(_, _, _, ready)| ready.get_val())
            {
                break;
            }
        }
        let (popup, matrix, progress, ready) =
            paint.borrow().clone().expect("the lazy Popup committed");
        assert!(ready.get_val(), "the lazy Popup completed its first layout");
        assert!(source.contains(ctx, popup, "open"));
        assert_eq!(
            source.contains(ctx, popup, "starting-style"),
            !initially_open
        );
        assert!(!source.contains(ctx, popup, "ending-style"));
        settled_semantic_snapshot(host.as_mut(), ctx, viewport).unwrap();
        assert!(!source.contains(ctx, popup, "starting-style"));
        frames::idle(host.as_mut(), ctx, (760., 640.)).unwrap();
        let opened = matrix.get_val();
        assert_eq!(progress.get_val(), 1.);
        assert!(opened.as_coeffs()[4] > 50.);
        theme
            .motion
            .set(MotionPolicy::Animated(Duration::from_millis(100)));
        state.open.set(false);
        assert!(source.contains(ctx, popup, "closed"));
        assert!(source.contains(ctx, popup, "ending-style"));
        assert!(!source.contains(ctx, popup, "starting-style"));
        frames::idle(host.as_mut(), ctx, (760., 640.)).unwrap();
        assert_eq!(
            progress.get_val(),
            1.,
            "close-start must retain the previous visible sample"
        );
        assert_eq!(
            matrix.get_val(),
            opened,
            "exit paint must not jump to the neutral owner's origin"
        );
        state.open.set(true);
        assert!(source.contains(ctx, popup, "open"));
        assert!(source.contains(ctx, popup, "ending-style"));
        assert!(!source.contains(ctx, popup, "starting-style"));
        frames::idle(host.as_mut(), ctx, viewport).unwrap();
        assert!(!source.contains(ctx, popup, "ending-style"));
        state.open.set(false);
        assert!(source.contains(ctx, popup, "ending-style"));
        theme.motion.set(MotionPolicy::Instant);
        frames::idle(host.as_mut(), ctx, (760., 640.)).unwrap();
        assert_eq!(progress.get_val(), 0.);
        assert!(source.contains(ctx, popup, "closed"));
        assert!(!source.contains(ctx, popup, "ending-style"));
        state.open.set(true);
        settled_semantic_snapshot(host.as_mut(), ctx, viewport).unwrap();
        assert!(source.contains(ctx, popup, "starting-style"));
    });
}

mod completion;
mod direction;
mod document_scroll;
mod dynamic;
mod manual_unmount;
mod offsets;
mod source_parts;

#[test]
fn a_truly_empty_popup_finishes_layout_and_does_not_reinitialize_on_refill() {
    gfx_ui::testing::with_build_context(|ctx| {
        ctx.font_system
            .db_mut()
            .load_font_data(crate::theme::FONT_INTER.to_vec());
        let mut host = Host::build(ctx).unwrap();
        host.width(px(760.)).height(px(360.));
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let state = SelectState::new(None::<String>);
        host.select
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let context = host.select.context();
        host.trigger
            .configure(ctx, &theme, &context, SelectTriggerProps::default())
            .unwrap();
        host.trigger.width(px(220.));
        host.trigger
            .content_mut()
            .configure(ctx, &context, "Choose")
            .unwrap();
        let captured = Rc::new(RefCell::new(None));
        let output = captured.clone();
        host.select
            .set_content::<DynChildren, _>(
                ctx,
                &theme,
                SelectContentProps::default(),
                move |content, _, _| {
                    output.replace(Some((content.ready.clone(), content.body_mut().handle())));
                    Ok(())
                },
            )
            .unwrap();
        state.open.set(true);
        frames::idle(host.as_mut(), ctx, (760., 360.)).unwrap();
        let (ready, rows) = captured.borrow().clone().unwrap();
        assert!(
            ready.get_val(),
            "an empty popup is a completed zero-height layout, not pending measurement"
        );
        let palette = theme.clone();
        let owner = context.clone();
        rows.push_with::<SelectItem<String>, _>(move |item, ctx| {
            item.configure(
                ctx,
                &palette,
                &owner,
                SelectItemProps::new("apple".into(), "Apple"),
            )
        })
        .unwrap();
        frames::idle(host.as_mut(), ctx, (760., 360.)).unwrap();
        assert_eq!(
            context.model().unwrap().active().get_val(),
            None,
            "later population must not replay initial list navigation"
        );
    });
}
