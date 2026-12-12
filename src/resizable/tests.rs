use super::{
    geometry::{ChildBox, Geometry, Kind},
    math::{self, Constraint, Source},
    types::UnitContext,
    *,
};
use crate::{test_frames, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::Rect,
    layout::StyleExt,
    lib::peniko::kurbo::{Affine, Rect as Bounds},
    macros::component,
    prelude::*,
    semantics::{AutomationValue, SemanticOrientation, SemanticRole},
    testing::with_build_context,
    var::StateCell,
};
use std::{cell::RefCell, rc::Rc};

#[test]
fn collapse_threshold_and_keyboard_jump_are_independent_of_pointer_history() {
    let constraint = [
        Constraint {
            default: None,
            min: 20.,
            max: 70.,
            collapsed: Some(5.),
        },
        Constraint {
            default: None,
            min: 0.,
            max: 100.,
            collapsed: None,
        },
    ];
    let initial = [20., 80.];
    let mut result = Vec::new();
    assert!(!math::resize(
        0,
        -6.,
        &initial,
        &initial,
        &constraint,
        Source::Pointer,
        &mut result
    ));
    assert!(math::resize(
        0,
        -8.,
        &initial,
        &initial,
        &constraint,
        Source::Pointer,
        &mut result
    ));
    assert_eq!(result, [5., 95.]);
    assert!(math::resize(
        0,
        -1.,
        &initial,
        &initial,
        &constraint,
        Source::Keyboard,
        &mut result
    ));
    assert_eq!(result, [5., 95.]);
    assert!(math::resize(
        0,
        1.,
        &[5., 95.],
        &[5., 95.],
        &constraint,
        Source::Keyboard,
        &mut result
    ));
    assert_eq!(result, [20., 80.]);
    assert!(math::resize(
        0,
        0.,
        &initial,
        &[5., 95.],
        &constraint,
        Source::Pointer,
        &mut result
    ));
    assert_eq!(result, initial);
}

#[test]
fn constrained_resize_propagates_outward_in_both_directions_and_keeps_total() {
    let constraints = [
        Constraint {
            default: Some(35.),
            min: 20.,
            max: 60.,
            collapsed: Some(5.),
        },
        Constraint {
            default: Some(40.),
            min: 17.671,
            max: 55.,
            collapsed: None,
        },
        Constraint {
            default: None,
            min: 10.04,
            max: 85.,
            collapsed: None,
        },
    ];
    let mut initial = math::defaults(&constraints);
    assert_eq!(initial, [35., 40., 25.]);
    let mut next = Vec::new();
    assert!(math::resize(
        0,
        100.,
        &initial,
        &initial,
        &constraints,
        Source::Keyboard,
        &mut next
    ));
    assert_eq!(next, [60., 17.671, 22.329]);
    initial.clone_from(&next);
    assert!(math::resize(
        0,
        -100.,
        &initial,
        &initial,
        &constraints,
        Source::Keyboard,
        &mut next
    ));
    assert_eq!(next, [5., 55., 40.]);
    assert_eq!(next.iter().sum::<f64>(), 100.);
    initial = vec![50., 20., 30.];
    let vertical = [
        constraints[0],
        Constraint {
            min: 30.241,
            ..constraints[1]
        },
        Constraint {
            min: 17.182,
            ..constraints[2]
        },
    ];
    math::validate(&mut initial, &vertical);
    assert_eq!(initial, [39.759, 30.241, 30.]);
}

#[test]
fn relative_lengths_resolve_on_their_own_axes_and_validate_extreme_inputs() {
    let units = UnitContext {
        span: 500.,
        em: 12.,
        rem: 16.,
        viewport: (640., 400.),
    };
    for (length, percent) in [
        (PanelLength::Percent(15.), 15.),
        (PanelLength::Px(75.), 15.),
        (PanelLength::Em(2.), 4.8),
        (PanelLength::Rem(2.), 6.4),
        (PanelLength::Vh(10.), 8.),
        (PanelLength::Vw(10.), 12.8),
    ] {
        assert_eq!(length.percent(units), Some(percent));
        length.validate().unwrap();
    }
    assert_eq!(PanelLength::Px(10.).percent(UnitContext::default()), None);
    assert!(PanelLength::Px(-1.).validate().is_err());
    assert!(PanelLength::Percent(f64::NAN).validate().is_err());
    assert!(PanelLength::Vh(f64::INFINITY).validate().is_err());
}

