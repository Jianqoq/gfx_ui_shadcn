use gfx_ui_shadcn::{
    checkable::CheckableState,
    checkbox::{Checkbox, CheckboxProps},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        hit_test::result::BoxHitTestResult,
        interaction::PointerEvents,
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::{settled_semantic_snapshot, with_build_context},
    },
    theme::Theme,
};

#[component(hierarchy:root {clipper {checkbox}})]
struct Fixture {
    #[child]
    root: Rect,
    #[child]
    clipper: Rect,
    #[child]
    checkbox: Checkbox,
}

fn setup(ctx: &mut BuildContext, clipping: bool) -> Box<Fixture> {
    let mut fixture = Fixture::build(ctx).unwrap();
    fixture.root.width(px(160.)).height(px(100.));
    fixture
        .clipper
        .width(px(80.))
        .height(px(80.))
        .clip_children(clipping);
    fixture
        .checkbox
        .configure(
            ctx,
            &Theme::default(),
            &CheckableState::default(),
            CheckboxProps {
                accessible_name: "Grid",
                ..Default::default()
            },
            Default::default(),
        )
        .unwrap();
    fixture
        .checkbox
        .automation_id("checkbox")
        .position(absolute())
        .inset_left(px(56.))
        .inset_top(px(32.));
    fixture
}

fn hits_checkbox(fixture: &Fixture, point: (f32, f32)) -> bool {
    let mut hits = BoxHitTestResult::default();
    fixture.hit_test(&mut hits, point, None).unwrap();
    hits.entries()
        .iter()
        .any(|hit| hit.target == fixture.checkbox.id())
}

#[test]
fn checkbox_pseudo_element_uses_half_open_hits_without_expanding_the_semantic_box() {
    with_build_context(|ctx| {
        let mut fixture = setup(ctx, false);
        let snapshot = settled_semantic_snapshot(fixture.as_mut(), ctx, (160., 100.)).unwrap();
        let node = snapshot.unique_node_by_automation_id("checkbox").unwrap();
        let b = node.bounds;
        assert_eq!([b.x, b.y, b.width, b.height], [56., 32., 16., 16.]);
        assert!(
            node.children.is_empty(),
            "the hit target is not a platform child"
        );
        for point in [(45., 40.), (82., 40.), (64., 25.), (64., 54.), (45., 25.)] {
            assert!(
                hits_checkbox(&fixture, point),
                "expanded hit missed at {point:?}"
            );
        }
        for point in [(44., 40.), (83., 40.), (64., 24.), (64., 55.)] {
            assert!(
                !hits_checkbox(&fixture, point),
                "expanded hit leaked at {point:?}"
            );
        }
    });
}

#[test]
fn the_checkbox_hit_extension_is_clipped_and_respects_pointer_events() {
    with_build_context(|ctx| {
        let mut fixture = setup(ctx, true);
        settled_semantic_snapshot(fixture.as_mut(), ctx, (160., 100.)).unwrap();
        assert!(hits_checkbox(&fixture, (79., 40.)));
        assert!(!hits_checkbox(&fixture, (81., 40.)));
        fixture.checkbox.set_pointer_events(PointerEvents::None);
        assert!(!hits_checkbox(&fixture, (79., 40.)));
    });
}
