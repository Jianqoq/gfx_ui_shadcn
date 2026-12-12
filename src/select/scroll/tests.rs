use super::*;

#[test]
fn popup_wheel_claims_a_clamped_tick_and_chains_only_at_the_limit() {
    gfx_ui::testing::with_build_context(|ctx| {
        use gfx_ui::build::Widget;
        let root = gfx_ui::elements::Rect::build(ctx).unwrap();
        let scroll = Scroll::new(ctx, root.id()).unwrap();
        scroll.0.open.set(true);
        scroll.metrics(150.25, 100.);
        assert!(!scroll.wheel(0., -1., true).unwrap());
        assert!(!scroll.wheel(1., 0., false).unwrap());
        assert_eq!(scroll.0.offset.get_val(), 0.);
        assert!(scroll.wheel(-0.5, -1., true).unwrap());
        assert_eq!(scroll.0.offset.get_val(), 40.);
        assert!(scroll.wheel(0., -1., false).unwrap());
        assert_eq!(scroll.0.offset.get_val(), 50.25);
        assert!(!scroll.wheel(0., -1., false).unwrap());
        assert!(scroll.wheel(0., 2., false).unwrap());
        assert_eq!(scroll.0.offset.get_val(), 0.);
        assert!(!scroll.wheel(0., 2., false).unwrap());
        scroll.0.open.set(false);
        assert!(!scroll.wheel(0., -1., false).unwrap());
    });
}

#[test]
fn arrows_advance_one_real_row_including_nonuniform_heights_and_clamp_at_edges() {
    let rows = [
        Row {
            id: gfx_ui::ids::ElementId::new(1),
            top: 28.,
            height: 28.,
        },
        Row {
            id: gfx_ui::ids::ElementId::new(1),
            top: 56.,
            height: 48.,
        },
        Row {
            id: gfx_ui::ids::ElementId::new(1),
            top: 104.,
            height: 28.,
        },
        Row {
            id: gfx_ui::ids::ElementId::new(1),
            top: 132.,
            height: 60.,
        },
    ];
    assert_eq!(arrow_target(&rows, false, 0., 100., 24., 200.), 28.);
    assert_eq!(arrow_target(&rows, true, 80., 100., 24., 200.), 32.);
    assert_eq!(arrow_target(&rows, true, 0., 100., 24., 200.), 0.);
    assert_eq!(arrow_target(&[], false, 0., 100., 24., 200.), 200.);
}
#[test]
fn fractional_scroll_consumption_and_retired_context_are_not_rounded_or_retained() {
    let context = gfx_ui::testing::with_build_context(|ctx| {
        use gfx_ui::build::Widget;
        let root = gfx_ui::elements::Rect::build(ctx).unwrap();
        let s = Scroll::new(ctx, root.id()).unwrap();
        s.0.open.set(true);
        s.metrics(250., 100.);
        assert_eq!(s.move_by(0.125).unwrap(), 0.125);
        assert_eq!(s.0.offset.get_val(), 0.125);
        assert_eq!(s.move_by(200.).unwrap(), 149.875);
        assert!(!s.0.up.get_val());
        assert!(!s.0.down.get_val());
        assert!(s.move_by(f64::NAN).is_err());
        s.metrics(20., 100.);
        assert_eq!(s.0.offset.get_val(), 0.);
        (s.context(), s)
    });
    assert!(!context.1.0.alive.get());
    assert!(!context.1.0.open.get_val());
    gfx_ui::testing::with_build_context(|ctx| assert!(context.0.state(ctx).is_err()));
}

#[test]
fn normal_popup_overflow_does_not_expose_the_unscrollable_list_arrows() {
    gfx_ui::testing::with_build_context(|ctx| {
        use gfx_ui::build::Widget;
        let root = gfx_ui::elements::Rect::build(ctx).unwrap();
        let scroll = Scroll::new(ctx, root.id()).unwrap();
        scroll.0.open.set(true);
        scroll.metrics(250., 100.);
        assert!(!scroll.0.up.get_val());
        assert!(
            !scroll.0.down.get_val(),
            "official nonaligned Select scrolls the popup, while List itself has no overflow"
        );
        scroll.publish(20.);
        assert!(!scroll.0.up.get_val());
        assert!(!scroll.0.down.get_val());
    });
}