#[test]
fn implicit_edges_respect_static_content_and_hit_expansion_is_separate_from_layout() {
    with_build_context(|ctx| {
        let left = Rect::build(ctx).unwrap();
        let handle = Rect::build(ctx).unwrap();
        let static_node = Rect::build(ctx).unwrap();
        let right = Rect::build(ctx).unwrap();
        let child = |id, kind, start, end| ChildBox {
            id,
            kind,
            rect: Bounds::new(start, 0., end, 100.),
        };
        let left = child(left.id(), Kind::Panel, 0., 100.);
        let handle = child(handle.id(), Kind::Handle, 100., 101.);
        let static_node = child(static_node.id(), Kind::Static, 101., 160.);
        let right = child(right.id(), Kind::Panel, 160., 300.);
        let mut geometry = Geometry {
            inverse: Some(Affine::translate((-20., -10.))),
            ..Default::default()
        };
        geometry.targets(
            &[left, handle, static_node, right],
            ResizableOrientation::Horizontal,
        );
        assert_eq!(
            geometry.hit((124., 40.), 10.).unwrap().handle,
            Some(handle.id)
        );
        assert!(geometry.hit((136., 40.), 10.).is_none());
        assert_eq!(geometry.hit((179., 40.), 10.).unwrap().handle, None);
        assert!(geometry.hit((128., 40.), 20.).is_some());
        geometry.targets(&[left, right], ResizableOrientation::Horizontal);
        assert_eq!(geometry.hit((150., 40.), 10.).unwrap().pivot, 0);
    });
}

#[component(hierarchy:group {left divider right})]
struct Pair {
    #[child]
    group: ResizablePanelGroup,
    #[child]
    left: ResizablePanel,
    #[child]
    divider: ResizableHandle,
    #[child]
    right: ResizablePanel,
}
fn pair(ctx: &mut BuildContext) -> Box<Pair> {
    let mut pair = Pair::build(ctx).unwrap();
    pair.left
        .configure(
            ctx,
            ResizablePanelProps {
                id: Some("left".into()),
                default_size: Some(PanelLength::Percent(35.)),
                min_size: PanelLength::Percent(20.),
                collapsed_size: PanelLength::Percent(5.),
                collapsible: true,
                ..Default::default()
            },
            ResizablePanelEvents::default(),
        )
        .unwrap();
    pair.right
        .configure(
            ctx,
            ResizablePanelProps {
                id: Some("right".into()),
                min_size: PanelLength::Px(50.),
                ..Default::default()
            },
            ResizablePanelEvents::default(),
        )
        .unwrap();
    pair.divider
        .configure(
            ctx,
            &Theme::default(),
            ResizableHandleProps {
                id: Some("divider"),
                name: Some("Resize left"),
                with_handle: true,
            },
        )
        .unwrap();
    pair.left.automation_id("left");
    pair.right.automation_id("right");
    pair.divider.automation_id("divider");
    pair
}
fn idle(pair: &mut Pair, ctx: &mut BuildContext) -> gfx_ui::semantics::AutomationSnapshot {
    test_frames::idle(pair, ctx, (500., 250.)).unwrap()
}
fn layout(left: f64, right: f64) -> ResizableLayout {
    [("left".to_owned(), left), ("right".to_owned(), right)].into()
}

