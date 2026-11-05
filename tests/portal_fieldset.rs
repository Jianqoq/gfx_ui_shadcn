//! Actual native portals sever HTML disability while retaining logical context.
#[path = "../examples/support/portal_fieldset_fixture.rs"]
mod fixture;
#[path = "support/context.rs"]
mod font_context;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        testing::settled_semantic_snapshot,
    },
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;
fn settle(scene: &mut fixture::Case, ctx: &mut BuildContext) {
    for _ in 0..64 {
        let generation = ctx.tree.structure_generation();
        let redraw = scene.get_base().get_redraw_signal();
        redraw.set(false);
        settled_semantic_snapshot(scene, ctx, (700., 820.)).unwrap();
        if generation == ctx.tree.structure_generation() && !redraw.get() {
            return;
        }
    }
    panic!("Portal FieldSet scene did not settle");
}
#[test]
fn actual_popup_scopes_match_pinned_native_fieldset_and_logical_direction() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/portal-fieldset-browser.json")).unwrap();
    for report in source["reports"].as_array().unwrap() {
        font_context::with_fonts(|ctx| {
            let theme = Theme::new(
                if report["mode"] == "dark" {
                    Mode::Dark
                } else {
                    Mode::Light
                },
                if report["style"] == "vega" {
                    Style::Vega
                } else {
                    Style::Nova
                },
            );
            theme
                .motion
                .set(gfx_ui_shadcn::gfx_ui::animation::VisualTransition::Instant);
            let mut scene = fixture::Case::build(ctx).unwrap();
            scene
                .configure(ctx, &theme, report["name"].as_str().unwrap())
                .unwrap();
            let mut differences = Vec::new();
            for phase in report["phases"].as_array().unwrap() {
                scene.fixture.apply(phase["op"].as_str().unwrap()).unwrap();
                settle(scene.as_mut(), ctx);
                let native = scene.fixture.read().unwrap();
                let expected = &phase["state"];
                assert_eq!(native["state"], expected["state"]);
                assert_eq!(native["directions"], expected["directions"]);
                assert_eq!(
                    native["checkboxInputDisabled"],
                    expected["checkboxInputDisabled"]
                );
                assert_eq!(native["controls"].as_array().unwrap().len(), 10);
                let snapshot =
                    settled_semantic_snapshot(scene.as_mut(), ctx, (700., 820.)).unwrap();
                for control in expected["controls"].as_array().unwrap() {
                    let name = control["name"].as_str().unwrap();
                    let actual = native["controls"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|n| n["name"] == name)
                        .unwrap();
                    if actual["disabled"] != control["disabled"] {
                        differences.push(format!(
                            "{}/{} raw {name}: {} != {}",
                            report["name"], phase["op"], actual["disabled"], control["disabled"]
                        ));
                    }
                    let node = snapshot.unique_node_by_automation_id(name).unwrap();
                    if node.focusable != control["focusable"].as_bool().unwrap() {
                        differences.push(format!(
                            "{}/{} focus {name}: {} != {}",
                            report["name"], phase["op"], node.focusable, control["focusable"]
                        ));
                    }
                }
            }
            assert!(differences.is_empty(), "{}", differences.join("\n"));
        });
    }
}
#[test]
fn portal_oracle_sources_and_scope_action_coverage_are_complete() {
    use sha2::{Digest, Sha256};
    let source: Value =
        serde_json::from_str(include_str!("fixtures/portal-fieldset-browser.json")).unwrap();
    assert_eq!(source["reports"].as_array().unwrap().len(), 16);
    for report in source["reports"].as_array().unwrap() {
        assert_eq!(report["phases"].as_array().unwrap().len(), 10);
        assert_eq!(report["actions"].as_array().unwrap().len(), 4);
    }
    for (path, expected) in source["sources"].as_object().unwrap() {
        let bytes =
            std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(bytes)),
            expected.as_str().unwrap(),
            "{path}"
        );
    }
}

#[test]
fn a_default_dialog_portal_does_not_cover_space_outside_its_actual_content() {
    use gfx_ui_shadcn::{
        dialog::DialogPortal,
        gfx_ui::{
            elements::Rect, hit_test::result::BoxHitTestResult, layout::StyleExt, prelude::*,
            var::StateCell,
        },
    };
    font_context::with_fonts(|ctx| {
        let mut portal = DialogPortal::<Rect>::build(ctx).unwrap();
        portal.configure_viewport(Some(&StateCell::new((700., 820.))));
        portal
            .content
            .position(absolute())
            .inset_left(px(320.))
            .inset_top(px(72.))
            .width(px(100.))
            .height(px(100.));
        settled_semantic_snapshot(portal.as_mut(), ctx, (700., 820.)).unwrap();
        let mut hits = BoxHitTestResult::new();
        assert!(
            !portal.hit_test(&mut hits, (20., 20.), None).unwrap(),
            "The viewport carrier leaked into ordinary page hits"
        );
        assert!(hits.is_empty());
        assert!(
            !portal.hit_test_portals(&mut hits, (20., 20.)).unwrap(),
            "The layout-only viewport carrier occludes ordinary page controls"
        );
        assert!(hits.is_empty());
        assert!(
            portal.hit_test_portals(&mut hits, (340., 100.)).unwrap(),
            "The actual portaled content must remain interactive"
        );
        assert!(
            hits.entries()
                .iter()
                .any(|entry| entry.target == portal.surface.id()),
            "Real content hits keep their portal carrier ancestry"
        );
    });
}

