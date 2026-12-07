use super::*;
use gfx_ui::{
    build::Widget,
    elements::{ScrollBarX, ScrollBarY, ScrollHorizontal},
    testing::with_build_context,
};

fn horizontal(run: impl FnOnce(&Rc<Axis<ScrollHorizontal>>, &mut ScrollBarX, &mut BuildContext)) {
    with_build_context(|ctx| {
        let mut bar = ScrollBarX::build(ctx).unwrap();
        let axis = Axis::new(bar.controller());
        run(&axis, &mut bar, ctx);
    });
}

fn set(axis: &Axis<ScrollHorizontal>, bar: &mut ScrollBarX, client: f32, document: f32, rtl: bool) {
    axis.metrics(bar, (client, 0.0), (document, 0.0), (client, 15.0), rtl)
        .unwrap();
}

#[test]
fn overflow_clamps_consumption_and_restores_zero_when_content_fits() {
    horizontal(|axis, bar, _| {
        set(axis, bar, 100.0, 250.0, false);
        assert_eq!(axis.move_by(80.0).unwrap(), 80.0);
        assert_eq!(axis.move_by(100.0).unwrap(), 70.0);
        assert_eq!(axis.move_by(1.0).unwrap(), 0.0);
        assert!(axis.move_by(f32::NAN).is_err());
        assert_eq!(axis.offset(), 150.0);
        set(axis, bar, 300.0, 250.0, false);
        assert_eq!(axis.offset(), 0.0);
    });
}

#[test]
fn rtl_scroll_keeps_physical_consumption_and_reclamps_on_direction_change() {
    horizontal(|axis, bar, _| {
        set(axis, bar, 100.0, 250.0, true);
        assert_eq!(bar.controller().logical_offset(), 150.0);
        assert_eq!(axis.move_by(80.0).unwrap(), 0.0);
        assert_eq!(axis.move_by(-80.0).unwrap(), -80.0);
        assert_eq!(bar.controller().logical_offset(), 70.0);
        assert_eq!(axis.position().get_val(), -80.0);
        assert_eq!(axis.move_by(-100.0).unwrap(), -70.0);
        assert_eq!(axis.move_by(-1.0).unwrap(), 0.0);
        assert!(axis.move_by(f32::INFINITY).is_err());
        set(axis, bar, 200.0, 250.0, true);
        assert_eq!(axis.offset(), -50.0);
        set(axis, bar, 200.0, 250.0, false);
        assert_eq!(axis.position().get_val(), 0.0);
        assert_eq!(axis.move_by(10.0).unwrap(), 10.0);
    });
}

#[test]
fn wholly_hidden_focus_centers_while_existing_visible_ink_keeps_its_offset() {
    horizontal(|axis, bar, _| {
        set(axis, bar, 180.0, 800.0, false);
        assert_eq!(axis.reveal(390.0, 450.0, 180.0).unwrap(), 330.0);
        assert_eq!(axis.offset(), 330.0);
        axis.move_by(100.0).unwrap();
        assert_eq!(axis.reveal(390.0, 450.0, 180.0).unwrap(), 0.0);
        assert_eq!(axis.offset(), 430.0);
        assert_eq!(axis.reveal(740.0, 790.0, 180.0).unwrap(), 190.0);
        assert_eq!(axis.offset(), 620.0);
        set(axis, bar, 180.0, 800.0, true);
        assert_eq!(axis.reveal(-270.0, -210.0, 180.0).unwrap(), -330.0);
        assert_eq!(axis.offset(), -330.0);
    });
}

#[test]
fn repeated_arrows_accumulate_the_pending_destination_and_chain_at_the_edge() {
    horizontal(|axis, bar, ctx| {
        let owner = bar.id();
        set(axis, bar, 180.0, 250.0, false);
        assert!(axis.key_step(ctx, owner, KeyStep::Delta(40.0)).unwrap());
        assert_eq!(axis.keyboard.borrow().as_ref().unwrap().0, 40.0);
        assert!(axis.key_step(ctx, owner, KeyStep::Delta(40.0)).unwrap());
        assert_eq!(axis.keyboard.borrow().as_ref().unwrap().0, 70.0);
        assert!(!axis.key_step(ctx, owner, KeyStep::End).unwrap());
        axis.move_by(10.0).unwrap();
        assert!(axis.keyboard.borrow().is_none());
        assert_eq!(axis.offset(), 10.0);
    });
}

#[test]
fn vertical_scroll_uses_the_client_height_for_pages_and_reclamps_on_resize() {
    with_build_context(|ctx| {
        let mut bar = ScrollBarY::build(ctx).unwrap();
        let axis = Axis::new(bar.controller());
        axis.metrics(&mut bar, (165.0, 50.0), (180.0, 200.0), (15.0, 50.0), false)
            .unwrap();
        assert_eq!(axis.page_step(), 43.0);
        assert!(axis.key_step(ctx, bar.id(), KeyStep::End).unwrap());
        assert_eq!(axis.keyboard.borrow().as_ref().unwrap().0, 150.0);
        axis.move_by(100.0).unwrap();
        assert_eq!(axis.position().get_val(), 100.0);
        axis.metrics(
            &mut bar,
            (180.0, 180.0),
            (180.0, 200.0),
            (15.0, 180.0),
            false,
        )
        .unwrap();
        assert_eq!(axis.position().get_val(), 20.0);
        assert!(axis.key_step(ctx, bar.id(), KeyStep::Start).unwrap());
        assert_eq!(axis.keyboard.borrow().as_ref().unwrap().0, 0.0);
    });
}