#[test]
fn disabling_resize_cursor_preserves_the_same_separator_hit_target() {
    use gfx_ui::{hit_test::result::BoxHitTestResult, input::CursorIcon};

    with_build_context(|ctx| {
        let mut pair = pair(ctx);
        for disable_cursor in [false, true, false] {
            pair.group
                .configure(
                    ctx,
                    ResizablePanelGroupProps {
                        disable_cursor,
                        ..Default::default()
                    },
                    ResizableGroupEvents::default(),
                )
                .unwrap();
            let snapshot = idle(&mut pair, ctx);
            let handle = snapshot
                .nodes
                .iter()
                .find(|node| node.automation_id.as_deref() == Some("divider"))
                .unwrap();
            let mut hit = BoxHitTestResult::new();
            assert!(
                pair.group
                    .hit_test(&mut hit, handle.bounds.center().unwrap(), None)
                    .unwrap()
            );
            assert_eq!(hit.entries()[0].target, pair.divider.id());
            assert_eq!(
                hit.entries()[0].cursor,
                (!disable_cursor).then_some(CursorIcon::EwResize)
            );
        }
    });
}

#[test]
fn splitter_reserves_only_its_navigation_keys_while_enabled() {
    use gfx_ui::{input::NamedKey, interaction::component_event::ScrollNavigation::*};

    with_build_context(|ctx| {
        let mut pair = pair(ctx);
        let disabled = StateCell::new(false);
        pair.group
            .configure(
                ctx,
                ResizablePanelGroupProps {
                    disabled_source: Some(&disabled),
                    ..Default::default()
                },
                ResizableGroupEvents::default(),
            )
            .unwrap();
        idle(&mut pair, ctx);
        let keys = [Left, Right, Up, Down, Home, End];
        let model = pair.group.model_for_test();
        model
            .key(pair.divider.id(), &NamedKey::Home, false)
            .unwrap();
        assert_eq!(model.get_layout(), layout(5., 95.));
        // At a limit, even an ineffective arrow is still the splitter's key.
        for key in keys {
            assert!(model.owns_scroll_key(key));
        }
        for key in [PageUp, PageDown, SpacePageUp, SpacePageDown] {
            assert!(!model.owns_scroll_key(key));
        }
        disabled.set(true);
        idle(&mut pair, ctx);
        let model = pair.group.model_for_test();
        let before = model.get_layout();
        for key in keys {
            assert!(!model.owns_scroll_key(key));
        }
        model.key(pair.divider.id(), &NamedKey::End, false).unwrap();
        assert_eq!(model.get_layout(), before);
    });
}

#[test]
fn native_resize_publishes_constrained_range_and_keeps_splitter_identity_on_axis_change() {
    with_build_context(|ctx| {
        let mut pair = pair(ctx);
        let orientation = StateCell::new(ResizableOrientation::Horizontal);
        let disabled = StateCell::new(false);
        pair.group
            .configure(
                ctx,
                ResizablePanelGroupProps {
                    orientation_source: Some(&orientation),
                    disabled_source: Some(&disabled),
                    ..Default::default()
                },
                ResizableGroupEvents::default(),
            )
            .unwrap();
        let group = pair.group.group_ref();
        let left = pair.left.panel_ref();
        assert!(group.get_layout().is_empty());
        let snapshot = idle(&mut pair, ctx);
        assert_eq!(group.get_layout(), layout(35., 65.));
        let node = snapshot
            .nodes
            .iter()
            .find(|n| n.automation_id.as_deref() == Some("divider"))
            .unwrap();
        assert_eq!(node.role, SemanticRole::Splitter);
        assert_eq!(node.orientation, Some(SemanticOrientation::Vertical));
        assert_eq!(node.value, Some(AutomationValue::Number(35.)));
        assert_eq!(node.numeric_range.unwrap().min(), 5.);
        assert_eq!(node.numeric_range.unwrap().max(), 89.98);
        assert_eq!(node.bounds.width, 1.);
        assert_eq!(
            snapshot
                .node(node.controls[0])
                .unwrap()
                .automation_id
                .as_deref(),
            Some("left")
        );
        assert!(node.focusable && node.value_settable);

        orientation.set(ResizableOrientation::Vertical);
        disabled.set(true);
        let vertical = idle(&mut pair, ctx);
        let current = vertical.node(node.id).unwrap();
        assert_eq!(current.orientation, Some(SemanticOrientation::Horizontal));
        assert_eq!(current.bounds.height, 1.);
        assert!(current.focusable && !current.value_settable);
        assert_eq!(left.get_size().unwrap().as_percentage, 35.);
    });
}

