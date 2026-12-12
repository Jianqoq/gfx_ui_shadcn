use super::*;
use crate::{data::Reading, theme::Theme};
use gfx_ui::{
    build::Widget, elements::Rect, layout::StyleExt, prelude::*, testing::with_build_context,
};

#[test]
fn viewport_wheel_claims_a_whole_tick_even_when_motion_stops_at_an_edge() {
    with_build_context(|ctx| {
        let mut area = ScrollArea::<Rect>::build(ctx).unwrap();
        area.width(px(200.)).height(px(100.));
        area.content_mut().width(px(400.)).height(px(500.));
        area.configure(ctx, &Theme::default(), ScrollAreaProps::default())
            .unwrap();
        crate::test_frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        let view = area.context();
        view.scroll_to(190., 395.).unwrap();
        // The ten pixels still available on X must not leak a Y move to the parent.
        assert!(view.viewport_wheel(0., -1., true).unwrap());
        assert_eq!(view.snapshot().unwrap().offset, (200., 395.));
        assert!(!view.viewport_wheel(0., -1., true).unwrap());
        assert!(view.viewport_wheel(0., -1., false).unwrap());
        assert_eq!(view.snapshot().unwrap().offset, (200., 400.));
        assert!(!view.viewport_wheel(0., -1., false).unwrap());
        // A physical two-axis wheel retains both axes even with Shift held.
        assert!(view.viewport_wheel(0.5, 1., true).unwrap());
        assert_eq!(view.snapshot().unwrap().offset, (180., 360.));
        // Programmatic deltas report the actual displacement in content pixels.
        assert_eq!(view.scroll_by(50., 60.).unwrap(), (20., 40.));
    });
}

#[test]
fn official_slots_and_overflow_attributes_follow_the_rendered_parts_and_boundaries() {
    with_build_context(|ctx| {
        let mut area = ScrollArea::<Rect>::build(ctx).unwrap();
        area.width(px(200.)).height(px(100.));
        area.content_mut().width(px(400.)).height(px(500.));
        area.configure(
            ctx,
            &Theme::default(),
            ScrollAreaProps {
                horizontal_scrollbar: true,
                ..Default::default()
            },
        )
        .unwrap();
        let reading = Reading::new(
            ctx,
            std::rc::Rc::downgrade(&area.get_base().get_redraw_signal()),
        );
        crate::test_frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        for (id, slot) in [
            (area.id(), "scroll-area"),
            (area.inner.viewport.id(), "scroll-area-viewport"),
            (area.inner.vertical.id(), "scroll-area-scrollbar"),
            (area.inner.horizontal.id(), "scroll-area-scrollbar"),
            (area.inner.vertical.thumb().id(), "scroll-area-thumb"),
            (area.inner.horizontal.thumb().id(), "scroll-area-thumb"),
        ] {
            assert!(
                reading.matches(ctx, id, "slot", slot),
                "missing official slot {slot}"
            );
        }
        for (x, y, start) in [(0., 0., false), (200., 400., true)] {
            area.context().scroll_to(x, y).unwrap();
            crate::test_frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
            for id in [
                area.id(),
                area.inner.viewport.id(),
                area.inner.vertical.id(),
                area.inner.horizontal.id(),
            ] {
                assert!(reading.matches(ctx, id, "has-overflow-x", ""));
                assert!(reading.matches(ctx, id, "has-overflow-y", ""));
                assert_eq!(reading.contains(ctx, id, "overflow-x-start"), start);
                assert_eq!(reading.contains(ctx, id, "overflow-y-start"), start);
                assert_eq!(reading.contains(ctx, id, "overflow-x-end"), !start);
                assert_eq!(reading.contains(ctx, id, "overflow-y-end"), !start);
                assert!(!reading.contains(ctx, id, "corner-hidden"));
                assert!(!reading.contains(ctx, id, "hovering"));
                assert!(!reading.contains(ctx, id, "scrolling"));
            }
        }
        for (bar, orientation) in [
            (&area.inner.vertical, "vertical"),
            (&area.inner.horizontal, "horizontal"),
        ] {
            assert!(reading.matches(ctx, bar.id(), "orientation", orientation));
            assert!(reading.matches(ctx, bar.thumb().id(), "orientation", orientation));
            assert!(!reading.contains(ctx, bar.thumb().id(), "has-overflow-x"));
        }
        assert!(!reading.contains(ctx, area.inner.corner.id(), "slot"));
        assert!(!reading.contains(ctx, area.inner.corner.id(), "orientation"));
    });
}

