use super::*;
use crate::{
    alert_dialog::{AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogCancelProps},
    data::{Attributes, Reading},
    dialog::{Dialog, DialogContent, DialogTrigger},
    drawer::{Drawer, DrawerClose, DrawerTrigger},
    dropdown_menu::{DropdownMenu, DropdownMenuTrigger},
    popover::{Popover, PopoverTrigger, PopoverTriggerProps},
    sheet::{Sheet, SheetContent},
};
use gfx_ui::var::State;
use serde_json::Value;

fn oracle() -> Value {
    serde_json::from_str(include_str!(
        "../../../../tests/fixtures/popup-action-attributes-browser.json"
    ))
    .unwrap()
}

fn check(ctx: &mut BuildContext, action: &impl Widget, expected: &Value) {
    let reading = Reading::new(ctx, Rc::downgrade(&action.get_base().get_redraw_signal()));
    assert!(expected.is_object());
    for key in ["slot", "popup-open", "disabled", "pressed"] {
        assert_eq!(
            reading.value(ctx, action.id(), key).as_deref(),
            expected[key].as_str(),
            "data-{key}, expected {expected}"
        );
    }
}

#[test]
fn naming_an_unconfigured_action_does_not_start_a_sheet_or_change_modal_policy() {
    with_build_context(|ctx| {
        let sheet = Sheet::<()>::build(ctx).unwrap();
        let alert = AlertDialog::<()>::build(ctx).unwrap();
        let reports = &oracle()["reports"];
        for (family, context) in [("sheet", sheet.context()), ("alert", alert.context())] {
            let mut trigger = DialogTrigger::<DialogButton>::build(ctx).unwrap();
            trigger
                .configure(
                    ctx,
                    &Theme::default(),
                    &context,
                    DialogButtonProps::default(),
                    None,
                    Default::default(),
                )
                .unwrap();
            check(ctx, trigger.as_ref(), &reports[family]["closed"]["first"]);
            // The first configure() still needs to install the real presentation and motion.
            assert_eq!(
                context.model().unwrap().0.presentation.get_val(),
                crate::dialog::Presentation::Dialog
            );
        }
    })
}

#[test]
fn only_the_opening_trigger_has_popup_open_and_a_rebind_retires_the_old_sources() {
    with_build_context(|ctx| {
        let dialog = Dialog::<()>::build(ctx).unwrap();
        let sheet = Sheet::<()>::build(ctx).unwrap();
        let alert = AlertDialog::<()>::build(ctx).unwrap();
        let theme = Theme::default();
        let reports = &oracle()["reports"];
        let mut second = DialogTrigger::<Button>::build(ctx).unwrap();
        let mut close = DialogClose::<Button>::build(ctx).unwrap();
        let mut previous: Option<(DialogContext, StateCell<bool>)> = None;
        for (family, context) in [
            ("dialog", dialog.context()),
            ("sheet", sheet.context()),
            ("alert", alert.context()),
        ] {
            let expected = &reports[family];
            let mut first = DialogTrigger::<DialogButton>::build(ctx).unwrap();
            first
                .configure(
                    ctx,
                    &theme,
                    &context,
                    DialogButtonProps::default(),
                    None,
                    Default::default(),
                )
                .unwrap();
            let disabled = StateCell::new(false);
            let props = ButtonProps {
                label: "Second",
                disabled: Some(&disabled),
                ..Default::default()
            };
            second
                .configure(ctx, &theme, &context, props, None, Default::default())
                .unwrap();
            close
                .configure(ctx, &theme, &context, props, Default::default())
                .unwrap();
            if let Some((old, gate)) = previous.take() {
                gate.set(true);
                old.open(None).unwrap();
            }
            check(ctx, first.as_ref(), &expected["closed"]["first"]);
            check(ctx, second.as_ref(), &expected["closed"]["second"]);
            check(ctx, close.as_ref(), &expected["opened"]["close"]);
            disabled.set(true);
            check(ctx, second.as_ref(), &expected["closed"]["disabled"]);
            check(ctx, close.as_ref(), &expected["opened"]["blocked"]);
            disabled.set(false);
            context.open(Some(second.id())).unwrap();
            check(ctx, first.as_ref(), &expected["opened"]["first"]);
            check(ctx, second.as_ref(), &expected["opened"]["second"]);
            context.open(Some(first.id())).unwrap();
            check(ctx, first.as_ref(), &expected["opened"]["second"]);
            check(ctx, second.as_ref(), &expected["closed"]["second"]);
            context.close().unwrap();
            check(ctx, first.as_ref(), &expected["closed"]["first"]);
            previous = Some((context, disabled));
        }
    })
}

#[test]
fn explicit_render_attributes_can_override_remove_and_restore_action_defaults() {
    with_build_context(|ctx| {
        let dialog = Dialog::<()>::build(ctx).unwrap();
        let theme = Theme::default();
        let report = &oracle()["reports"]["dialog"];
        let mut trigger = DialogTrigger::<ButtonRender<Rect>>::build(ctx).unwrap();
        let mut close = DialogClose::<ButtonRender<Rect>>::build(ctx).unwrap();
        let attrs = State::new(Attributes::default().with("slot", "app-trigger"));
        let props = ButtonRenderProps {
            attributes: Some(&attrs),
            ..Default::default()
        };
        trigger
            .configure(
                ctx,
                &theme,
                &dialog.context(),
                props,
                None,
                Default::default(),
            )
            .unwrap();
        close
            .configure(ctx, &theme, &dialog.context(), props, Default::default())
            .unwrap();
        check(ctx, trigger.as_ref(), &report["closed"]["custom"]);
        attrs.set(Attributes::default().with("slot", "app-close"));
        check(ctx, close.as_ref(), &report["opened"]["override"]);
        attrs.set(Attributes::default().without("slot"));
        check(ctx, trigger.as_ref(), &report["closed"]["removed"]);
        attrs.set(Attributes::default());
        check(ctx, trigger.as_ref(), &report["closed"]["second"]);
        check(ctx, close.as_ref(), &report["opened"]["close"]);
        dialog.context().open(Some(trigger.id())).unwrap();
        check(ctx, trigger.as_ref(), &report["opened"]["second"]);
        attrs.set(Attributes::default().without("popup-open"));
        check(ctx, trigger.as_ref(), &report["closed"]["second"]);
        assert!(dialog.context().is_open());
    })
}