#[test]
fn imperative_layout_validation_and_reentrant_callback_never_commit_the_older_layout() {
    with_build_context(|ctx| {
        let mut pair = pair(ctx);
        let group = pair.group.group_ref();
        let observed = Rc::new(RefCell::new(Vec::new()));
        let changes = observed.clone();
        let commits = observed.clone();
        let override_ref = group.clone();
        pair.group
            .configure(
                ctx,
                ResizablePanelGroupProps::default(),
                ResizableGroupEvents {
                    on_layout_change: Some(Rc::new(move |next| {
                        let left = next["left"];
                        changes.borrow_mut().push(("change", left));
                        if left == 60. {
                            override_ref.set_layout(&layout(55., 45.))?;
                        }
                        Ok(())
                    })),
                    on_layout_changed: Some(Rc::new(move |layout| {
                        commits.borrow_mut().push(("commit", layout["left"]));
                        Ok(())
                    })),
                },
            )
            .unwrap();
        idle(&mut pair, ctx);
        observed.borrow_mut().clear();
        assert!(group.set_layout(&layout(f64::NAN, 65.)).is_err());
        assert!(group.set_layout(&layout(0., 0.)).is_err());
        assert!(
            group
                .set_layout(&[("left".to_owned(), 100.)].into())
                .is_err()
        );
        assert!(observed.borrow().is_empty());
        group.set_layout(&layout(60., 40.)).unwrap();
        assert_eq!(group.get_layout(), layout(55., 45.));
        assert_eq!(
            &*observed.borrow(),
            &[("change", 60.), ("change", 55.), ("commit", 55.)]
        );
    });
}

#[test]
fn imperative_panel_resize_and_collapse_restore_remain_native_and_preserve_contents() {
    with_build_context(|ctx| {
        let mut pair = pair(ctx);
        let left = pair.left.panel_ref();
        let group = pair.group.group_ref();
        let seen = Rc::new(RefCell::new(Vec::new()));
        let seen_by_callback = seen.clone();
        pair.left
            .configure(
                ctx,
                ResizablePanelProps {
                    id: Some("left".into()),
                    default_size: Some(PanelLength::Percent(35.)),
                    min_size: PanelLength::Percent(20.),
                    collapsed_size: PanelLength::Percent(5.),
                    collapsible: true,
                    ..Default::default()
                },
                ResizablePanelEvents {
                    on_resize: Some(Rc::new(move |now, key, previous| {
                        assert_eq!(key, "left");
                        seen_by_callback.borrow_mut().push((now, previous));
                        Ok(())
                    })),
                },
            )
            .unwrap();
        pair.left
            .content
            .handle()
            .push_with::<Rect, _>(|rect, _| {
                rect.width(px(900.))
                    .height(px(160.))
                    .automation_id("wide-content");
                Ok(())
            })
            .unwrap();
        let first = idle(&mut pair, ctx);
        let content = first
            .nodes
            .iter()
            .find(|n| n.automation_id.as_deref() == Some("wide-content"))
            .unwrap()
            .id;
        assert_eq!(seen.borrow().len(), 1);
        assert_eq!(seen.borrow()[0].1, None);
        left.resize(PanelLength::Px(225.)).unwrap();
        idle(&mut pair, ctx);
        assert_eq!(left.get_size().unwrap().in_pixels, 225.);
        assert_eq!(group.get_layout()["left"], 45.09);
        left.collapse().unwrap();
        let collapsed = idle(&mut pair, ctx);
        assert!(left.is_collapsed().unwrap());
        assert_eq!(group.get_layout()["left"], 5.);
        assert!(collapsed.node(content).is_some());
        left.expand().unwrap();
        let expanded = idle(&mut pair, ctx);
        assert!(!left.is_collapsed().unwrap());
        assert_eq!(left.get_size().unwrap().in_pixels, 225.);
        assert!(expanded.node(content).is_some());
        assert!(
            seen.borrow()
                .iter()
                .skip(1)
                .all(|(_, prior)| prior.is_some())
        );
    });
}

