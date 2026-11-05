//! Cross-language behavior oracle from the exact archived official browser implementation.
use super::super::geometry::{BlockPadding, ScrollAlign};
use super::tests::apply;
use super::*;
fn browser_layout(
    source: &serde_json::Value,
    new_anchor: bool,
    model: &Controller<String>,
) -> Layout<String> {
    let boxes = source["boxes"].as_array().unwrap();
    let viewport = boxes
        .iter()
        .find(|part| part["name"] == "viewport")
        .unwrap();
    let measured_top = source["scrollTop"].as_f64().unwrap();
    let rows = boxes
        .iter()
        .filter_map(|part| {
            let id = part["name"].as_str()?.strip_prefix("row-")?;
            Some(Row {
                key: id.to_owned(),
                message_id: Some(id.to_owned()),
                scroll_anchor: id == "m3" || id == "m7" || (new_anchor && id == "m9"),
                top: part["y"].as_f64().unwrap() - viewport["y"].as_f64().unwrap() + measured_top,
                height: part["height"].as_f64().unwrap(),
            })
        })
        .collect();
    let mut layout = Layout {
        viewport_height: source["clientHeight"].as_f64().unwrap(),
        scroll_height: 0.,
        scroll_top: model.layout().map_or(0., |layout| layout.scroll_top),
        padding: BlockPadding {
            start: 12.,
            end: 12.,
        },
        spacer_mounted: true,
        row_gap: 8.,
        rows,
    };
    layout.scroll_height =
        (layout.content_bottom() + model.tail_height()).max(layout.viewport_height);
    layout
}
#[test]
fn native_controller_replays_the_actual_browser_scenario_in_all_four_windows() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/message-scroller-browser.json"
    ))
    .unwrap();
    let mut count = 0;
    for report in oracle["reports"].as_array().unwrap() {
        let mut model = Controller::<String>::new(Options::default()).unwrap();
        for phase in report["phases"].as_array().unwrap() {
            let name = phase["name"].as_str().unwrap();
            let source = &phase["snapshot"];
            // Replay the authored commands/props. Only measured content/viewport geometry
            // comes from the captured browser; its expected scroll position never drives us.
            if matches!(name, "reset-follow" | "last-anchor" | "empty") {
                model = Controller::new(Options {
                    auto_scroll: name == "reset-follow",
                    opening: if name == "last-anchor" {
                        Opening::LastAnchor
                    } else {
                        Opening::End
                    },
                    ..Default::default()
                })
                .unwrap();
            }
            let new_anchor = matches!(
                name,
                "append-anchor" | "wheel-away" | "append-away" | "resize" | "to-start" | "unknown"
            );
            let layout = browser_layout(source, new_anchor, &model);
            for row in &layout.rows {
                model.register(row.message_id.clone().unwrap(), row.key.clone());
            }
            let request = match name {
                "default" | "prepend" | "append-no-follow" | "reset-follow" | "append-anchor"
                | "append-away" | "last-anchor" | "empty" | "append-first" => model
                    .reconcile(layout, Change::Content, true, |_| None)
                    .unwrap(),
                "grow-follow" | "resize" => model
                    .reconcile(layout, Change::Resize, true, |_| None)
                    .unwrap(),
                "start" | "to-start" => model.scroll_to_start(Behavior::Instant),
                "end" => model.scroll_to_end(Behavior::Instant),
                "middle" | "nearest" => {
                    let Command::Scroll(request) = model
                        .scroll_to_message(
                            "m3",
                            ScrollOptions {
                                align: if name == "nearest" {
                                    ScrollAlign::Nearest
                                } else {
                                    ScrollAlign::Start
                                },
                                behavior: Behavior::Instant,
                                ..Default::default()
                            },
                            |_| None,
                        )
                        .unwrap()
                    else {
                        panic!("source jump was accepted")
                    };
                    Some(request)
                }
                "wheel-away" => {
                    let top = layout.scroll_top - 120.;
                    model.user_scroll_intent();
                    model
                        .sync_scroll(top, model.layout().unwrap().scroll_height, false)
                        .unwrap();
                    None
                }
                "unknown" => {
                    assert_eq!(
                        model
                            .scroll_to_message("absent", ScrollOptions::default(), |_| None)
                            .unwrap(),
                        Command::Rejected
                    );
                    None
                }
                _ => panic!("unhandled source operation {name}"),
            };
            let top = apply(&mut model, request);
            assert_eq!(top, source["scrollTop"].as_f64().unwrap(), "{name}");
            assert_eq!(
                model.layout().unwrap().scroll_height,
                source["scrollHeight"].as_f64().unwrap(),
                "{name}"
            );
            assert_eq!(
                model.tail_height(),
                source["spacer"]["height"].as_f64().unwrap(),
                "{name}"
            );
            let edges = model.scrollable();
            assert_eq!(edges.start, source["scrollable"]["start"], "{name}");
            assert_eq!(edges.end, source["scrollable"]["end"], "{name}");
            let visibility = model.layout().unwrap().visibility(0., 64.);
            assert_eq!(
                visibility.current_anchor_id,
                serde_json::from_value::<Option<String>>(
                    source["visibility"]["currentAnchorId"].clone()
                )
                .unwrap(),
                "{name}"
            );
            assert_eq!(
                visibility.visible_message_ids,
                serde_json::from_value::<Vec<String>>(
                    source["visibility"]["visibleMessageIds"].clone()
                )
                .unwrap(),
                "{name}"
            );
            count += 1;
        }
    }
    assert_eq!(count, 72);
}
