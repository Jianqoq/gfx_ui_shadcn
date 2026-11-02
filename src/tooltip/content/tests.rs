use super::*;
use crate::{
    theme::{FONT_FAMILY, FONT_INTER},
    tooltip::Align,
};
use gfx_ui::{
    props::BorderWidths,
    testing::{settled_semantic_snapshot, with_build_context},
};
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