#[test]
fn enter_restores_the_size_before_a_host_constraint_collapse() {
    use gfx_ui::input::NamedKey;

    for orientation in [
        ResizableOrientation::Horizontal,
        ResizableOrientation::Vertical,
    ] {
        with_build_context(|ctx| {
            let mut pair = pair(ctx);
            let calls = Rc::new(RefCell::new(Vec::new()));
            let changing = calls.clone();
            let committed = calls.clone();
            pair.group
                .configure(
                    ctx,
                    ResizablePanelGroupProps {
                        orientation,
                        ..Default::default()
                    },
                    ResizableGroupEvents {
                        on_layout_change: Some(Rc::new(move |value| {
                            changing.borrow_mut().push(("change", value["left"]));
                            Ok(())
                        })),
                        on_layout_changed: Some(Rc::new(move |value| {
                            committed.borrow_mut().push(("commit", value["left"]));
                            Ok(())
                        })),
                    },
                )
                .unwrap();
            pair.left
                .configure(
                    ctx,
                    ResizablePanelProps {
                        id: Some("left".into()),
                        default_size: Some(PanelLength::Percent(30.)),
                        min_size: PanelLength::Px(100.),
                        collapsible: true,
                        ..Default::default()
                    },
                    ResizablePanelEvents::default(),
                )
                .unwrap();
            let resize_host = |pair: &mut Pair, axis| match orientation {
                ResizableOrientation::Horizontal => {
                    pair.group.width(px(axis)).height(px(160.));
                }
                ResizableOrientation::Vertical => {
                    pair.group.width(px(160.)).height(px(axis));
                }
            };
            let group = pair.group.group_ref();
            resize_host(pair.as_mut(), 501.);
            let initial = idle(&mut pair, ctx);
            assert_eq!(group.get_layout(), layout(30., 70.));
            let divider = pair.divider.id();
            let semantics = initial.unique_node_by_automation_id("divider").unwrap().id;
            assert_eq!(
                initial.node(semantics).unwrap().value,
                Some(AutomationValue::Number(30.))
            );

            resize_host(pair.as_mut(), 161.);
            idle(&mut pair, ctx);
            assert_eq!(group.get_layout(), layout(0., 100.));
            resize_host(pair.as_mut(), 501.);
            let grown = idle(&mut pair, ctx);
            assert_eq!(group.get_layout(), layout(0., 100.));
            assert_eq!(
                grown.node(semantics).unwrap().value,
                Some(AutomationValue::Number(0.))
            );

            pair.group
                .model_for_test()
                .key(divider, &NamedKey::Enter, false)
                .unwrap();
            let restored = idle(&mut pair, ctx);
            assert_eq!(group.get_layout(), layout(30., 70.));
            assert_eq!(
                restored.node(semantics).unwrap().value,
                Some(AutomationValue::Number(30.))
            );
            assert_eq!(
                &*calls.borrow(),
                &[
                    ("change", 30.),
                    ("commit", 30.),
                    ("change", 0.),
                    ("commit", 0.),
                    ("change", 30.),
                    ("commit", 30.),
                ]
            );
        });
    }
}

