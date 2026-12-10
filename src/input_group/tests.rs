use super::*;
use crate::{
    button::ButtonEvents,
    data::{Attributes, DataAttributes, Reading},
    theme::Theme,
};
use gfx_ui::{build::Widget, testing::with_build_context, var::State};

#[gfx_ui::macros::component(hierarchy:root {key})]
struct KeyAddon {
    #[child]
    root: DataAttributes<InputGroupAddon>,
    #[child]
    key: DataAttributes<crate::kbd::Kbd>,
}

#[gfx_ui::macros::component(hierarchy:root {keys {key}})]
struct GroupedKeyAddon {
    #[child]
    root: InputGroupAddon,
    #[child]
    keys: crate::kbd::KbdGroup,
    #[child]
    key: crate::kbd::Kbd,
}

#[test]
fn direct_keyboard_hint_follows_addon_corner_and_ignores_slot_aliases() {
    use gfx_ui::{
        layout::StyleExt, lib::taffy::LengthPercentageAuto, prelude::*,
        testing::settled_semantic_snapshot,
    };

    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut addon = KeyAddon::build(ctx).unwrap();
        addon
            .root
            .root
            .configure(
                ctx,
                &theme,
                InputGroupAddonProps {
                    align: InputGroupAlign::InlineEnd,
                    ..Default::default()
                },
                Default::default(),
            )
            .unwrap();
        addon.root.width(px(80.0)).height(px(34.0));
        addon
            .key
            .root
            .configure(
                &theme,
                crate::kbd::KbdProps {
                    label: "K",
                    ..Default::default()
                },
            )
            .unwrap();
        let key = addon.key.id();
        for (radius, expected) in [(10.0, 5.0), (12.0, 7.0), (3.0, 0.0)] {
            let mut tokens = theme.tokens.get_val();
            tokens.radius = radius;
            theme.tokens.set(tokens);
            addon
                .root
                .configure(
                    ctx,
                    &State::new(Attributes::default().with("slot", "custom-addon")),
                )
                .unwrap();
            addon
                .key
                .configure(ctx, &State::new(Attributes::default().without("slot")))
                .unwrap();
            settled_semantic_snapshot(addon.as_mut(), ctx, (160.0, 80.0)).unwrap();
            assert_eq!(
                addon
                    .key
                    .root
                    .root
                    .surface()
                    .resolved_border_radius()
                    .unwrap()
                    .top_left,
                expected,
                "Input Group's direct kbd selector controls the actual key surface"
            );
            assert_eq!(
                ctx.tree.node(addon.root.id()).unwrap().style().margin.right,
                LengthPercentageAuto::length(-2.4)
            );
            assert_eq!(addon.key.id(), key);
        }
    });
}

#[test]
fn keyboard_group_is_a_direct_source_key_and_its_inner_keys_keep_their_own_corners() {
    use gfx_ui::{
        layout::StyleExt, lib::taffy::LengthPercentageAuto, prelude::*, props::BorderRadius,
        testing::settled_semantic_snapshot,
    };

    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut addon = GroupedKeyAddon::build(ctx).unwrap();
        addon
            .root
            .configure(
                ctx,
                &theme,
                InputGroupAddonProps::default(),
                Default::default(),
            )
            .unwrap();
        addon.root.width(px(80.0)).height(px(34.0));
        addon
            .key
            .configure(
                &theme,
                crate::kbd::KbdProps {
                    label: "K",
                    ..Default::default()
                },
            )
            .unwrap();
        settled_semantic_snapshot(addon.as_mut(), ctx, (160.0, 80.0)).unwrap();
        assert_eq!(
            ctx.tree.node(addon.root.id()).unwrap().style().margin.left,
            LengthPercentageAuto::length(-2.4)
        );
        assert_eq!(
            addon.keys.root.surface().resolved_border_radius().unwrap(),
            BorderRadius::all(5.0)
        );
        assert_eq!(
            addon.key.root.surface().resolved_border_radius().unwrap(),
            BorderRadius::all(6.0)
        );
        addon
            .keys
            .root
            .surface_mut()
            .border_radius(BorderRadius::all(2.0));
        let mut tokens = theme.tokens.get_val();
        tokens.radius = 12.0;
        theme.tokens.set(tokens);
        settled_semantic_snapshot(addon.as_mut(), ctx, (160.0, 80.0)).unwrap();
        assert_eq!(
            addon.keys.root.surface().resolved_border_radius().unwrap(),
            BorderRadius::all(2.0),
            "an authored radius keeps precedence over the live addon recipe"
        );
    });
}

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