#[test]
fn explicitly_hidden_or_disabled_portal_carriers_do_not_expose_content_hits() {
    use gfx_ui_shadcn::{
        dialog::DialogPortal,
        gfx_ui::{
            elements::Rect, hit_test::result::BoxHitTestResult, layout::StyleExt, prelude::*,
            var::StateCell,
        },
    };
    font_context::with_fonts(|ctx| {
        let mut portal = DialogPortal::<Rect>::build(ctx).unwrap();
        portal.configure_viewport(Some(&StateCell::new((700., 820.))));
        portal
            .content
            .position(absolute())
            .inset_left(px(320.))
            .inset_top(px(72.))
            .width(px(100.))
            .height(px(100.));
        for surface in [true, false] {
            if surface {
                portal.surface.visible(false);
            } else {
                portal.root.visible(false);
            }
            settled_semantic_snapshot(portal.as_mut(), ctx, (700., 820.)).unwrap();
            let mut hits = BoxHitTestResult::new();
            assert!(
                !portal.hit_test_portals(&mut hits, (340., 100.)).unwrap(),
                "Hidden carrier leaked a content hit; surface={surface}"
            );
            assert!(hits.is_empty());
            portal.surface.visible(true);
            portal.root.visible(true);
            settled_semantic_snapshot(portal.as_mut(), ctx, (700., 820.)).unwrap();
            let carrier = if surface {
                portal.surface.interaction_handle()
            } else {
                portal.root.interaction_handle()
            };
            carrier.set_enabled(false);
            assert!(!portal.hit_test_portals(&mut hits, (340., 100.)).unwrap());
            assert!(hits.is_empty());
            carrier.set_enabled(true);
            assert!(portal.hit_test_portals(&mut hits, (340., 100.)).unwrap());
        }
    });
}
#[test]
fn viewport_rebinding_preserves_native_portal_scope_and_authored_input_sources() {
    use gfx_ui_shadcn::{
        dialog::DialogPortal,
        field::{FieldSet, GroupKind},
        gfx_ui::var::StateCell,
        input::{Input, InputProps, InputState},
    };
    font_context::with_fonts(|ctx| {
        let theme = Theme::default();
        let disabled = StateCell::new(true);
        let mut outer = FieldSet::build(ctx).unwrap();
        outer.configure(&theme, Some(&disabled), GroupKind::Default);
        let mut portal = DialogPortal::<Input>::build(ctx).unwrap();
        let state = InputState::new("Alpha");
        portal
            .content
            .configure(
                ctx,
                &theme,
                &state,
                InputProps {
                    accessible_name: "Portaled input",
                    ..Default::default()
                },
                Default::default(),
            )
            .unwrap();
        ctx.tree
            .set_children(outer.content.id(), &[portal.id()])
            .unwrap();
        let id = portal.content.id();
        let viewport = StateCell::new((700., 820.));
        for supplied in [Some(&viewport), None, Some(&viewport)] {
            portal.configure_viewport(supplied);
            portal.before_compute_layout(ctx, true).unwrap();
            assert_eq!(portal.id(), portal.root.id());
            assert_eq!(portal.content.id(), id);
            assert!(portal.content.root.interaction_handle().is_enabled());
            assert!(!state.disabled.get_val());
            state.disabled.set(true);
            assert!(!portal.content.root.interaction_handle().is_enabled());
            state.disabled.set(false);
            disabled.set(false);
            disabled.set(true);
            portal.before_compute_layout(ctx, true).unwrap();
            assert!(portal.content.root.interaction_handle().is_enabled());
        }
    });
}

#[gfx_ui_shadcn::gfx_ui::macros::component(hierarchy:root {nested})]
struct NestedPortalBody {
    #[child]
    root: gfx_ui_shadcn::gfx_ui::elements::Rect,
    #[child]
    nested: gfx_ui_shadcn::dialog::DialogPortal<gfx_ui_shadcn::gfx_ui::elements::Rect>,
}
#[test]
fn nested_portals_precede_ordinary_content_without_losing_carrier_ancestry() {
    use gfx_ui_shadcn::{
        dialog::DialogPortal,
        gfx_ui::{
            hit_test::result::BoxHitTestResult, layout::StyleExt, prelude::*, var::StateCell,
        },
    };
    font_context::with_fonts(|ctx| {
        let viewport = StateCell::new((700., 820.));
        let mut outer = DialogPortal::<NestedPortalBody>::build(ctx).unwrap();
        outer.configure_viewport(Some(&viewport));
        outer
            .content
            .root
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .width(px(100.))
            .height(px(100.));
        outer.content.nested.configure_viewport(Some(&viewport));
        outer
            .content
            .nested
            .content
            .position(absolute())
            .inset_left(px(10.))
            .inset_top(px(10.))
            .width(px(80.))
            .height(px(80.));
        settled_semantic_snapshot(outer.as_mut(), ctx, (700., 820.)).unwrap();
        let center = outer
            .content
            .nested
            .content
            .get_base()
            .world_bounds()
            .center();
        assert!(
            outer
                .content
                .root
                .get_base()
                .world_bounds()
                .contains(center)
        );
        let point = (center.x as f32, center.y as f32);
        let mut hits = BoxHitTestResult::new();
        assert!(outer.hit_test_portals(&mut hits, point).unwrap());
        assert_eq!(hits.entries()[0].target, outer.content.nested.content.id());
        for carrier in [outer.surface.id(), outer.content.nested.surface.id()] {
            assert!(hits.entries().iter().any(|entry| entry.target == carrier));
        }
        outer
            .content
            .nested
            .surface
            .interaction_handle()
            .set_enabled(false);
        let mut hits = BoxHitTestResult::new();
        assert!(outer.hit_test_portals(&mut hits, point).unwrap());
        assert_eq!(hits.entries()[0].target, outer.content.root.id());
    });
}
