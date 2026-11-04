use super::*;
use crate::{
    button::ButtonEvents,
    data::{Attributes, DataAttributes, Reading},
    theme::Theme,
};
use gfx_ui::{build::Widget, testing::with_build_context, var::State};
#[test]
fn group_button_keeps_the_sources_button_slot_and_only_adds_size() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut wrapped = DataAttributes::<InputGroupButton>::build(ctx).unwrap();
        wrapped
            .root
            .configure(
                ctx,
                &theme,
                InputGroupButtonProps {
                    label: "Send",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        let reading = Reading::new(
            ctx,
            std::rc::Rc::downgrade(&wrapped.get_base().get_redraw_signal()),
        );
        let oracle: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/input-group-browser.json"
        ))
        .unwrap();
        let scene = oracle["reports"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| {
                r["style"] == "nova" && r["mode"] == "light" && r["spec"]["name"] == "button-xs"
            })
            .unwrap();
        let action = scene["phases"][0]["state"]["parts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == "action")
            .unwrap();
        assert!(
            reading.matches(ctx, wrapped.id(), "slot", action["slot"].as_str().unwrap()),
            "InputGroupButton forwards Button's original data-slot"
        );
        assert!(reading.matches(ctx, wrapped.id(), "size", "xs"));
        wrapped
            .configure(
                ctx,
                &State::new(Attributes::default().with("slot", "application-action")),
            )
            .unwrap();
        assert!(reading.matches(ctx, wrapped.id(), "slot", "application-action"));
        assert!(
            reading.matches(ctx, wrapped.id(), "size", "xs"),
            "caller attributes override only supplied keys"
        );
    });
}
