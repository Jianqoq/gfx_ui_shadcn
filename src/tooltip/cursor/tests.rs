use super::*;
use crate::{
    dialog::Dialog,
    tooltip::{Align, Position, Side},
};
use gfx_ui::{build::Widget, elements::Rect, testing::with_build_context};
fn anchor() -> AnchorRect {
    AnchorRect {
        x: 140.,
        y: 180.,
        width: 220.,
        height: 70.,
    }
}
#[test]
fn actual_source_cursor_captures_match_the_shared_positioning_pipeline() {
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("../../../tests/fixtures/tooltip-cursor.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let axis = match case["axis"].as_str().unwrap() {
            "x" => Axis::X,
            "y" => Axis::Y,
            "both" => Axis::Both,
            _ => Axis::None,
        };
        for (phase, point) in [
            ("entered", (180., 205.)),
            ("moved", (290., 220.)),
            ("layout-shift", (290., 220.)),
        ] {
            let source = case["states"]
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["phase"] == phase)
                .unwrap();
            let rect = &source["trigger"];
            let a = AnchorRect {
                x: rect["x"].as_f64().unwrap(),
                y: rect["y"].as_f64().unwrap(),
                width: rect["width"].as_f64().unwrap(),
                height: rect["height"].as_f64().unwrap(),
            };
            let result = crate::anchored::resolve_arrow(
                project(a, Some(point), axis),
                (159.84375, 28.),
                (760., 580.),
                Position {
                    side: Side::Top,
                    align: Align::Center,
                    ..Position::default()
                },
                crate::direction::Direction::Ltr,
                crate::direction::Direction::Ltr,
                crate::anchored::ArrowGeometry {
                    size: (10., 10.),
                    client: (160., 28.),
                },
            )
            .unwrap()
            .placement;
            assert_eq!(
                (result.x + 0.5).floor(),
                source["popup"]["x"].as_f64().unwrap(),
                "{axis:?}/{phase}/x"
            );
            assert_eq!(
                (result.y + 0.5).floor(),
                source["popup"]["y"].as_f64().unwrap(),
                "{axis:?}/{phase}/y"
            );
        }
    }
}
#[test]
fn missing_cursor_keeps_the_whole_dom_reference_including_its_size() {
    for axis in [Axis::None, Axis::X, Axis::Y, Axis::Both] {
        assert_eq!(project(anchor(), None, axis), anchor());
    }
}
#[test]
fn reactive_cursor_and_axis_updates_keep_one_projection_and_real_anchor_unchanged() {
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let dialog = Dialog::<()>::build(ctx).unwrap();
        let tracking = CursorTracking::new(ctx, owner.id(), dialog.context()).unwrap();
        let bindings = Bindings::default();
        bindings.attach(ctx, owner.id()).unwrap();
        let input = StateCell::new(Some(anchor()));
        let output = tracking.project(&bindings, &input);
        tracking.0.axis.set(Axis::X);
        tracking.update();
        tracking.0.point.set(Some((180., 205.)));
        assert_eq!(
            output.get_val(),
            Some(AnchorRect {
                x: 180.,
                width: 0.,
                ..anchor()
            })
        );
        tracking.0.axis.set(Axis::Y);
        tracking.update();
        assert_eq!(
            output.get_val(),
            Some(AnchorRect {
                y: 205.,
                height: 0.,
                ..anchor()
            })
        );
        assert_eq!(input.get_val(), Some(anchor()));
        tracking.0.point.set(Some((290., 220.)));
        assert_eq!(output.get_val().unwrap().y, 220.);
        input.set(None);
        assert_eq!(output.get_val(), None);
    });
}
#[test]
fn focus_opened_reference_does_not_start_tracking_when_pointer_coordinates_exist() {
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let dialog = Dialog::<()>::build(ctx).unwrap();
        let context = dialog.context();
        let tracking = CursorTracking::new(ctx, owner.id(), context.clone()).unwrap();
        tracking.0.axis.set(Axis::Both);
        tracking.0.point.set(Some((180., 205.)));
        context
            .request_change(true, DialogChangeReason::TriggerFocus, None, None)
            .unwrap();
        tracking.prepare(&context);
        assert_eq!(tracking.0.effective.get_val(), Axis::None);
        assert_eq!(tracking.0.point.get_val(), None);
        tracking.prepare(&context);
        assert!(tracking.0.keyboard.get());
    });
}
#[test]
fn disabling_tracking_while_open_locks_the_reference_until_it_unmounts() {
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let dialog = Dialog::<()>::build(ctx).unwrap();
        let context = dialog.context();
        let tracking = CursorTracking::new(ctx, owner.id(), context.clone()).unwrap();
        tracking.0.axis.set(Axis::X);
        context.open(None).unwrap();
        tracking.prepare(&context);
        assert_eq!(tracking.0.effective.get_val(), Axis::X);
        tracking.0.axis.set(Axis::None);
        tracking.prepare(&context);
        tracking.0.axis.set(Axis::Both);
        tracking.prepare(&context);
        assert_eq!(tracking.0.effective.get_val(), Axis::None);
        context.close().unwrap();
        tracking.prepare(&context);
        assert_eq!(tracking.0.effective.get_val(), Axis::Both);
    });
}
#[test]
fn replacing_inputs_and_retiring_native_owner_stop_old_cursor_sources_and_observer() {
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let dialog = Dialog::<()>::build(ctx).unwrap();
        let context = dialog.context();
        let tracking = CursorTracking::new(ctx, owner.id(), context.clone()).unwrap();
        let bindings = Bindings::default();
        bindings.attach(ctx, owner.id()).unwrap();
        let disabled = StateCell::new(false);
        let old = StateCell::new(Axis::X);
        let next = StateCell::new(Axis::Y);
        tracking.bind(
            &bindings,
            &context,
            TooltipProps {
                track_cursor_axis_source: Some(&old),
                ..Default::default()
            },
            &disabled,
        );
        assert!(tracking.0.observer.borrow().as_ref().unwrap().is_enabled());
        bindings.clear();
        tracking.bind(
            &bindings,
            &context,
            TooltipProps {
                track_cursor_axis_source: Some(&next),
                ..Default::default()
            },
            &disabled,
        );
        old.set(Axis::Both);
        assert_eq!(tracking.0.axis.get_val(), Axis::Y);
        disabled.set(true);
        assert!(!tracking.0.observer.borrow().as_ref().unwrap().is_enabled());
        disabled.set(false);
        assert!(tracking.0.observer.borrow().as_ref().unwrap().is_enabled());
        ctx.remove(owner.id()).unwrap();
        next.set(Axis::Both);
        assert_eq!(tracking.0.axis.get_val(), Axis::Y);
        assert!(!tracking.0.observer.borrow().as_ref().unwrap().is_alive());
    });
}

