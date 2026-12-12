use super::*;

#[test]
fn the_two_pixel_boundary_is_inclusive_on_all_edges() {
    let b = Some(crate::anchored::AnchorRect {
        x: 10.,
        y: 20.,
        width: 100.,
        height: 32.,
    });
    for point in [(8., 18.), (112., 54.), (8., 54.), (112., 18.)] {
        assert!(near_trigger(b, point));
    }
    for point in [(7.99, 20.), (112.01, 20.), (10., 17.99), (10., 54.01)] {
        assert!(!near_trigger(b, point));
    }
    assert!(!near_trigger(None, (10., 20.)));
}

fn zero_arrow(
    a: AnchorRect,
    s: (f64, f64),
    v: (f64, f64),
    p: Position,
    direction: Direction,
) -> Result<Placement, GeometryError> {
    resolve_arrow(
        a,
        s,
        v,
        p,
        direction,
        direction,
        ArrowGeometry {
            size: (0.0, 0.0),
            client: s,
        },
    )
    .map(|a| a.placement)
}

fn side(s: &str) -> Side {
    match s {
        "top" => Side::Top,
        "right" => Side::Right,
        "bottom" => Side::Bottom,
        "left" => Side::Left,
        "inline-start" => Side::InlineStart,
        "inline-end" => Side::InlineEnd,
        _ => panic!("invalid fixture side"),
    }
}
fn align(s: &str) -> Align {
    match s {
        "start" => Align::Start,
        "end" => Align::End,
        "center" => Align::Center,
        _ => panic!("invalid fixture align"),
    }
}

#[test]
fn cursor_reference_clipping_requires_strict_overlap_even_on_a_projected_axis() {
    let boundary = AnchorClipping::Boundary(Some(AnchorRect {
        x: 100.0,
        y: 160.0,
        width: 350.0,
        height: 190.0,
    }));
    for (x, y, width, height, hidden) in [
        (205.0, 205.0, 0.0, 0.0, false),
        (100.0, 205.0, 0.0, 0.0, true),
        (450.0, 205.0, 0.0, 0.0, true),
        (150.0, 160.0, 0.0, 0.0, true),
        (150.0, 350.0, 0.0, 0.0, true),
        (205.0, 155.0, 0.0, 5.0, true),
        (205.0, 155.0, 0.0, 6.0, false),
        (95.0, 205.0, 5.0, 0.0, true),
        (95.0, 205.0, 6.0, 0.0, false),
    ] {
        let reference = AnchorRect {
            x,
            y,
            width,
            height,
        };
        assert_eq!(
            boundary.hidden(Side::Top, reference),
            hidden,
            "{reference:?}"
        );
        assert!(AnchorClipping::Boundary(None).hidden(Side::Top, reference));
    }
}

