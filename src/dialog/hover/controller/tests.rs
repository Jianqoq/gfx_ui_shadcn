use super::*;
use crate::anchored::AnchorRect;
use crate::dialog::{DialogModal, model::Trigger};
use gfx_ui::interaction::component_event::ActivationSource;
fn model() -> (Model<()>, ElementId) {
    let model = Model::default();
    model.0.kind.set(PopupKind::Popover);
    model.state().modal.set(DialogModal::NonModal);
    let id = ElementId::new(1);
    model.0.triggers.borrow_mut().insert(
        id,
        Trigger {
            lease: 1,
            payload: None,
            disabled: StateCell::new(false),
            expanded: StateCell::new(false),
            anchor_clipped: None,
            inline_lines: None,
            geometry: Some(StateCell::new(Some(AnchorRect {
                x: 100.0,
                y: 80.0,
                width: 80.0,
                height: 30.0,
            }))),
            hover: Some(StateCell::new(PopoverHoverOptions {
                enabled: true,
                ..Default::default()
            })),
        },
    );
    (model, id)
}
#[test]
fn a_failed_timer_arm_does_not_leave_a_phantom_hover_reservation() {
    let (model, id) = model();
    assert!(
        model
            .arm_hover(TaskKind::Open, id, Duration::from_millis(20))
            .is_err()
    );
    assert!(model.0.hover.borrow().pending.is_none());
}
#[test]
fn an_early_hover_click_sticks_and_a_patient_click_closes() {
    let (model, id) = model();
    model
        .request(true, DialogChangeReason::TriggerHover, Some(id), None, None)
        .unwrap();
    assert!(model.is_hover_open());
    model
        .trigger(id, ActivationSource::Programmatic, None)
        .unwrap();
    assert!(model.state().open.get_val());
    assert!(!model.is_hover_open());
    model
        .request(false, DialogChangeReason::ClosePress, None, None, None)
        .unwrap();
    model
        .request(true, DialogChangeReason::TriggerHover, Some(id), None, None)
        .unwrap();
    model.0.hover.borrow_mut().patient = Instant::now().checked_sub(Duration::from_millis(600));
    model
        .trigger(id, ActivationSource::Programmatic, None)
        .unwrap();
    assert!(!model.state().open.get_val());
}
#[test]
fn modal_hover_is_passive_until_a_press_takes_over_the_same_popup() {
    let (model, id) = model();
    model.state().modal.set(DialogModal::Modal);
    model
        .request(true, DialogChangeReason::TriggerHover, Some(id), None, None)
        .unwrap();
    assert!(!model.requires_document_scroll_lock());
    assert!(!model.live_scope_options().block_background_pointer);
    model
        .request(true, DialogChangeReason::TriggerPress, Some(id), None, None)
        .unwrap();
    assert!(model.requires_document_scroll_lock());
    assert!(model.live_scope_options().block_background_pointer);
}

#[test]
fn removing_a_hover_trigger_cancels_its_deadline_and_pointer_observation_immediately() {
    use crate::{
        button::{Button, ButtonProps},
        dialog::Dialog,
        popover::{PopoverTrigger, PopoverTriggerProps},
        theme::Theme,
    };
    use gfx_ui::{build::Widget, testing::with_build_context};
    with_build_context(|ctx| {
        let root = Dialog::<()>::build(ctx).unwrap();
        let context = root.context();
        let model = context.model().unwrap();
        model.0.kind.set(PopupKind::Popover);
        model.init_hover(ctx, root.id()).unwrap();
        let mut trigger = PopoverTrigger::<Button>::build(ctx).unwrap();
        trigger
            .configure(
                ctx,
                &Theme::default(),
                &context,
                PopoverTriggerProps {
                    hover: PopoverHoverOptions {
                        enabled: true,
                        ..Default::default()
                    },
                    ..PopoverTriggerProps::new(ButtonProps {
                        label: "Hover",
                        ..Default::default()
                    })
                },
                Default::default(),
            )
            .unwrap();
        let id = trigger.id();
        let geometry = model
            .0
            .triggers
            .borrow()
            .get(&id)
            .unwrap()
            .geometry
            .clone()
            .unwrap();
        geometry.set(Some(AnchorRect {
            x: 100.0,
            y: 80.0,
            width: 80.0,
            height: 30.0,
        }));
        model.0.hover.borrow_mut().over_trigger = Some(id);
        model
            .arm_hover(TaskKind::Open, id, Duration::from_secs(60))
            .unwrap();
        let observer = model.0.hover.borrow().observer.clone().unwrap();
        assert!(observer.is_enabled());
        assert!(model.0.hover.borrow().pending.is_some());
        trigger.drop_widget(ctx).unwrap();
        assert!(
            model.0.hover.borrow().pending.is_none(),
            "removed trigger retained a deferred open"
        );
        assert!(
            !observer.is_enabled(),
            "removed trigger retained pointer observation"
        );
        assert_eq!(model.0.hover.borrow().over_trigger, None);
    });
}

