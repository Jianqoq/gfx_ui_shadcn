//! The source Nova pseudo-element is a rectangular pointer region, not extra layout.
use super::*;
use gfx_ui::hit_test::result::BoxHitTestResult;

#[test]
fn nova_expanded_thumb_target_keeps_original_pointer_coordinates_and_semantic_box() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene.root.width(pct(100.)).height(pct(100.));
        scene
            .scope
            .root
            .configure(
                ctx,
                &Theme::default(),
                &SliderState::new(super::super::super::SliderValue::Array(vec![20., 70.])),
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        scene.scope.root.width(px(320.));
        let snapshot = idle(scene.as_mut(), ctx);
        let node = snapshot
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Slider)
            .unwrap();
        let b = node.bounds;
        let point = (b.x - 4., b.y + b.height / 2.);
        let mut hits = BoxHitTestResult::default();
        scene.hit_test(&mut hits, point, None).unwrap();
        let thumb = scene.scope.root.parts.borrow()[0].target.get().unwrap();
        assert!(
            hits.entries().iter().any(|e| e.target == thumb),
            "Nova's 8px pseudo-element must receive the press outside the painted circle"
        );
        assert!(
            hits.entries().iter().all(|e| e.position == point),
            "a larger hit target must not alter drag coordinates"
        );
        assert_eq!(
            (b.width, b.height),
            (12., 12.),
            "hit expansion is not a larger layout/semantic box"
        );
    });
}

#[test]
fn focus_layers_change_hit_order_without_reordering_semantics_layout_or_identity() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        scene.root.width(pct(100.)).height(pct(100.));
        let state = SliderState::new(super::super::super::SliderValue::Array(vec![50., 50., 50.]));
        scene
            .scope
            .root
            .configure(
                ctx,
                &Theme::default(),
                &state,
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        scene.scope.root.width(px(320.));
        let before = idle(scene.as_mut(), ctx);
        let nodes = before
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Slider)
            .collect::<Vec<_>>();
        let b = nodes[0].bounds;
        let point = (b.x + b.width / 2., b.y + b.height / 2.);
        let parts = scene.scope.root.parts.borrow().clone();
        let front = |scene: &Scene| {
            let mut hits = BoxHitTestResult::default();
            scene.hit_test(&mut hits, point, None).unwrap();
            hits.entries()
                .iter()
                .find_map(|e| parts.iter().position(|p| p.target.get() == Some(e.target)))
        };
        assert_eq!(front(&scene), Some(2));
        let layers = scene.scope.root.layers.clone();
        layers.focus(0);
        assert_eq!(front(&scene), Some(0));
        let generation = ctx.tree.structure_generation();
        let after = idle(scene.as_mut(), ctx);
        assert_eq!(
            after.nodes, before.nodes,
            "paint priority must not change native semantic/Tab projection"
        );
        assert_eq!(ctx.tree.structure_generation(), generation);
        layers.blur();
        assert_eq!(
            front(&scene),
            Some(0),
            "a blurred range retains its last-used thumb above peers"
        );
        layers.focus(1);
        assert_eq!(front(&scene), Some(1));
        state.set_value(super::super::super::SliderValue::Scalar(50.));
        idle(scene.as_mut(), ctx);
        assert_eq!(
            front(&scene),
            Some(2),
            "scalar thumbs share index zero; old logical active index one is unmatched"
        );
        layers.focus(0);
        assert_eq!(
            front(&scene),
            Some(2),
            "equal scalar priorities preserve physical painter order"
        );
        layers.blur();
        assert_eq!(
            front(&scene),
            Some(2),
            "scalar blur does not retain a range priority"
        );
        state.set_value(super::super::super::SliderValue::Array(vec![50., 50.]));
        idle(scene.as_mut(), ctx);
        assert_eq!(
            front(&scene),
            Some(0),
            "the safe last-used range index remains valid after removal"
        );
    });
}

#[test]
fn expanded_targets_follow_live_style_and_inherited_clipping() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            let mut scene = Scene::build(ctx).unwrap();
            scene.root.width(pct(100.)).height(pct(100.));
            let theme = Theme::new(Mode::Light, style);
            scene
                .scope
                .root
                .configure(
                    ctx,
                    &theme,
                    &SliderState::new(super::super::super::SliderValue::Array(vec![20., 70.])),
                    SliderProps::default(),
                    SliderEvents::default(),
                )
                .unwrap();
            scene.scope.root.width(px(320.));
            let snapshot = idle(scene.as_mut(), ctx);
            let b = snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::Slider)
                .unwrap()
                .bounds;
            // Above the 4px/6px control: this must be the overflow child, not the track.
            let point = (b.x - 4., b.y - 4.);
            let thumb = scene.scope.root.parts.borrow()[0].target.get().unwrap();
            let contains = |scene: &Scene| {
                let mut hits = BoxHitTestResult::default();
                scene.hit_test(&mut hits, point, None).unwrap();
                hits.entries().iter().any(|e| e.target == thumb)
            };
            assert_eq!(contains(&scene), style == Style::Nova);
            scene.scope.root.control_mut().clip_children(true);
            assert!(
                !contains(&scene),
                "an expanded target must not bypass ancestor clipping"
            );
            scene.scope.root.control_mut().clip_children(false);
            theme.style.set(if style == Style::Nova {
                Style::Vega
            } else {
                Style::Nova
            });
            let snapshot = idle(scene.as_mut(), ctx);
            let b = snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::Slider)
                .unwrap()
                .bounds;
            let mut hits = BoxHitTestResult::default();
            scene
                .hit_test(&mut hits, (b.x - 4., b.y - 4.), None)
                .unwrap();
            assert_eq!(
                hits.entries().iter().any(|e| e.target == thumb),
                style == Style::Vega
            );
        });
    }
}