#[test]
fn preview_card_flips_using_the_first_line_of_an_indented_browser_reference() {
    // Measured with pinned Chromium/Base UI, with "Visit " before the link on its first row.
    for (top, point, expected) in [
        (161.0, Some((375.0, 169.0)), (262.0, 182.0, Side::Bottom)),
        (161.0, Some((300.0, 209.0)), (204.0, 222.0, Side::Bottom)),
        (161.0, None, (204.0, 222.0, Side::Bottom)),
        (641.0, None, (262.0, 525.0, Side::Top)),
    ] {
        let lines = InlineLines::new(vec![
            AnchorRect {
                x: 312.359375,
                y: top,
                width: 147.28125,
                height: 17.0,
            },
            AnchorRect {
                x: 280.0,
                y: top + 20.0,
                width: 120.859375,
                height: 17.0,
            },
            AnchorRect {
                x: 280.0,
                y: top + 40.0,
                width: 95.265625,
                height: 17.0,
            },
        ])
        .unwrap();
        let anchor = lines.bounds();
        let inline = InlineAnchor {
            point: point.map(|point| lines.sample(point)),
            lines,
        };
        let result = ResolveInput {
            anchor,
            inline: Some(&inline),
            size: (256.0, 112.0),
            viewport: (960.0, 720.0),
            position: Position {
                align_offset: 4.0,
                ..Default::default()
            },
            direction: Direction::Ltr,
            flow: Direction::Ltr,
            arrow: ArrowGeometry {
                size: (0.0, 0.0),
                client: (256.0, 112.0),
            },
            collision: Collision::Popup,
            offsets: None,
            preferred_side: None,
        }
        .resolve()
        .unwrap()
        .placement;
        assert_eq!((result.x.round(), result.y.round(), result.side), expected);
    }
}
#[test]
fn native_positioning_matches_the_pinned_floating_ui_pipeline_including_edges_rtl_and_degenerate_anchors()
 {
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../../tests/fixtures/anchored-cases.json")).unwrap();
    for (index, c) in cases.iter().enumerate() {
        let n = |field: &str, i: usize| c[field][i].as_f64().unwrap();
        let anchor = AnchorRect {
            x: n("anchor", 0),
            y: n("anchor", 1),
            width: n("anchor", 2),
            height: n("anchor", 3),
        };
        let p = Position {
            side: side(c["side"].as_str().unwrap()),
            align: align(c["align"].as_str().unwrap()),
            side_offset: c["sideOffset"].as_f64().unwrap(),
            align_offset: c["alignOffset"].as_f64().unwrap(),
        };
        let result = zero_arrow(
            anchor,
            (n("size", 0), n("size", 1)),
            (n("viewport", 0), n("viewport", 1)),
            p,
            if c["direction"] == "rtl" {
                Direction::Rtl
            } else {
                Direction::Ltr
            },
        )
        .unwrap();
        let e = &c["expected"];
        for (label, actual, expected) in [
            ("x", result.x, e["x"].as_f64().unwrap()),
            ("y", result.y, e["y"].as_f64().unwrap()),
            (
                "origin.x",
                result.origin.0,
                e["origin"][0].as_f64().unwrap(),
            ),
            (
                "origin.y",
                result.origin.1,
                e["origin"][1].as_f64().unwrap(),
            ),
        ] {
            assert!(
                (actual - expected).abs() < 1e-8,
                "case {index} {label}: {actual} != {expected}; {c}"
            );
        }
        assert_eq!(
            result.side,
            side(e["side"].as_str().unwrap()),
            "case {index}: {c}"
        );
        assert_eq!(
            result.align,
            align(e["align"].as_str().unwrap()),
            "case {index}: {c}"
        );
        assert_eq!(
            result.anchor_hidden,
            e["anchor_hidden"].as_bool().unwrap(),
            "case {index}: {c}"
        );
    }
}
#[test]
fn invalid_and_overflowing_geometry_is_rejected_without_fabricating_a_leading_corner() {
    let a = AnchorRect {
        x: 20.0,
        y: 20.0,
        width: 16.0,
        height: 16.0,
    };
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            zero_arrow(
                AnchorRect { x: bad, ..a },
                (288.0, 150.0),
                (960.0, 720.0),
                Position::default(),
                Direction::Ltr
            ),
            Err(GeometryError::InvalidInput)
        );
    }
    assert!(
        zero_arrow(
            a,
            (-1.0, 150.0),
            (960.0, 720.0),
            Position::default(),
            Direction::Ltr
        )
        .is_err()
    );
    assert_eq!(
        zero_arrow(
            AnchorRect {
                x: f64::MAX,
                width: f64::MAX,
                ..a
            },
            (288.0, 150.0),
            (960.0, 720.0),
            Position::default(),
            Direction::Ltr
        ),
        Err(GeometryError::Overflow)
    );
}