#[test]
fn disabling_or_hiding_a_live_trigger_cancels_its_pending_open_without_reopening() {
    use crate::{
        button::{Button, ButtonProps},
        dialog::Dialog,
        popover::{PopoverTrigger, PopoverTriggerProps},
        theme::Theme,
    };
    use gfx_ui::{build::Widget, testing::with_build_context};
    with_build_context(|ctx| {
        let mut root = Dialog::<()>::build(ctx).unwrap();
        let context = root.context();
        let model = context.model().unwrap();
        model.0.kind.set(PopupKind::Popover);
        model.init_hover(ctx, root.id()).unwrap();
        let disabled = StateCell::new(false);
        let options = StateCell::new(PopoverHoverOptions {
            enabled: true,
            ..Default::default()
        });
        let mut trigger = PopoverTrigger::<Button>::build(ctx).unwrap();
        trigger
            .configure(
                ctx,
                &Theme::default(),
                &context,
                PopoverTriggerProps {
                    hover_source: Some(&options),
                    ..PopoverTriggerProps::new(ButtonProps {
                        label: "Hover",
                        disabled: Some(&disabled),
                        ..Default::default()
                    })
                },
                Default::default(),
            )
            .unwrap();
        let id = trigger.id();
        let geometry = model
            .0
            .triggers
            .borrow()
            .get(&id)
            .unwrap()
            .geometry
            .clone()
            .unwrap();
        let bounds = AnchorRect {
            x: 100.0,
            y: 80.0,
            width: 80.0,
            height: 30.0,
        };
        for operation in ["disable", "hide", "policy"] {
            disabled.set(false);
            options.set(PopoverHoverOptions {
                enabled: true,
                ..Default::default()
            });
            geometry.set(Some(bounds));
            model.0.hover.borrow_mut().over_trigger = Some(id);
            model
                .arm_hover(TaskKind::Open, id, Duration::from_secs(60))
                .unwrap();
            let observer = model.0.hover.borrow().observer.clone().unwrap();
            assert!(observer.is_enabled());
            match operation {
                "disable" => disabled.set(true),
                "hide" => geometry.set(None),
                _ => options.set(PopoverHoverOptions::default()),
            }
            assert!(
                model.0.hover.borrow().pending.is_none(),
                "{operation} retained a pending open"
            );
            assert!(
                !observer.is_enabled(),
                "{operation} retained pointer observation"
            );
            model.fire_hover().unwrap();
            assert!(!model.state().open.get_val());
        }
        let timer = model.0.hover.borrow().timer.clone().unwrap();
        let observer = model.0.hover.borrow().observer.clone().unwrap();
        root.drop_widget(ctx).unwrap();
        assert!(!timer.is_alive());
        assert!(!timer.request_after(Duration::ZERO));
        assert!(!observer.is_alive());
        assert!(context.open(None).is_err());
    });
}

#[test]
fn a_passive_reference_close_deadline_remains_observable_when_opening_was_controlled_or_canceled() {
    use crate::dialog::DialogEvents;
    use std::{cell::RefCell, rc::Rc};
    for kind in [PopupKind::Tooltip, PopupKind::HoverCard] {
        let (model, id) = model();
        model.0.kind.set(kind);
        let events = Rc::new(RefCell::new(Vec::new()));
        let out = events.clone();
        model.0.events.replace(DialogEvents::new(move |open, e| {
            out.borrow_mut().push((open, e.reason));
            Ok(())
        }));
        model.0.hover.borrow_mut().pending = Some(Task {
            kind: TaskKind::Close,
            id,
            lease: 1,
        });
        model.fire_hover().unwrap();
        model.fire_hover().unwrap();
        assert_eq!(
            &*events.borrow(),
            &[(false, DialogChangeReason::TriggerHover)],
            "the source delay does not require an accepted open"
        );
    }
}