#[test]
fn caller_slots_keep_priority_and_overflow_attributes_follow_viewport_measurement() {
    use crate::data::{Attributes, DataAttributes};
    use gfx_ui::var::State;
    with_build_context(|ctx| {
        let mut outer = DataAttributes::<ScrollArea<Rect>>::build(ctx).unwrap();
        outer.root.width(px(200.)).height(px(100.));
        outer.root.content_mut().width(px(400.)).height(px(500.));
        let theme = Theme::default();
        outer
            .root
            .configure(ctx, &theme, Default::default())
            .unwrap();
        outer
            .configure(
                ctx,
                &State::new(Attributes::default().with("slot", "application-scroll")),
            )
            .unwrap();
        let reading = Reading::new(
            ctx,
            std::rc::Rc::downgrade(&outer.get_base().get_redraw_signal()),
        );
        for _ in 0..2 {
            outer
                .root
                .configure(ctx, &theme, Default::default())
                .unwrap();
            crate::test_frames::idle(outer.as_mut(), ctx, (200., 100.)).unwrap();
            assert!(reading.matches(ctx, outer.id(), "slot", "application-scroll"));
            assert!(reading.contains(ctx, outer.id(), "has-overflow-y"));
        }
        outer.root.content_mut().width(px(80.)).height(px(50.));
        crate::test_frames::idle(outer.as_mut(), ctx, (200., 100.)).unwrap();
        assert_eq!(outer.root.context().snapshot().unwrap().maximum(), (0., 0.));
        assert!(reading.contains(ctx, outer.id(), "has-overflow-y"));

        outer.root.height(px(90.));
        crate::test_frames::idle(outer.as_mut(), ctx, (200., 100.)).unwrap();
        assert!(reading.matches(ctx, outer.id(), "slot", "application-scroll"));
        for key in [
            "has-overflow-x",
            "has-overflow-y",
            "overflow-x-start",
            "overflow-x-end",
            "overflow-y-start",
            "overflow-y-end",
        ] {
            assert!(!reading.contains(ctx, outer.id(), key), "stale {key}");
        }
        let context = outer.root.context();
        let id = outer.id();
        outer.drop_widget(ctx).unwrap();
        assert!(!reading.contains(ctx, id, "slot"));
        assert!(context.activity().is_err());
        assert!(context.0.activity.input().is_err());
    });
}
#[test]
fn a_stable_attribute_frame_does_not_republish_the_same_facts() {
    with_build_context(|ctx| {
        let mut area = ScrollArea::<Rect>::build(ctx).unwrap();
        area.width(px(200.)).height(px(100.));
        area.content_mut().width(px(400.)).height(px(500.));
        area.configure(ctx, &Theme::default(), Default::default())
            .unwrap();
        let reading = Reading::new(
            ctx,
            std::rc::Rc::downgrade(&area.get_base().get_redraw_signal()),
        );
        crate::test_frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        let revision = reading.revision();
        crate::test_frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        assert_eq!(reading.revision(), revision);
        area.context().scroll_to(10., 10.).unwrap();
        crate::test_frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        let revision = reading.revision();
        area.context().scroll_to(20., 20.).unwrap();
        crate::test_frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        assert_eq!(
            reading.revision(),
            revision,
            "moving within the same edge states does not rebuild attribute maps"
        );
    });
}

