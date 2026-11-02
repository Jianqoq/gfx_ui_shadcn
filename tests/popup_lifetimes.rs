use gfx_ui_shadcn::{
    dialog::{Dialog, DialogEvents, DialogProps, DialogState},
    gfx_ui::{build::Widget, elements::DynChildren, testing::with_build_context},
    popover::Popover,
    theme::Theme,
};
use std::rc::Rc;
#[test]
fn retained_popup_roots_cannot_keep_destroyed_window_contexts_alive() {
    let (dialog, popover) = with_build_context(|ctx| {
        (
            Dialog::<()>::build(ctx).unwrap(),
            Popover::<()>::build(ctx).unwrap(),
        )
    });
    assert!(
        dialog.context().state().is_err(),
        "retained Dialog root still owns a destroyed window"
    );
    assert!(
        popover.context().state().is_err(),
        "retained anchored root still owns a destroyed window"
    );
}
#[test]
fn window_destruction_releases_an_unopened_popup_factory_even_with_a_retained_root() {
    let token = Rc::new(());
    let weak = Rc::downgrade(&token);
    let root = with_build_context(move |ctx| {
        let mut root = Dialog::<()>::build(ctx).unwrap();
        root.configure::<DynChildren, _>(
            ctx,
            &Theme::default(),
            &DialogState::default(),
            DialogProps::default(),
            DialogEvents::default(),
            move |_, _, _| {
                let _ = Rc::strong_count(&token);
                Ok(())
            },
        )
        .unwrap();
        root
    });
    assert!(
        weak.upgrade().is_none(),
        "the retired native popup kept application factory captures"
    );
    assert!(root.context().state().is_err());
}
