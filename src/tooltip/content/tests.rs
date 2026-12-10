use super::*;
use crate::{
    theme::{FONT_FAMILY, FONT_INTER},
    tooltip::Align,
};
use gfx_ui::{
    props::BorderWidths,
    testing::{settled_semantic_snapshot, with_build_context},
};

#[gfx_ui::macros::component(hierarchy:root {lead key})]
struct Shortcut {
    #[child]
    root: DynChildren,
    #[child]
    lead: gfx_ui::elements::Text,
    #[child]
    key: crate::data::DataAttributes<crate::kbd::Kbd>,
}

#[test]
fn keyboard_hints_use_the_live_popup_slot_and_compact_physical_right_padding() {
    use crate::{data::Attributes, kbd::KbdProps, theme::Mode};
    use gfx_ui::text::TextColorScope;

    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::new(Mode::Dark, crate::style::Style::Nova);
        let anchor = StateCell::new(Some(AnchorRect {
            x: 140.0,
            y: 120.0,
            width: 64.0,
            height: 32.0,
        }));
        let mut content = TooltipContent::<Shortcut>::build(ctx).unwrap();
        content
            .configure(ctx, &theme, TooltipContentProps::new(&anchor))
            .unwrap();
        let body = content.body_mut();
        body.lead.text("Save".to_owned());
        body.key
            .root
            .configure(
                &theme,
                KbdProps {
                    label: "K",
                    ..Default::default()
                },
            )
            .unwrap();
        let key_id = body.key.id();
        let attrs = State::new(Attributes::default());
        body.key.configure(ctx, &attrs).unwrap();
        let expected_color = theme.tokens.get_val().background;
        let color = ctx
            .text_color_reader(body.key.root.label.id(), TextColorScope::SelfAndAncestors)
            .unwrap();
        for (slot, expected_right) in [(true, 6.0), (false, 12.0), (true, 6.0)] {
            attrs.set(if slot {
                Attributes::default()
            } else {
                Attributes::default().without("slot")
            });
            settled_semantic_snapshot(content.as_mut(), ctx, (360.0, 240.0)).unwrap();
            let popup = content.inner.popup.get_base().world_bounds();
            let key = content.inner.body.key.get_base().world_bounds();
            assert_eq!(
                popup.x1 - key.x1,
                expected_right,
                "right padding should follow the descendant's effective data-slot"
            );
            color.prepare(ctx).unwrap();
            assert_eq!(
                color.source().get_ref().as_ref(),
                Some(&Brush::Solid(expected_color))
            );
            assert_eq!(content.inner.body.key.id(), key_id);
        }
    });
}

#[test]
fn arrow_projection_follows_source_positioner_coordinates_when_popup_has_borders() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../tests/fixtures/tooltip-client-boxes.json"
    ))
    .unwrap();
    assert_eq!(cases.len(), 6);
    for case in cases {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let a = &case["anchor"];
            let n = |key: &str| a[key].as_f64().unwrap();
            let anchor = StateCell::new(Some(AnchorRect {
                x: n("x"),
                y: n("y"),
                width: n("width"),
                height: n("height"),
            }));
            let mut content = TooltipContent::<gfx_ui::elements::Text>::build(ctx).unwrap();
            content
                .configure(
                    ctx,
                    &Theme::default(),
                    TooltipContentProps {
                        position: Position {
                            side: Side::Top,
                            align: match case["align"].as_str().unwrap() {
                                "start" => Align::Start,
                                "end" => Align::End,
                                _ => Align::Center,
                            },
                            ..Default::default()
                        },
                        ..TooltipContentProps::new(&anchor)
                    },
                )
                .unwrap();
            content
                .body_mut()
                .text("Tooltip".to_owned())
                .family(FONT_FAMILY);
            content
                .inner
                .popup
                .border_widths(BorderWidths::all(case["border"].as_f64().unwrap() as f32));
            settled_semantic_snapshot(content.as_mut(), ctx, (640.0, 840.0)).unwrap();
            let bounds = content.inner.arrow.get_base().world_bounds();
            for (key, actual) in [
                ("x", bounds.x0),
                ("y", bounds.y0),
                ("width", bounds.width()),
                ("height", bounds.height()),
            ] {
                let expected = case["arrowBounds"][key].as_f64().unwrap();
                assert!(
                    (actual - expected).abs() < 0.04,
                    "source arrow world box border={} align={} {key}: {actual} vs {expected}",
                    case["border"],
                    case["align"]
                );
            }
            let offset = content.layout.arrow.get_val().unwrap();
            assert!(
                (offset - case["arrowOffset"].as_f64().unwrap()).abs() < 0.04,
                "source arrow padding box border={} align={}: {offset} vs {}",
                case["border"],
                case["align"],
                case["arrowOffset"]
            );
            let origin = content.placement().get_val().unwrap().origin;
            for (i, value) in [origin.0, origin.1].into_iter().enumerate() {
                let expected = case["origin"][i].as_f64().unwrap();
                assert!(
                    (value - expected).abs() < 0.04,
                    "source caller border={} align={} origin[{i}] {value} vs {expected}",
                    case["border"],
                    case["align"]
                );
            }
        });
    }
}