#[test]
fn visible_arrow_geometry_matches_the_independent_floating_ui_oracle() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/anchored-arrow-cases.json"
    ))
    .unwrap();
    assert_eq!(cases.len(), 10368);
    for (index, c) in cases.iter().enumerate() {
        let n = |name: &str, i: usize| c[name][i].as_f64().unwrap();
        let output = resolve_arrow(
            AnchorRect {
                x: n("anchor", 0),
                y: n("anchor", 1),
                width: n("anchor", 2),
                height: n("anchor", 3),
            },
            (n("size", 0), n("size", 1)),
            (n("viewport", 0), n("viewport", 1)),
            Position {
                side: side(c["side"].as_str().unwrap()),
                align: align(c["align"].as_str().unwrap()),
                side_offset: c["sideOffset"].as_f64().unwrap(),
                align_offset: c["alignOffset"].as_f64().unwrap(),
            },
            if c["direction"] == "rtl" {
                Direction::Rtl
            } else {
                Direction::Ltr
            },
            if c["flow"] == "rtl" {
                Direction::Rtl
            } else {
                Direction::Ltr
            },
            ArrowGeometry {
                size: (n("arrowSize", 0), n("arrowSize", 1)),
                client: (n("client", 0), n("client", 1)),
            },
        )
        .unwrap();
        let p = output.placement;
        let e = &c["expected"];
        for (name, a, b) in [
            ("x", p.x, e["x"].as_f64().unwrap()),
            ("y", p.y, e["y"].as_f64().unwrap()),
            ("origin.x", p.origin.0, e["origin"][0].as_f64().unwrap()),
            ("origin.y", p.origin.1, e["origin"][1].as_f64().unwrap()),
            ("arrow", output.offset, e["arrowOffset"].as_f64().unwrap()),
        ] {
            assert!(
                (a - b).abs() < 1e-8,
                "visible-arrow case {index} {name}: {a} != {b}; {c}"
            );
        }
        assert_eq!(p.side, side(e["side"].as_str().unwrap()));
        assert_eq!(p.align, align(e["align"].as_str().unwrap()));
        assert_eq!(p.anchor_hidden, e["anchor_hidden"].as_bool().unwrap());
    }
}

#[test]
fn source_anchor_dimensions_round_physical_edges_at_each_monitor_scale() {
    let a = AnchorRect {
        x: 25.,
        y: -0.4,
        width: 250.8,
        height: 32.2,
    };
    assert_eq!(a.device_size(1.), (251., 32.));
    assert_eq!(a.device_size(2.), (251., 32.5));
    let b = AnchorRect {
        x: 0.4,
        y: 0.4,
        width: 0.4,
        height: 0.4,
    };
    assert_eq!(
        b.device_size(1.),
        (1., 1.),
        "rounding an isolated width loses the physical edge difference"
    );
}

#[test]
fn context_cursor_uses_an_unlimited_shift_and_flips_alignment_at_the_window_edge() {
    let position = Position {
        side: Side::Right,
        align: Align::Start,
        side_offset: 0.0,
        align_offset: 4.0,
    };
    for ((x, y), (expected_x, expected_y, expected_align)) in [
        ((105.0, 64.0), (105.0, 68.0, Align::Start)),
        ((603.0, 381.0), (491.0, 140.0, Align::End)),
        ((61.0, 184.0), (61.0, 178.0, Align::Start)),
        ((0.0, 0.0), (6.0, 5.0, Align::Start)),
    ] {
        let placement = Collision::ContextMenu
            .resolve_without_arrow(
                AnchorRect {
                    x,
                    y,
                    ..Default::default()
                },
                (144.0, 237.0),
                (640.0, 420.0),
                position,
                Direction::Ltr,
                Direction::Ltr,
            )
            .unwrap()
            .placement;
        assert_eq!(
            (placement.x, placement.y, placement.align),
            (expected_x, expected_y, expected_align)
        );
        assert_eq!(placement.side, Side::Right);
        assert!(!placement.anchor_hidden);
    }
}