#[test]
fn authored_and_builtin_confirmation_actions_keep_their_part_names() {
    with_build_context(|ctx| {
        let reports = &oracle()["reports"];
        let theme = Theme::default();
        let alert = AlertDialog::<()>::build(ctx).unwrap();
        let mut cancel = AlertDialogCancel::build(ctx).unwrap();
        cancel
            .configure(
                ctx,
                &theme,
                &alert.context(),
                AlertDialogCancelProps::new("Cancel"),
                Default::default(),
            )
            .unwrap();
        let mut action = AlertDialogAction::build(ctx).unwrap();
        action
            .configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Confirm",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        check(ctx, action.as_ref(), &reports["alert"]["opened"]["action"]);
        check(ctx, cancel.as_ref(), &reports["alert"]["opened"]["close"]);
        let mut dialog = DialogContent::<Rect>::build(ctx).unwrap();
        dialog
            .configure(ctx, &theme, Default::default(), Default::default())
            .unwrap();
        check(
            ctx,
            dialog.root.content.close.as_ref(),
            &reports["dialog"]["opened"]["builtin"],
        );
        let mut sheet = SheetContent::<Rect>::build(ctx).unwrap();
        sheet
            .configure(ctx, &theme, Default::default(), Default::default())
            .unwrap();
        check(
            ctx,
            sheet.root.root.content.close.as_ref(),
            &reports["sheet"]["opened"]["builtin"],
        );
    })
}

#[test]
fn a_menu_trigger_uses_menu_attributes_even_on_an_imperative_open() {
    with_build_context(|ctx| {
        let menu = DropdownMenu::build(ctx).unwrap();
        let context = menu.context();
        let mut trigger = DropdownMenuTrigger::<Button>::build(ctx).unwrap();
        trigger
            .configure(
                ctx,
                &Theme::default(),
                &context,
                ButtonProps {
                    label: "Menu",
                    ..Default::default()
                },
                Default::default(),
            )
            .unwrap();
        let report = &oracle()["reports"]["menu"];
        check(ctx, trigger.as_ref(), &report["closed"]["second"]);
        context.open(Some(trigger.id())).unwrap();
        check(ctx, trigger.as_ref(), &report["opened"]["second"]);
        context.close().unwrap();
        check(ctx, trigger.as_ref(), &report["closed"]["second"]);
    })
}

#[test]
fn drawer_slots_and_popover_press_state_follow_the_real_controller() {
    with_build_context(|ctx| {
        let reports = &oracle()["reports"];
        let theme = Theme::default();
        let drawer = Drawer::<()>::build(ctx).unwrap();
        let mut drawer_trigger = DrawerTrigger::<Button>::build(ctx).unwrap();
        drawer_trigger
            .configure(
                ctx,
                &theme,
                &drawer.context(),
                ButtonProps {
                    label: "Open",
                    ..Default::default()
                },
                None,
                Default::default(),
            )
            .unwrap();
        let mut drawer_close = DrawerClose::<Button>::build(ctx).unwrap();
        drawer_close
            .configure(
                ctx,
                &theme,
                &drawer.context(),
                ButtonProps {
                    label: "Close",
                    ..Default::default()
                },
                Default::default(),
            )
            .unwrap();
        drawer.context().open(Some(drawer_trigger.id())).unwrap();
        check(
            ctx,
            drawer_trigger.as_ref(),
            &reports["drawer"]["opened"]["second"],
        );
        check(
            ctx,
            drawer_close.as_ref(),
            &reports["drawer"]["opened"]["close"],
        );
        let popover = Popover::<()>::build(ctx).unwrap();
        let mut trigger = PopoverTrigger::<Button>::build(ctx).unwrap();
        let context = popover.context();
        trigger
            .configure(
                ctx,
                &theme,
                &context,
                PopoverTriggerProps::new(ButtonProps {
                    label: "Open",
                    ..Default::default()
                }),
                Default::default(),
            )
            .unwrap();
        let model = context.model().unwrap();
        model
            .request(
                true,
                DialogChangeReason::TriggerPress,
                Some(trigger.id()),
                None,
                None,
            )
            .unwrap();
        check(
            ctx,
            trigger.as_ref(),
            &reports["popover"]["opened"]["second"],
        );
        context.close().unwrap();
        check(
            ctx,
            trigger.as_ref(),
            &reports["popover"]["closed"]["second"],
        );
        model
            .request(
                true,
                DialogChangeReason::TriggerHover,
                Some(trigger.id()),
                None,
                None,
            )
            .unwrap();
        check(ctx, trigger.as_ref(), &reports["popover"]["hover"]);
        // An accepted press can change the reason without changing the expanded bit.
        model
            .request(
                true,
                DialogChangeReason::TriggerPress,
                Some(trigger.id()),
                None,
                None,
            )
            .unwrap();
        check(
            ctx,
            trigger.as_ref(),
            &reports["popover"]["opened"]["second"],
        );
    })
}
