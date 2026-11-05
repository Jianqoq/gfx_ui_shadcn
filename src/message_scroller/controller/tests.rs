use super::super::geometry::{BlockPadding, ScrollAlign};
use super::*;
fn row(key: u64, top: f64, height: f64, anchor: bool) -> Row<u64> {
    Row {
        key,
        message_id: Some(key.to_string()),
        top,
        height,
        scroll_anchor: anchor,
    }
}
fn frame(rows: Vec<Row<u64>>, top: f64) -> Layout<u64> {
    let mut layout = Layout {
        viewport_height: 200.,
        scroll_height: 0.,
        scroll_top: top,
        padding: BlockPadding {
            start: 12.,
            end: 12.,
        },
        spacer_mounted: true,
        row_gap: 8.,
        rows,
    };
    layout.scroll_height = layout.content_bottom().max(layout.viewport_height);
    layout
}
pub(super) fn apply<K: Clone + Eq + Hash>(
    model: &mut Controller<K>,
    request: Option<ScrollRequest>,
) -> f64 {
    let Some(layout) = model.layout() else {
        return 0.;
    };
    // Simulate settled native measurement without mutating the controller's private layout.
    // Production installs the spacer, measures physical overflow, then reports that extent.
    let scroll_height = (layout.content_bottom() + model.tail_height()).max(layout.viewport_height);
    let maximum = (scroll_height - layout.viewport_height).max(0.);
    let top = request
        .map_or(layout.scroll_top, |request| match request.target {
            Target::Start => 0.,
            Target::End => maximum,
            Target::Position(top) => top,
        })
        .clamp(0., maximum);
    model.sync_scroll(top, scroll_height, false).unwrap();
    top
}
fn update(model: &mut Controller<u64>, layout: Layout<u64>, change: Change) -> f64 {
    let effect = model.reconcile(layout, change, true, |_| None).unwrap();
    apply(model, effect)
}
#[test]
fn defaults_are_manual_end_and_empty_opening_remains_deferred() {
    let mut model = Controller::<u64>::new(Options::default()).unwrap();
    assert_eq!(model.mode(), Mode::FreeScrolling);
    assert!(model.pending_default());
    assert_eq!(update(&mut model, frame(vec![], 0.), Change::Content), 0.);
    assert!(!model.pending_default());
    assert_eq!(
        update(
            &mut model,
            frame(vec![row(1, 12., 500., false)], 0.),
            Change::Content
        ),
        324.
    );
    assert!(!model.pending_default());
    assert_eq!(model.mode(), Mode::FreeScrolling);
}
#[test]
fn all_three_opening_positions_and_short_last_anchor_follow_source() {
    for (opening, rows, expected, mode) in [
        (
            Opening::Start,
            vec![row(1, 12., 600., false)],
            0.,
            Mode::FreeScrolling,
        ),
        (
            Opening::End,
            vec![row(1, 12., 600., false)],
            424.,
            Mode::FreeScrolling,
        ),
        (
            Opening::LastAnchor,
            vec![row(1, 12., 600., false)],
            424.,
            Mode::FreeScrolling,
        ),
        (
            Opening::LastAnchor,
            vec![row(1, 12., 500., false), row(2, 520., 50., true)],
            382.,
            Mode::FreeScrolling,
        ),
        (
            Opening::LastAnchor,
            vec![row(1, 12., 200., false), row(2, 220., 400., true)],
            144.,
            Mode::AnchoredToMessage,
        ),
    ] {
        let mut model = Controller::new(Options {
            opening,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(
            update(&mut model, frame(rows, 0.), Change::Content),
            expected
        );
        assert_eq!(model.mode(), mode);
    }
}
#[test]
fn explicit_queued_jump_precedes_opening_and_stale_unregistration() {
    let mut model = Controller::new(Options::default()).unwrap();
    assert_eq!(
        model
            .scroll_to_message("target", ScrollOptions::default(), |_| None)
            .unwrap(),
        Command::Queued
    );
    assert!(!model.pending_default());
    model.register("target", 1);
    model.register("target", 2);
    model.unregister("target", &1);
    assert_eq!(
        update(
            &mut model,
            frame(
                vec![row(1, 12., 100., false), row(2, 120., 400., false)],
                0.
            ),
            Change::Content
        ),
        108.
    );
    assert_eq!(model.mode(), Mode::SettlingJump);
    assert!(model.pending.is_none());
    let previous = model.layout().unwrap().clone();
    assert_eq!(
        model
            .scroll_to_message("absent", ScrollOptions::default(), |_| None)
            .unwrap(),
        Command::Rejected
    );
    assert_eq!(model.layout(), Some(&previous));
}
#[test]
fn nested_registered_target_is_resolved_without_counting_it_as_a_direct_row() {
    let mut model = Controller::new(Options::default()).unwrap();
    model.register("nested", 99);
    assert_eq!(
        model
            .scroll_to_message("nested", ScrollOptions::default(), |_| None)
            .unwrap(),
        Command::Queued
    );
    update(
        &mut model,
        frame(vec![row(1, 12., 600., false)], 0.),
        Change::Content,
    );
    let request = model
        .flush_pending(|key| (*key == 99).then(|| row(99, 220., 20., false)))
        .unwrap();
    assert_eq!(apply(&mut model, request), 208.);
    assert_eq!(model.previous_count, 1);
    assert_eq!(model.previous_first, Some(1));
}
#[test]
fn prepend_preserves_the_full_viewport_anchor_and_native_anchoring_is_a_no_op() {
    for native_anchored in [false, true] {
        let mut model = Controller::new(Options {
            opening: Opening::Start,
            ..Default::default()
        })
        .unwrap();
        update(
            &mut model,
            frame(
                vec![row(1, 12., 100., false), row(2, 120., 400., false)],
                0.,
            ),
            Change::Content,
        );
        model
            .sync_scroll(50., model.layout().unwrap().scroll_height, false)
            .unwrap();
        let rows = vec![
            row(3, 12., 48., true),
            row(1, 68., 100., false),
            row(2, 176., 400., false),
        ];
        let request = model
            .reconcile(
                frame(rows, if native_anchored { 106. } else { 50. }),
                Change::Content,
                true,
                |_| None,
            )
            .unwrap();
        assert_eq!(request.is_none(), native_anchored);
        assert_eq!(apply(&mut model, request), 106.);
        assert_eq!(model.layout().unwrap().rows[1].top - 106., -38.);
        assert_eq!(model.mode(), Mode::FreeScrolling);
    }
}
#[test]
fn disabling_prepend_preservation_allows_normal_append_anchor_reconciliation() {
    let mut model = Controller::new(Options {
        auto_scroll: true,
        ..Default::default()
    })
    .unwrap();
    update(
        &mut model,
        frame(vec![row(1, 12., 400., false)], 0.),
        Change::Content,
    );
    let request = model
        .reconcile(
            frame(
                vec![row(2, 12., 100., false), row(1, 120., 400., false)],
                224.,
            ),
            Change::Content,
            false,
            |_| None,
        )
        .unwrap();
    assert_eq!(apply(&mut model, request), 332.);
}
#[test]
fn user_intent_releases_follow_and_appending_away_does_not_pull_the_reader() {
    let mut model = Controller::new(Options {
        auto_scroll: true,
        ..Default::default()
    })
    .unwrap();
    update(
        &mut model,
        frame(vec![row(1, 12., 400., false)], 0.),
        Change::Content,
    );
    model.user_scroll_intent();
    model
        .sync_scroll(100., model.layout().unwrap().scroll_height, false)
        .unwrap();
    assert_eq!(model.mode(), Mode::FreeScrolling);
    assert_eq!(
        update(
            &mut model,
            frame(
                vec![row(1, 12., 400., false), row(2, 420., 100., false)],
                100.
            ),
            Change::Content
        ),
        100.
    );
    assert!(model.scrollable().end);
    let request = model.scroll_to_end(Behavior::Instant);
    assert_eq!(apply(&mut model, request), 332.);
    assert_eq!(model.mode(), Mode::FollowingBottom);
}
#[test]
fn growth_does_not_release_follow_but_unprogrammed_upward_scroll_does() {
    for autoscrolling in [false, true] {
        let mut model = Controller::new(Options {
            auto_scroll: true,
            ..Default::default()
        })
        .unwrap();
        update(
            &mut model,
            frame(vec![row(1, 12., 400., false)], 0.),
            Change::Content,
        );
        assert_eq!(
            update(
                &mut model,
                frame(vec![row(1, 12., 600., false)], 224.),
                Change::Resize
            ),
            424.
        );
        assert_eq!(model.mode(), Mode::FollowingBottom);
        assert!(!model.scrollable().end);
        model
            .sync_scroll(200., model.layout().unwrap().scroll_height, autoscrolling)
            .unwrap();
        assert_eq!(
            model.mode(),
            if autoscrolling {
                Mode::FollowingBottom
            } else {
                Mode::FreeScrolling
            }
        );
        assert_eq!(model.scrollable().end, !autoscrolling);
    }
}
#[test]
fn single_anchor_holds_a_turn_and_multiple_new_anchors_keep_live_follow() {
    for count in [1, 2] {
        let mut model = Controller::new(Options {
            auto_scroll: true,
            ..Default::default()
        })
        .unwrap();
        update(
            &mut model,
            frame(vec![row(1, 12., 400., false)], 0.),
            Change::Content,
        );
        let mut rows = vec![row(1, 12., 400., false), row(2, 420., 40., true)];
        if count == 2 {
            rows.push(row(3, 468., 40., true));
        }
        let top = update(&mut model, frame(rows, 224.), Change::Content);
        assert_eq!(top, if count == 1 { 344. } else { 320. });
        assert_eq!(
            model.mode(),
            if count == 1 {
                Mode::AnchoredToMessage
            } else {
                Mode::FollowingBottom
            }
        );
        assert_eq!(model.tail_height(), if count == 1 { 72. } else { 0. });
    }
}
#[test]
fn only_a_positive_to_zero_tail_transition_hands_an_anchor_back_to_follow() {
    let mut model = Controller::new(Options {
        auto_scroll: true,
        ..Default::default()
    })
    .unwrap();
    update(
        &mut model,
        frame(vec![row(1, 12., 400., false)], 0.),
        Change::Content,
    );
    update(
        &mut model,
        frame(
            vec![row(1, 12., 400., false), row(2, 420., 40., true)],
            224.,
        ),
        Change::Content,
    );
    assert_eq!(model.tail_height(), 72.);
    assert_eq!(
        update(
            &mut model,
            frame(
                vec![row(1, 12., 400., false), row(2, 420., 200., true)],
                344.
            ),
            Change::Resize
        ),
        432.
    );
    assert_eq!(model.mode(), Mode::FollowingBottom);
    // A tall anchor starts with no tail. It must remain anchored on subsequent resize.
    update(
        &mut model,
        frame(
            vec![
                row(1, 12., 400., false),
                row(2, 420., 200., true),
                row(3, 628., 400., true),
            ],
            432.,
        ),
        Change::Content,
    );
    assert_eq!(model.mode(), Mode::AnchoredToMessage);
    assert_eq!(model.tail_height(), 0.);
    assert_eq!(
        update(
            &mut model,
            frame(
                vec![
                    row(1, 12., 400., false),
                    row(2, 420., 200., true),
                    row(3, 628., 500., true)
                ],
                552.
            ),
            Change::Resize
        ),
        552.
    );
    assert_eq!(model.mode(), Mode::AnchoredToMessage);
}
#[test]
fn same_count_anchor_changes_use_element_identity_and_do_not_repeat_handled_turns() {
    let mut model = Controller::new(Options::default()).unwrap();
    update(
        &mut model,
        frame(vec![row(1, 12., 400., false), row(2, 420., 40., false)], 0.),
        Change::Content,
    );
    update(
        &mut model,
        frame(
            vec![row(1, 12., 400., false), row(2, 420., 40., true)],
            272.,
        ),
        Change::Content,
    );
    assert_eq!(model.mode(), Mode::AnchoredToMessage);
    model.user_scroll_intent();
    model
        .sync_scroll(100., model.layout().unwrap().scroll_height, false)
        .unwrap();
    assert_eq!(
        update(
            &mut model,
            frame(
                vec![row(1, 12., 400., false), row(2, 420., 40., true)],
                100.
            ),
            Change::Content
        ),
        100.
    );
    assert_eq!(model.mode(), Mode::FreeScrolling);
    update(
        &mut model,
        frame(
            vec![row(1, 12., 400., false), row(3, 420., 40., true)],
            100.,
        ),
        Change::Content,
    );
    assert_eq!(model.mode(), Mode::AnchoredToMessage);
    model.retire(&2);
    assert!(!model.handled.contains(&2));
}
#[test]
fn explicit_jump_is_not_rearmed_at_the_end_and_any_user_intent_releases_it() {
    let mut model = Controller::new(Options {
        auto_scroll: true,
        ..Default::default()
    })
    .unwrap();
    model.register("last", 2);
    update(
        &mut model,
        frame(vec![row(1, 12., 400., false), row(2, 420., 40., false)], 0.),
        Change::Content,
    );
    let Command::Scroll(request) = model
        .scroll_to_message(
            "last",
            ScrollOptions {
                align: ScrollAlign::End,
                ..Default::default()
            },
            |_| None,
        )
        .unwrap()
    else {
        panic!()
    };
    apply(&mut model, Some(request));
    assert_eq!(model.mode(), Mode::SettlingJump);
    model.user_scroll_intent();
    assert_eq!(model.mode(), Mode::FreeScrolling);
}
#[test]
fn invalid_updates_and_targets_leave_existing_state_untouched() {
    let mut model = Controller::new(Options::default()).unwrap();
    update(&mut model, frame(vec![], 0.), Change::Content);
    model
        .scroll_to_message("nested", ScrollOptions::default(), |_| None)
        .unwrap();
    model.register("nested", 99);
    let previous = model.layout().unwrap().clone();
    let invalid = row(99, f64::NAN, 10., false);
    assert!(
        model
            .reconcile(
                frame(vec![row(1, 12., 600., false)], 0.),
                Change::Content,
                true,
                |_| Some(invalid.clone())
            )
            .is_err()
    );
    assert_eq!(model.layout(), Some(&previous));
    assert_eq!(model.previous_count, 0);
    let options = model.options();
    assert!(
        model
            .set_options(Options {
                scroll_margin: f64::NAN,
                ..options
            })
            .is_err()
    );
    assert_eq!(model.options(), options);
    assert!(
        model
            .sync_scroll(f64::NAN, model.layout().unwrap().scroll_height, false)
            .is_err()
    );
    assert_eq!(model.layout(), Some(&previous));
    for height in [-1., f64::NAN, f64::INFINITY] {
        assert!(model.sync_scroll(100., height, false).is_err());
        assert_eq!(model.layout(), Some(&previous));
    }
    assert!(
        model
            .scroll_to_message(
                "nested",
                ScrollOptions {
                    margin: Some(f64::INFINITY),
                    ..Default::default()
                },
                |_| None
            )
            .is_err()
    );
}
#[test]
fn changing_opening_reapplies_once_without_hiding_an_already_visible_viewport() {
    let mut model = Controller::new(Options::default()).unwrap();
    update(
        &mut model,
        frame(vec![row(1, 12., 400., false)], 0.),
        Change::Content,
    );
    let request = model
        .set_options(Options {
            opening: Opening::Start,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(apply(&mut model, request), 0.);
    assert!(!model.pending_default());
    assert!(model.set_options(model.options()).unwrap().is_none());
}

#[test]
fn half_pixel_rounding_drift_does_not_masquerade_as_user_scroll_away() {
    let mut model = Controller::new(Options {
        auto_scroll: true,
        ..Default::default()
    })
    .unwrap();
    update(
        &mut model,
        frame(vec![row(1, 12., 600., false)], 0.),
        Change::Content,
    );
    // Grow without a follow effect being applied yet; a delayed commit sees the real gap.
    let _delayed_follow = model
        .reconcile(
            frame(vec![row(1, 12., 700., false)], 424.),
            Change::Resize,
            true,
            |_| None,
        )
        .unwrap();
    model
        .sync_scroll(423.5, model.layout().unwrap().scroll_height, false)
        .unwrap();
    assert_eq!(model.mode(), Mode::FollowingBottom);
    model
        .sync_scroll(422.999, model.layout().unwrap().scroll_height, false)
        .unwrap();
    assert_eq!(model.mode(), Mode::FreeScrolling);
}
#[test]
fn native_scroll_sync_must_not_keep_the_pre_spacer_scroll_extent() {
    let mut model = Controller::new(Options::default()).unwrap();
    model.register("last", 2);
    update(
        &mut model,
        frame(vec![row(1, 12., 400., false), row(2, 420., 40., false)], 0.),
        Change::Content,
    );
    let Command::Scroll(_) = model
        .scroll_to_message("last", ScrollOptions::default(), |_| None)
        .unwrap()
    else {
        panic!()
    };
    // The native viewport has now installed the requested 136px tail and clamped to 408.
    // Reporting the physical position must also replace the old 472px scroll extent.
    model.sync_scroll(408., 608., false).unwrap();
    assert_eq!(model.layout().unwrap().scroll_height, 608.);
    assert_eq!(model.layout().unwrap().maximum_scroll_top(), 408.);
}

#[test]
fn passive_attribute_observation_does_not_rearm_follow_or_fire_a_resize_command() {
    let mut model = Controller::new(Options {
        auto_scroll: true,
        ..Default::default()
    })
    .unwrap();
    update(
        &mut model,
        frame(vec![row(1, 12., 400., false)], 0.),
        Change::Content,
    );
    model.user_scroll_intent();
    let mut observed = model.layout().unwrap().clone();
    observed.rows[0].message_id = Some("renamed".into());
    model.observe_layout(observed).unwrap();
    assert_eq!(model.mode(), Mode::FreeScrolling);
    assert_eq!(
        model.layout().unwrap().rows[0].message_id.as_deref(),
        Some("renamed")
    );
    model.clear_layout();
    assert!(model.scroll_to_start(Behavior::Instant).is_none());
    assert!(model.scroll_to_end(Behavior::Instant).is_none());
}