#[test]
fn native_attributes_match_the_pinned_official_browser_before_and_during_user_motion() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/scroll-area-activity-browser.json"
    ))
    .unwrap();
    let report = fixture["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["style"] == "nova" && r["mode"] == "light" && r["scene"] == "activity-both")
        .unwrap();
    with_build_context(|ctx| {
        let mut area = ScrollArea::<Rect>::build(ctx).unwrap();
        area.width(px(240.)).height(px(160.));
        area.inner
            .root
            .border_widths(gfx_ui::props::BorderWidths::all(1.));
        area.content_mut().width(px(360.)).height(px(520.));
        area.configure(
            ctx,
            &Theme::default(),
            ScrollAreaProps {
                horizontal_scrollbar: true,
                ..Default::default()
            },
        )
        .unwrap();
        let reading = Reading::new(
            ctx,
            std::rc::Rc::downgrade(&area.get_base().get_redraw_signal()),
        );
        let c = area.context();
        for op in ["initial", "programmatic", "hover", "wheel-y"] {
            match op {
                "programmatic" => {
                    c.scroll_to(61., 137.).unwrap();
                }
                "hover" => {
                    c.0.activity.hover(true).unwrap();
                    c.0.activity.input().unwrap();
                }
                "wheel-y" => {
                    c.0.activity.input().unwrap();
                    c.scroll_by(0., 40.).unwrap();
                }
                _ => {}
            }
            crate::test_frames::idle(area.as_mut(), ctx, (240., 160.)).unwrap();
            let expected = &report["phases"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["op"] == op)
                .unwrap()["attributes"];
            for (name, id) in [
                ("root", area.id()),
                ("viewport", area.inner.viewport.id()),
                ("vertical", area.inner.vertical.id()),
                ("horizontal", area.inner.horizontal.id()),
                ("verticalThumb", area.inner.vertical.thumb().id()),
                ("horizontalThumb", area.inner.horizontal.thumb().id()),
            ] {
                for key in [
                    "slot",
                    "orientation",
                    "hovering",
                    "scrolling",
                    "has-overflow-x",
                    "has-overflow-y",
                    "overflow-x-start",
                    "overflow-x-end",
                    "overflow-y-start",
                    "overflow-y-end",
                    "corner-hidden",
                ] {
                    let value = expected[name][format!("data-{key}")].as_str();
                    assert_eq!(
                        reading.contains(ctx, id, key),
                        value.is_some(),
                        "{op} {name} {key}"
                    );
                    if let Some(value) = value {
                        assert!(
                            reading.matches(ctx, id, key, value),
                            "{op} {name} {key} value"
                        );
                    }
                }
            }
        }
    });
}

#[test]
fn an_unmounted_bar_hides_all_alias_attributes_but_keep_mounted_preserves_them() {
    use crate::data::{Attributes, DataAttributes};
    use gfx_ui::{
        elements::Empty,
        macros::component,
        var::{State, StateCell},
    };
    #[component(hierarchy:root {bar})]
    struct Scene {
        #[child]
        root: ScrollArea<Empty>,
        #[child]
        bar: DataAttributes<ScrollBar>,
    }
    with_build_context(|ctx| {
        let mut s = Scene::build(ctx).unwrap();
        s.root.width(px(200.)).height(px(100.));
        let theme = Theme::default();
        s.root.configure(ctx, &theme, Default::default()).unwrap();
        let keep = StateCell::new(false);
        s.bar
            .root
            .configure(
                ctx,
                &theme,
                &s.root.context(),
                ScrollBarProps {
                    orientation: ScrollOrientation::Horizontal,
                    keep_mounted_source: Some(&keep),
                    ..Default::default()
                },
            )
            .unwrap();
        s.bar
            .configure(
                ctx,
                &State::new(Attributes::default().with("slot", "application-rail")),
            )
            .unwrap();
        let reading = Reading::new(
            ctx,
            std::rc::Rc::downgrade(&s.get_base().get_redraw_signal()),
        );
        crate::test_frames::idle(s.as_mut(), ctx, (200., 100.)).unwrap();
        assert!(
            !reading.contains(ctx, s.bar.id(), "slot"),
            "a source bar returning null has no attributes, including caller aliases"
        );
        assert!(!reading.contains(ctx, s.bar.root.thumb().id(), "slot"));
        s.bar.automation_id("application-rail").visible(true);
        let snapshot = crate::test_frames::idle(s.as_mut(), ctx, (200., 100.)).unwrap();
        assert!(
            !snapshot
                .nodes
                .iter()
                .any(|n| n.automation_id.as_deref() == Some("application-rail") && n.visible),
            "a visibility override cannot paint a source part returning null"
        );
        keep.set(true);
        crate::test_frames::idle(s.as_mut(), ctx, (200., 100.)).unwrap();
        assert!(reading.matches(ctx, s.bar.id(), "slot", "application-rail"));
        assert!(reading.matches(ctx, s.bar.root.thumb().id(), "slot", "scroll-area-thumb"));
        s.bar.visible(false);
        crate::test_frames::idle(s.as_mut(), ctx, (200., 100.)).unwrap();
        assert!(
            reading.matches(ctx, s.bar.id(), "slot", "application-rail"),
            "CSS-like hiding does not unmount a kept part"
        );
        keep.set(false);
        crate::test_frames::idle(s.as_mut(), ctx, (200., 100.)).unwrap();
        assert!(!reading.contains(ctx, s.bar.id(), "slot"));
    });
}