#[test]
fn authored_popup_children_follow_popup_overflow_and_stay_fixed_for_list_scrolling() {
    gfx_ui::testing::with_build_context(|ctx| {
        use gfx_ui::{build::Widget, elements::Rect};
        let root = Rect::build(ctx).unwrap();
        let scroll = Scroll::new(ctx, root.id()).unwrap();
        scroll.0.open.set(true);
        scroll.metrics(250., 100.);
        scroll.publish(40.);
        let authored = scroll.popup_matrix();
        assert_eq!(authored.get_val(), Affine::translate((0., -40.)));
        scroll.0.aligned.set(Some(AlignedPlacement {
            x: 0.,
            y: 10.,
            height: 100.,
            scroll: 40.,
            edge: super::super::position::Edge::Top,
            reached_max: true,
        }));
        scroll.publish(40.);
        assert_eq!(scroll.0.matrix.get_val(), Affine::translate((0., -40.)));
        assert_eq!(authored.get_val(), Affine::IDENTITY);
        scroll.0.auto_height.set(true);
        scroll.publish(40.);
        assert_eq!(authored.get_val(), Affine::translate((0., -40.)));
    });
}

#[test]
fn arrow_visibility_uses_one_pixel_edge_tolerance_without_rounding_the_offset() {
    gfx_ui::testing::with_build_context(|ctx| {
        use gfx_ui::build::Widget;
        let root = gfx_ui::elements::Rect::build(ctx).unwrap();
        let scroll = Scroll::new(ctx, root.id()).unwrap();
        scroll.0.open.set(true);
        scroll.0.aligned.set(Some(AlignedPlacement {
            x: 0.,
            y: 10.,
            height: 100.,
            scroll: 0.,
            edge: super::super::position::Edge::Top,
            reached_max: true,
        }));
        scroll.metrics(250., 100.);
        for (offset, up, down) in [
            (0.125, false, true),
            (1., false, true),
            (1.125, true, true),
            (149., true, false),
            (148.875, true, true),
            (150., true, false),
        ] {
            scroll.publish(offset);
            assert_eq!(
                scroll.0.offset.get_val(),
                offset,
                "logical scrolling must stay fractional"
            );
            assert_eq!(
                (scroll.0.up.get_val(), scroll.0.down.get_val()),
                (up, down),
                "source edge visibility at offset {offset}"
            );
        }
    });
}

#[test]
fn retained_arrow_dispatch_clears_highlight_and_normalizes_only_its_own_scroller() {
    gfx_ui::testing::with_build_context(|ctx| {
        use gfx_ui::{build::Widget, elements::Rect};
        let root = Rect::build(ctx).unwrap();
        let scroll = Scroll::new(ctx, root.id()).unwrap();
        let clears = Rc::new(Cell::new(0));
        let count = clears.clone();
        scroll
            .0
            .clear_active
            .replace(Some(Rc::new(move || count.set(count.get() + 1))));
        scroll.0.open.set(true);
        scroll.metrics(250., 100.);
        scroll.publish(60.);
        assert!(!scroll.step(true, 28.).unwrap());
        assert_eq!(
            scroll.0.offset.get_val(),
            60.,
            "the arrow belongs to List, whose height is natural"
        );
        assert_eq!(clears.get(), 1);

        scroll.0.aligned.set(Some(AlignedPlacement {
            x: 0.,
            y: 10.,
            height: 100.,
            scroll: 0.5,
            edge: super::super::position::Edge::Top,
            reached_max: true,
        }));
        scroll.publish(0.5);
        assert!(!scroll.0.up.get_val());
        assert!(!scroll.step(true, 28.).unwrap());
        assert_eq!(
            scroll.0.offset.get_val(),
            0.,
            "an invisible retained up arrow normalizes its List edge"
        );
        assert_eq!(clears.get(), 2);
        assert!(
            scroll.step(false, 42.).unwrap(),
            "an open list can register its first rows before the next step"
        );
        assert_eq!(
            scroll.0.offset.get_val(),
            0.,
            "a timer must not jump to the far edge without a row target"
        );
        assert_eq!(clears.get(), 3);
    });
}

