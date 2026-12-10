use super::*;
use crate::{
    button::{Button, ButtonProps},
    data::{Attributes, DataAttributes, Reading, SourceElement},
    theme::Theme,
};
use gfx_ui::{build::Widget, elements::DynChildren, testing::with_build_context, var::State};
use std::rc::Rc;

#[test]
fn popover_slots_live_on_the_source_elements() {
    with_build_context(|ctx| {
        let owner = Popover::<()>::build(ctx).unwrap();
        let mut trigger = DataAttributes::<PopoverTrigger<Button>>::build(ctx).unwrap();
        let content = PopoverContent::<DynChildren>::build(ctx).unwrap();
        let header = PopoverHeader::<DynChildren>::build(ctx).unwrap();
        let title = PopoverTitle::<gfx_ui::elements::Text>::build(ctx).unwrap();
        let description = PopoverDescription::<gfx_ui::elements::Text>::build(ctx).unwrap();
        let labels = State::new(Attributes::default());
        trigger.configure(ctx, &labels).unwrap();
        let redraw = trigger.get_base().get_redraw_signal();
        let reading = Reading::new(ctx, Rc::downgrade(&redraw));

        for (text, override_slot) in [("Open", false), ("Reconfigure", true), ("Restore", false)] {
            labels.set(if override_slot {
                Attributes::default().with("slot", "custom-trigger")
            } else {
                Attributes::default()
            });
            trigger
                .root
                .configure(
                    ctx,
                    &Theme::default(),
                    &owner.context(),
                    PopoverTriggerProps::new(ButtonProps {
                        label: text,
                        ..Default::default()
                    }),
                    Default::default(),
                )
                .unwrap();
            assert!(reading.element(ctx, trigger.id()) == Some(SourceElement::Button));
            assert_eq!(
                reading
                    .read(ctx, trigger.id(), "slot", str::to_owned)
                    .as_deref(),
                Some(if override_slot {
                    "custom-trigger"
                } else {
                    "popover-trigger"
                }),
            );
        }
        for (id, slot) in [
            (content.popup_id(), "popover-content"),
            (header.id(), "popover-header"),
            (title.id(), "popover-title"),
            (description.id(), "popover-description"),
        ] {
            assert_eq!(
                reading.read(ctx, id, "slot", str::to_owned).as_deref(),
                Some(slot)
            );
        }
        assert!(!reading.matches(ctx, content.id(), "slot", "popover-content"));
        assert!(!reading.matches(ctx, owner.id(), "slot", "popover"));
    });
}
