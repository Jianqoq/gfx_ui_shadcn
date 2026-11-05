use super::*;
fn row(key: u64, id: Option<&str>, top: f64, height: f64, anchor: bool) -> Row<u64> {
    Row {
        key,
        message_id: id.map(str::to_owned),
        scroll_anchor: anchor,
        top,
        height,
    }
}
fn layout() -> Layout<u64> {
    Layout {
        viewport_height: 200.,
        scroll_height: 600.,
        scroll_top: 100.,
        padding: BlockPadding {
            start: 12.,
            end: 20.,
        },
        spacer_mounted: true,
        row_gap: 8.,
        rows: vec![row(1, Some("one"), 250., 60., false)],
    }
}
#[test]
fn alignments_use_the_source_signed_edge_margin_and_live_spacer_insets() {
    let mut layout = layout();
    let target = layout.rows[0].clone();
    for (align, expected) in [
        (ScrollAlign::Start, 233.),
        (ScrollAlign::Center, 179.),
        (ScrollAlign::End, 135.),
        (ScrollAlign::Nearest, 135.),
    ] {
        assert_eq!(layout.target(&target, align, 5.), expected);
    }
    layout.spacer_mounted = false;
    assert_eq!(layout.target(&target, ScrollAlign::Start, 5.), 245.);
    assert_eq!(layout.target(&target, ScrollAlign::Center, 5.), 175.);
    assert_eq!(layout.target(&target, ScrollAlign::End, 5.), 115.);
    // Center alignment clamps the inset extent, not an oversized element's own height.
    layout.spacer_mounted = true;
    layout.viewport_height = 10.;
    assert_eq!(layout.target(&target, ScrollAlign::Center, -7.), 275.);
}
#[test]
fn nearest_is_a_no_op_for_an_already_visible_row_even_with_a_margin() {
    let layout = layout();
    assert_eq!(
        layout.target(
            &row(2, Some("visible"), 130., 40., false),
            ScrollAlign::Nearest,
            99.
        ),
        100.
    );
    assert_eq!(
        layout.target(&row(2, None, 100., 40., false), ScrollAlign::Nearest, 5.),
        83.
    );
    // An element taller than the inset viewport aligns its start when both edges overflow.
    assert_eq!(
        layout.target(&row(2, None, 100., 400., false), ScrollAlign::Nearest, 5.),
        83.
    );
}
#[test]
fn content_edges_exclude_tail_space_and_do_not_assume_last_child_is_lowest() {
    let mut layout = layout();
    layout.rows.push(row(2, None, 25., 1., false));
    assert_eq!(layout.content_bottom(), 330.);
    layout.scroll_top = 130.;
    layout.scroll_height = 1000.;
    assert_eq!(layout.maximum_scroll_top(), 800.);
    assert_eq!(
        layout.scrollable(8.),
        Scrollable {
            start: true,
            end: false
        }
    );
    assert_eq!(layout.tail_spacer(130.25), 1.);
    assert_eq!(layout.spacer_margin_top(1.), -8.);
    assert_eq!(layout.spacer_margin_top(0.), 0.);
    layout.rows.clear();
    assert_eq!(layout.content_bottom(), 32.);
}
#[test]
fn thresholds_are_strict_and_scroll_targets_preserve_fractional_positions() {
    let mut layout = layout();
    layout.scroll_top = 8.;
    layout.rows[0].top = 20.;
    layout.rows[0].height = 176.;
    assert_eq!(layout.content_bottom(), 216.);
    assert_eq!(layout.scrollable(8.), Scrollable::default());
    layout.scroll_top += 0.001;
    assert!(layout.scrollable(8.).start);
    layout.scroll_top -= 0.002;
    assert!(layout.scrollable(8.).end);
    let target = row(3, None, 250.25, 50., false);
    assert_eq!(layout.target(&target, ScrollAlign::Start, 0.), 238.25);
    assert_eq!(layout.tail_spacer(238.25), 223.);
}
#[test]
fn visibility_uses_the_reading_line_but_prepend_uses_the_whole_viewport() {
    let mut layout = layout();
    layout.scroll_top = 100.;
    layout.rows = vec![
        row(1, Some("passed"), 0., 60., true),
        row(2, Some("peek"), 95., 65., true),
        row(3, Some("read"), 160., 64., false),
        row(4, Some("future"), 224., 64., true),
        row(5, None, 230., 60., true),
        row(6, Some(""), 240., 60., true),
        row(7, Some("below"), 300., 30., false),
    ];
    assert_eq!(
        layout.first_visible().unwrap().message_id.as_deref(),
        Some("peek")
    );
    assert_eq!(
        layout.visibility(0., 64.),
        Visibility {
            current_anchor_id: Some("peek".into()),
            visible_message_ids: vec!["read".into(), "future".into()],
        }
    );
    layout.rows[3].top = 164.5;
    assert_eq!(
        layout.visibility(0., 64.).current_anchor_id.as_deref(),
        Some("future")
    );
    layout.rows[3].top += 0.001;
    assert_eq!(
        layout.visibility(0., 64.).current_anchor_id.as_deref(),
        Some("peek")
    );
    layout.scroll_top = 1000.;
    assert!(layout.visibility(0., 64.).visible_message_ids.is_empty());
    assert_eq!(
        layout.visibility(0., 64.).current_anchor_id.as_deref(),
        Some("future")
    );
}
#[test]
fn anchors_track_element_identity_including_anonymous_rows_and_duplicate_ids() {
    let mut layout = layout();
    layout.rows = vec![
        row(1, Some("same"), 0., 10., true),
        row(2, Some("same"), 10., 10., true),
        row(3, None, 20., 10., true),
    ];
    assert_eq!(layout.last_anchor().unwrap().key, 3);
    assert_eq!(layout.new_anchor(1).unwrap().key, 2);
    assert!(layout.multiple_new_anchors(1));
    assert!(!layout.multiple_new_anchors(2));
    assert!(layout.new_anchor(100).is_none());
    assert_eq!(layout.unhandled_anchor(&HashSet::from([1])).unwrap().key, 2);
    // Reusing the text id for a replacement element must not reuse its handled state.
    layout.rows[0].key = 4;
    assert_eq!(
        layout
            .unhandled_anchor(&HashSet::from([1, 2, 3]))
            .unwrap()
            .key,
        4
    );
}
#[test]
fn invalid_physical_bounds_are_rejected_without_disallowing_signed_positions() {
    let mut value = layout();
    value.rows[0].top = -10.;
    value.scroll_top = -1.;
    assert!(value.validate().is_ok());
    for index in 0..8 {
        let mut bad = value.clone();
        match index {
            0 => bad.viewport_height = -1.,
            1 => bad.scroll_height = f64::NAN,
            2 => bad.scroll_top = f64::INFINITY,
            3 => bad.padding.start = -1.,
            4 => bad.padding.end = f64::NEG_INFINITY,
            5 => bad.row_gap = f64::NAN,
            6 => bad.rows[0].height = -1.,
            _ => {
                bad.rows[0].top = f64::MAX;
                bad.rows[0].height = f64::MAX;
            }
        }
        assert!(bad.validate().is_err(), "invalid case {index}");
    }
}
#[test]
fn measured_browser_oracle_agrees_for_all_seventy_two_states() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/message-scroller-browser.json"
    ))
    .unwrap();
    let mut count = 0;
    for report in oracle["reports"].as_array().unwrap() {
        for phase in report["phases"].as_array().unwrap() {
            let name = phase["name"].as_str().unwrap();
            let source = &phase["snapshot"];
            let boxes = source["boxes"].as_array().unwrap();
            let viewport = boxes
                .iter()
                .find(|part| part["name"] == "viewport")
                .unwrap();
            let top = source["scrollTop"].as_f64().unwrap();
            // The fixture authors m3/m7 as anchors and appends m9 as an anchor only in
            // this contiguous scenario. These are source inputs, never inferred from outputs.
            let new_anchor = matches!(
                name,
                "append-anchor" | "wheel-away" | "append-away" | "resize" | "to-start" | "unknown"
            );
            let rows = boxes
                .iter()
                .filter_map(|part| {
                    let id = part["name"].as_str()?.strip_prefix("row-")?;
                    Some(Row {
                        key: id.to_owned(),
                        message_id: Some(id.to_owned()),
                        scroll_anchor: id == "m3" || id == "m7" || (new_anchor && id == "m9"),
                        top: part["y"].as_f64().unwrap() - viewport["y"].as_f64().unwrap() + top,
                        height: part["height"].as_f64().unwrap(),
                    })
                })
                .collect();
            let layout = Layout {
                viewport_height: source["clientHeight"].as_f64().unwrap(),
                scroll_height: source["scrollHeight"].as_f64().unwrap(),
                scroll_top: top,
                padding: BlockPadding {
                    start: 12.,
                    end: 12.,
                },
                spacer_mounted: true,
                row_gap: 8.,
                rows,
            };
            layout.validate().unwrap();
            let edges = layout.scrollable(8.);
            assert_eq!(edges.start, source["scrollable"]["start"], "{name}");
            assert_eq!(edges.end, source["scrollable"]["end"], "{name}");
            let visibility = layout.visibility(0., 64.);
            assert_eq!(
                visibility.visible_message_ids,
                serde_json::from_value::<Vec<String>>(
                    source["visibility"]["visibleMessageIds"].clone()
                )
                .unwrap(),
                "{name}"
            );
            assert_eq!(
                visibility.current_anchor_id,
                serde_json::from_value::<Option<String>>(
                    source["visibility"]["currentAnchorId"].clone()
                )
                .unwrap(),
                "{name}"
            );
            count += 1;
        }
    }
    assert_eq!(count, 72);
}