#[test]
fn computed_offsets_follow_the_official_positioner_through_flips_and_resize() {
    use std::cell::RefCell;
    let profiles: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/anchored-offsets-browser.json"
    ))
    .unwrap();
    for profile in profiles {
        let requested = Position {
            side: side(profile["side"].as_str().unwrap()),
            align: align(profile["align"].as_str().unwrap()),
            ..Position::default()
        };
        let direction = if profile["dir"] == "rtl" {
            Direction::Rtl
        } else {
            Direction::Ltr
        };
        let arrow_size = if profile["kind"] == "tooltip" {
            (10.0, 10.0)
        } else {
            (0.0, 0.0)
        };
        for phase in profile["phases"].as_array().unwrap() {
            let value = |field: &str, i| phase[field][i].as_f64().unwrap();
            let anchor = AnchorRect {
                x: value("anchor", 0_usize),
                y: value("anchor", 1_usize),
                width: value("anchor", 2_usize),
                height: value("anchor", 3_usize),
            };
            let size = (value("position", 2_usize), value("position", 3_usize));
            let seen = Rc::new(RefCell::new(Vec::new()));
            let record = seen.clone();
            let offsets = PositionOffsets::default()
                .with_side(move |context| {
                    record.borrow_mut().push(context);
                    let (base, anchor) = match context.side {
                        Side::Top => (2.0, context.anchor.height),
                        Side::Bottom => (8.0, context.anchor.height),
                        Side::Left => (-3.0, context.anchor.width),
                        Side::Right => (11.0, context.anchor.width),
                        Side::InlineStart => (4.0, context.anchor.width),
                        Side::InlineEnd => (10.0, context.anchor.width),
                    };
                    base + anchor / 4.0
                })
                .with_align(|context| {
                    let extent = if context.side.vertical() {
                        context.positioner.width
                    } else {
                        context.positioner.height
                    };
                    extent / 8.0
                        + if context.align == Align::End {
                            -3.0
                        } else {
                            2.0
                        }
                });
            let result = ResolveInput {
                anchor,
                inline: None,
                size,
                viewport: (328.0, 234.0),
                position: requested,
                direction,
                flow: direction,
                arrow: ArrowGeometry {
                    size: arrow_size,
                    client: size,
                },
                collision: Collision::Popup,
                offsets: Some(&offsets),
                preferred_side: None,
            }
            .resolve()
            .unwrap()
            .placement;
            let description = (
                &profile["kind"],
                &profile["dir"],
                requested,
                &phase["phase"],
            );
            let expected_side = side(phase["side"].as_str().unwrap());
            let expected_align = align(phase["align"].as_str().unwrap());
            assert_eq!(
                result.rendered_side(requested.side, direction),
                expected_side,
                "{description:?}"
            );
            assert_eq!(result.align, expected_align, "{description:?}");
            assert_eq!(
                ((result.x + 0.5).floor(), (result.y + 0.5).floor()),
                (value("position", 0_usize), value("position", 1_usize)),
                "{description:?}"
            );
            let seen = seen.borrow();
            assert_eq!(
                (seen[0].side, seen[0].align),
                (requested.side, requested.align)
            );
            assert!(
                seen.contains(&OffsetContext {
                    side: expected_side,
                    align: expected_align,
                    anchor: (anchor.width, anchor.height).into(),
                    positioner: size.into(),
                }),
                "{description:?}: {seen:?}"
            );
        }
    }
}

#[test]
fn optional_offsets_override_only_their_axis_and_reject_nonfinite_values() {
    let anchor = AnchorRect {
        x: 120.0,
        y: 80.0,
        width: 24.0,
        height: 16.0,
    };
    let position = Position {
        side_offset: 8.0,
        align_offset: 6.0,
        ..Position::default()
    };
    let solve = |offsets| {
        ResolveInput {
            anchor,
            inline: None,
            size: (80.0, 42.0),
            viewport: (328.0, 234.0),
            position,
            direction: Direction::Ltr,
            flow: Direction::Ltr,
            arrow: ArrowGeometry {
                size: (0.0, 0.0),
                client: (80.0, 42.0),
            },
            collision: Collision::Popup,
            offsets,
            preferred_side: None,
        }
        .resolve()
    };
    let regular = solve(None).unwrap().placement;
    let side = PositionOffsets::default().with_side(|ctx| -ctx.anchor.height / 2.0);
    let shifted = solve(Some(&side)).unwrap().placement;
    assert_eq!((shifted.x, shifted.y), (regular.x, regular.y - 16.0));
    assert_eq!(shifted.origin.1, 8.0);
    let invalid = PositionOffsets::default().with_align(|_| f64::NAN);
    assert_eq!(solve(Some(&invalid)), Err(GeometryError::InvalidInput));
}