#[test]
fn removing_dynamic_panel_retires_the_ref_even_when_the_group_is_retained() {
    with_build_context(|ctx| {
        let mut group = ResizablePanelGroup::build(ctx).unwrap();
        let group_ref = group.group_ref();
        let children = group.children();
        let retained = Rc::new(RefCell::new(None));
        let sink = retained.clone();
        let (id, _) = children
            .push_with::<ResizablePanel, _>(move |panel, ctx| {
                panel.configure(
                    ctx,
                    ResizablePanelProps {
                        id: Some("left".into()),
                        ..Default::default()
                    },
                    ResizablePanelEvents::default(),
                )?;
                sink.replace(Some(panel.panel_ref()));
                Ok(())
            })
            .unwrap();
        children
            .push_with::<ResizablePanel, _>(|panel, ctx| {
                panel.configure(
                    ctx,
                    ResizablePanelProps {
                        id: Some("right".into()),
                        ..Default::default()
                    },
                    ResizablePanelEvents::default(),
                )
            })
            .unwrap();
        test_frames::idle(group.as_mut(), ctx, (500., 250.)).unwrap();
        assert_eq!(group_ref.get_layout(), layout(50., 50.));
        let removed = retained.borrow().as_ref().unwrap().clone();
        assert!(removed.get_size().is_ok());
        children.remove(id).unwrap();
        test_frames::idle(group.as_mut(), ctx, (500., 250.)).unwrap();
        assert!(removed.get_size().is_err());
        assert!(removed.resize(PanelLength::Percent(35.)).is_err());
        assert_eq!(group_ref.get_layout(), [("right".to_owned(), 100.)].into());
    });
}

#[test]
fn collapsed_middle_panel_gives_overlapping_hit_targets_to_the_trailing_separator() {
    with_build_context(|ctx| {
        let mut child = |kind, start, end| ChildBox {
            id: Rect::build(ctx).unwrap().id(),
            kind,
            rect: Bounds::new(start, 0., end, 100.),
        };
        let left = child(Kind::Panel, 0., 100.);
        let first = child(Kind::Handle, 100., 101.);
        let collapsed = child(Kind::Panel, 101., 101.);
        let second = child(Kind::Handle, 101., 102.);
        let right = child(Kind::Panel, 102., 300.);
        let mut geometry = Geometry {
            inverse: Some(Affine::IDENTITY),
            ..Default::default()
        };
        geometry.targets(
            &[left, first, collapsed, second, right],
            ResizableOrientation::Horizontal,
        );
        assert_eq!(
            geometry.hit((100.25, 50.), 10.).unwrap().handle,
            Some(second.id)
        );
    });
}

#[test]
fn a_hidden_group_defers_absolute_defaults_until_measurement() {
    with_build_context(|ctx| {
        let mut pair = pair(ctx);
        pair.group.visible(false);
        pair.left
            .configure(
                ctx,
                ResizablePanelProps {
                    id: Some("left".into()),
                    default_size: Some(PanelLength::Px(180.)),
                    ..Default::default()
                },
                ResizablePanelEvents::default(),
            )
            .unwrap();
        let group = pair.group.group_ref();
        let panel = pair.left.panel_ref();
        idle(&mut pair, ctx);
        assert!(group.get_layout().is_empty());
        assert!(panel.get_size().is_err());
        pair.group.visible(true);
        idle(&mut pair, ctx);
        assert_eq!(panel.get_size().unwrap().in_pixels, 180.);
        // Chromium rounds each provisional 249.5px pane to 250px for the first
        // absolute-default calculation. The accepted 36% then paints at 180px.
        assert_eq!(group.get_layout()["left"], 36.);
    });
}

#[test]
fn native_panel_body_retains_block_flow_under_the_outer_flex_weight() {
    with_build_context(|ctx| {
        let mut pair = pair(ctx);
        let body = pair.left.content.handle();
        for (id, height) in [("first-body", 10.), ("second-body", 20.)] {
            body.push_with::<Rect, _>(move |node, _| {
                node.width(px(40.)).height(px(height)).automation_id(id);
                Ok(())
            })
            .unwrap();
        }
        let snapshot = idle(&mut pair, ctx);
        let reading = |id| {
            snapshot
                .nodes
                .iter()
                .find(|node| node.automation_id.as_deref() == Some(id))
                .unwrap()
                .bounds
        };
        let first = reading("first-body");
        let second = reading("second-body");
        assert_eq!(first.x, second.x);
        assert_eq!(second.y, first.y + first.height);
    });
}