#[test]
fn rejected_content_reconfiguration_preserves_the_working_cursor_projection() {
    use crate::{
        dialog::{PopupSurface, SurfaceSources},
        tooltip::{TooltipContent, TooltipContentProps},
    };
    use gfx_ui::elements::Text;
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let dialog = Dialog::<()>::build(ctx).unwrap();
        let context = dialog.context();
        let tracking = CursorTracking::new(ctx, owner.id(), context.clone()).unwrap();
        tracking.0.axis.set(Axis::X);
        tracking.0.point.set(Some((180., 205.)));
        tracking.update();
        let mut content = TooltipContent::<Text>::build(ctx).unwrap();
        let anchor = StateCell::new(Some(anchor()));
        let progress = StateCell::new(1.);
        content
            .configure_surface(
                ctx,
                &crate::theme::Theme::default(),
                &context,
                SurfaceSources {
                    progress: &progress,
                    overlay_progress: &progress,
                    show_close: &StateCell::new(false),
                    presentation: &StateCell::new(crate::dialog::Presentation::Tooltip),
                    anchor: &anchor,
                    anchor_clipped: &StateCell::new(false),
                },
                &crate::tooltip::content::ContentConfiguration {
                    cursor: tracking.clone(),
                    pointer_events: StateCell::new(true),
                    position: StateCell::new(Position::default()),
                    offsets: gfx_ui::var::State::new(Default::default()),
                    viewport: StateCell::new(None),
                    layout_direction: StateCell::new(crate::direction::Direction::Ltr),
                },
            )
            .unwrap();
        let before = content.placement().get_val().unwrap().x;
        assert!(
            content
                .configure(
                    ctx,
                    &crate::theme::Theme::default(),
                    TooltipContentProps {
                        position: Position {
                            align_offset: f64::NAN,
                            ..Default::default()
                        },
                        ..TooltipContentProps::new(&anchor)
                    }
                )
                .is_err()
        );
        tracking.0.point.set(Some((280., 205.)));
        assert_eq!(
            content.placement().get_val().unwrap().x,
            before + 100.,
            "rejected configuration retired the still-active cursor projection"
        );
    });
}