#[test]
fn measured_menu_offsets_match_browser_flips_and_available_height() {
    let profiles: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/menu-offsets-browser.json"
    ))
    .unwrap();
    for profile in profiles {
        let kind = profile["kind"].as_str().unwrap();
        let (side_requested, collision) = match kind {
            "context" => (Side::Right, Collision::ContextMenu),
            "submenu" => (Side::Right, Collision::Popup),
            _ => (Side::Bottom, Collision::Dropdown),
        };
        let direction = if profile["dir"] == "rtl" {
            Direction::Rtl
        } else {
            Direction::Ltr
        };
        let mut cap = f64::INFINITY;
        for phase in profile["phases"].as_array().unwrap() {
            let index = phase["phase"].as_f64().unwrap();
            let field = |name: &str, i: usize| phase[name][i].as_f64().unwrap();
            let width = field("popup", 2);
            let natural_height = field("body", 3) + 8.0;
            let mut height = natural_height.min(cap);
            let anchor = AnchorRect {
                x: field("anchor", 0),
                y: field("anchor", 1),
                width: field("anchor", 2),
                height: field("anchor", 3),
            };
            let offsets = PositionOffsets::default()
                .with_side(move |context| {
                    let base = match context.side {
                        Side::Top => 4.0,
                        Side::Bottom => 7.0,
                        Side::Left | Side::InlineStart => 9.0,
                        _ => 5.0,
                    };
                    base + context.positioner.height / 8.0 + index
                })
                .with_align(|context| {
                    context.positioner.width / 16.0
                        + if context.align == Align::End {
                            2.0
                        } else {
                            4.0
                        }
                });
            let mut flip = FlipTrace::default();
            let result = (0..64)
                .find_map(|_| {
                    let result = ResolveInput {
                        anchor,
                        inline: None,
                        size: (width, height),
                        viewport: (328.0, 234.0),
                        position: Position {
                            side: side_requested,
                            align: Align::Start,
                            ..Default::default()
                        },
                        direction,
                        flow: direction,
                        arrow: ArrowGeometry {
                            size: (0.0, 0.0),
                            client: (width.round(), height.round()),
                        },
                        collision,
                        offsets: Some(&offsets),
                        preferred_side: None,
                    }
                    .resolve_with_flip(&mut flip)
                    .unwrap();
                    cap = result.available_height;
                    // The tracked values are authored CSS boxes with 1/64px layout units.
                    let next = (natural_height.min(cap) * 64.0).floor() / 64.0;
                    let settled = height == next;
                    height = next;
                    settled.then_some(result)
                })
                .unwrap_or_else(|| {
                    panic!("{kind} {direction:?} phase {index}: menu did not settle")
                });
            let label = (kind, direction, index);
            assert_eq!(
                result.placement.side,
                side(phase["side"].as_str().unwrap()),
                "{label:?}"
            );
            assert_eq!(
                result.placement.align,
                align(phase["align"].as_str().unwrap()),
                "{label:?}"
            );
            assert_eq!(
                (
                    (result.placement.x + 0.5).floor(),
                    (result.placement.y + 0.5).floor()
                ),
                (field("popup", 0), field("popup", 1)),
                "{label:?}"
            );
            let expected_height = phase["availableHeight"].as_f64().unwrap();
            assert!(
                (result.available_height - expected_height).abs() < 0.025,
                "{label:?}: {} != {expected_height}",
                result.available_height
            );
        }
    }
}
