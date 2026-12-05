use super::*;
fn id(n: u64) -> ElementId {
    ElementId::new(n)
}
#[test]
fn actual_official_pointer_outcomes_match_the_native_guard_and_drag_policy() {
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/select-pointer-browser.json"
    ))
    .unwrap();
    let item = |hit: &serde_json::Value| {
        hit["item"]
            .as_str()
            .filter(|_| hit["disabled"] != true)
            .map(|name| {
                (
                    id(if name == "banana" { 2 } else { 3 }),
                    hit["selected"] == true,
                )
            })
    };
    for case in cases.as_array().unwrap() {
        let now = Instant::now();
        let mut g = Gesture::default();
        g.sync_open(true, now);
        let origin = case["origin"]
            .as_str()
            .map(|name| id(if name == "banana" { 2 } else { 3 }))
            .unwrap_or(id(1));
        g.begin(
            origin,
            case["origin"].is_null(),
            case["start"]["y"].as_f64().unwrap() as f32,
        );
        for p in case["path"].as_array().unwrap() {
            g.moving(p["y"].as_f64().unwrap() as f32, item(&p["hit"]).is_some());
        }
        let b = &case["trigger"];
        let bounds = crate::anchored::AnchorRect {
            x: b["x"].as_f64().unwrap(),
            y: b["y"].as_f64().unwrap(),
            width: b["width"].as_f64().unwrap(),
            height: b["height"].as_f64().unwrap(),
        };
        let end = case["path"]
            .as_array()
            .unwrap()
            .last()
            .unwrap_or(&case["start"]);
        let position = (
            end["x"].as_f64().unwrap() as f32,
            end["y"].as_f64().unwrap() as f32,
        );
        let hit = &case["release"];
        let outside = hit["inTrigger"] != true
            && hit["inPopup"] != true
            && !near_trigger(Some(bounds), position);
        let mut result = g.release(
            origin,
            item(hit),
            outside,
            false,
            now + Duration::from_millis(case["hold"].as_u64().unwrap() + 16),
        );
        // A matching click from the renderer commits a same-row press separately.
        if case["origin"].is_string() && item(hit).is_some_and(|(id, _)| id == origin) {
            assert_eq!(result, Release::None);
            result = Release::Choose(origin);
        }
        let expected = if case["result"]["open"] == true {
            Release::None
        } else if case["result"]["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["reason"] == "cancel-open")
        {
            Release::CancelOpen
        } else {
            Release::Choose(item(hit).unwrap().0)
        };
        assert_eq!(result, expected, "{} {}", case["style"], case["name"]);
    }
}
#[test]
fn release_on_the_pressed_item_is_left_to_the_click_dispatch() {
    let now = Instant::now();
    for cancelled in [false, true] {
        let mut g = Gesture::default();
        g.sync_open(true, now);
        g.begin(id(2), false, 20.);
        assert_eq!(
            g.release(id(2), Some((id(2), true)), false, cancelled, now),
            Release::None
        );
        assert_eq!(
            g.release(
                id(2),
                Some((id(3), false)),
                false,
                false,
                now + Duration::from_secs(1)
            ),
            Release::None
        );
    }
}
#[test]
fn signed_item_only_movement_latches_until_close_and_never_unlocks_selected_items() {
    let now = Instant::now();
    let mut g = Gesture::default();
    g.sync_open(true, now);
    g.begin(id(1), true, 0.);
    g.moving(100., false);
    g.moving(104., true);
    g.moving(100., true);
    assert_eq!(
        g.release(id(1), Some((id(3), false)), false, false, now),
        Release::None
    );
    g.begin(id(1), true, 0.);
    g.moving(8., true);
    g.moving(0., true);
    assert_eq!(
        g.release(id(1), Some((id(2), true)), false, false, now),
        Release::None
    );
    g.begin(id(2), false, 0.);
    assert_eq!(
        g.release(id(2), Some((id(3), false)), false, false, now),
        Release::Choose(id(3))
    );
    g.sync_open(false, now);
    g.sync_open(true, now);
    g.begin(id(1), true, 0.);
    assert_eq!(
        g.release(id(1), Some((id(3), false)), false, false, now),
        Release::None
    );
}
#[test]
fn the_guard_expires_at_400ms_and_canceled_or_foreign_releases_do_not_activate() {
    let now = Instant::now();
    for (delay, expected) in [(399, Release::None), (400, Release::Choose(id(2)))] {
        let mut g = Gesture::default();
        g.sync_open(true, now);
        g.begin(id(1), true, 0.);
        assert_eq!(
            g.release(
                id(9),
                Some((id(2), true)),
                false,
                false,
                now + Duration::from_secs(1)
            ),
            Release::None
        );
        assert_eq!(
            g.release(
                id(1),
                Some((id(2), true)),
                false,
                false,
                now + Duration::from_millis(delay)
            ),
            expected
        );
    }
    let mut g = Gesture::default();
    g.sync_open(true, now);
    g.begin(id(1), true, 0.);
    assert_eq!(
        g.release(
            id(1),
            Some((id(2), true)),
            true,
            true,
            now + Duration::from_secs(1)
        ),
        Release::None
    );
}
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