#[test]
fn arrow_targets_match_all_captured_official_up_and_down_steps() {
    let source: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/select-scroll-browser.json"
    ))
    .unwrap();
    let mut count = 0;
    for spec in source
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["aligned"] == true)
    {
        let rows: Vec<Row> = spec["initial"]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| Row {
                id: gfx_ui::ids::ElementId::new(1),
                top: r["top"].as_f64().unwrap(),
                height: r["height"].as_f64().unwrap(),
            })
            .collect();
        assert_eq!(rows.len(), 60);
        let mut before = &spec["initial"];
        for (up, phase) in [(false, "steps"), (true, "upSteps")] {
            for step in spec[phase].as_array().unwrap() {
                let height = before["listHeight"].as_f64().unwrap();
                let actual = arrow_target(
                    &rows,
                    up,
                    before["scroll"].as_f64().unwrap(),
                    height,
                    24.,
                    before["listContent"].as_f64().unwrap() - height,
                );
                assert_eq!(
                    actual,
                    step["scroll"].as_f64().unwrap(),
                    "{} selected={} {phase} from {}",
                    spec["style"],
                    spec["selection"],
                    before["scroll"]
                );
                before = step;
                count += 1;
            }
        }
    }
    assert_eq!(count, 64);
}

#[test]
fn nearest_reveal_preserves_visible_and_oversized_spanning_rows() {
    for (row, offset, height, expected) in [
        (
            Row {
                id: gfx_ui::ids::ElementId::new(1),
                top: 300.,
                height: 20.,
            },
            100.,
            100.,
            220.,
        ),
        (
            Row {
                id: gfx_ui::ids::ElementId::new(1),
                top: 80.,
                height: 20.,
            },
            100.,
            100.,
            80.,
        ),
        (
            Row {
                id: gfx_ui::ids::ElementId::new(1),
                top: 0.,
                height: 200.,
            },
            50.,
            100.,
            50.,
        ),
        (
            Row {
                id: gfx_ui::ids::ElementId::new(1),
                top: 0.,
                height: 200.,
            },
            250.,
            100.,
            100.,
        ),
        (
            Row {
                id: gfx_ui::ids::ElementId::new(1),
                top: 300.,
                height: 200.,
            },
            100.,
            100.,
            300.,
        ),
        (
            Row {
                id: gfx_ui::ids::ElementId::new(1),
                top: 100.,
                height: 20.,
            },
            100.,
            100.,
            100.,
        ),
        (
            Row {
                id: gfx_ui::ids::ElementId::new(1),
                top: 300.,
                height: 20.,
            },
            0.,
            0.,
            300.,
        ),
    ] {
        assert_eq!(
            crate::scroll_geometry::nearest_scroll_offset(row.top, row.height, offset, height),
            expected
        );
    }
}

#[test]
fn reveal_uses_stable_item_identity_and_unscrolled_rows_across_successive_scrolls() {
    gfx_ui::testing::with_build_context(|ctx| {
        use gfx_ui::build::Widget;
        let root = gfx_ui::elements::Rect::build(ctx).unwrap();
        let scroll = Scroll::new(ctx, root.id()).unwrap();
        scroll.0.open.set(true);
        scroll.metrics(1000., 100.);
        let first = ElementId::new(101);
        let last = ElementId::new(102);
        scroll.0.rows.replace(vec![
            Row {
                id: first,
                top: 28.,
                height: 28.,
            },
            Row {
                id: last,
                top: 868.,
                height: 28.,
            },
        ]);
        assert_eq!(scroll.reveal(last).unwrap(), 796.);
        assert_eq!(scroll.0.offset.get_val(), 796.);
        assert_eq!(scroll.reveal(first).unwrap(), -768.);
        assert_eq!(scroll.0.offset.get_val(), 28.);
        assert_eq!(scroll.reveal(ElementId::new(999)).unwrap(), 0.);
        assert_eq!(scroll.0.offset.get_val(), 28.);
    });
}

#[test]
fn natural_height_popup_scrolls_without_list_arrows_or_positioner_growth() {
    gfx_ui::testing::with_build_context(|ctx| {
        use gfx_ui::build::Widget;
        let root = gfx_ui::elements::Rect::build(ctx).unwrap();
        let scroll = Scroll::new(ctx, root.id()).unwrap();
        scroll.0.open.set(true);
        scroll.0.aligned.set(Some(AlignedPlacement {
            x: 10.,
            y: 200.,
            height: 100.,
            scroll: 0.,
            edge: crate::select::position::Edge::Bottom,
            reached_max: false,
        }));
        scroll.0.auto_height.set(true);
        scroll.0.viewport.set(400.);
        scroll.metrics(500., 100.);
        assert_eq!(scroll.move_by(50.).unwrap(), 50.);
        let placement = scroll.0.aligned.get().unwrap();
        assert_eq!(
            (placement.y, placement.height, placement.scroll),
            (200., 100., 50.)
        );
        assert!(!scroll.0.up.get_val() && !scroll.0.down.get_val());
    });
}
