//! Live application geometry must keep native owners and remain separate from paint state.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonLayout, ButtonProps, ButtonSize, ButtonStyle},
    gfx_ui::{
        Color,
        build::Widget,
        elements::Rect,
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        testing::{settled_semantic_snapshot, with_build_context},
        var::{Dependency, StateCell},
    },
    theme::{FONT_INTER, Theme},
};
use std::{cell::Cell, rc::Rc};

const PLUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" fill="none" stroke="currentColor" stroke-width="2"/></svg>"#;

#[component(hierarchy:root {custom plain})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    custom: Button,
    #[child]
    plain: Button,
}
impl Scene {
    fn setup(&mut self) {
        self.root
            .width(px(480.))
            .height(px(120.))
            .flex_direction(flex_row())
            .align_items(align_start())
            .gap(px(12.));
    }
}

struct DensityStyle {
    scale: StateCell<f32>,
    shade: StateCell<Color>,
    layouts: Rc<Cell<usize>>,
    paints: Rc<Cell<usize>>,
}
impl ButtonStyle for DensityStyle {
    fn metrics_dependencies(&self) -> Vec<Dependency> {
        vec![self.scale.dependency()]
    }
    fn color_dependencies(&self) -> Vec<Dependency> {
        vec![self.shade.dependency()]
    }
    fn colors(
        &self,
        _: gfx_ui_shadcn::button::ButtonVisualState,
        mut base: gfx_ui_shadcn::button::ControlColors,
    ) -> gfx_ui_shadcn::button::ControlColors {
        self.paints.set(self.paints.get() + 1);
        base.background = self.shade.get_val();
        base
    }
    fn metrics(&self, _: ButtonSize, mut base: ButtonLayout) -> ButtonLayout {
        self.layouts.set(self.layouts.get() + 1);
        let scale = self.scale.get_val();
        base.height *= scale;
        base.padding_left = 18. * scale;
        base.padding_right = 12. * scale;
        base.font *= scale;
        base.line *= scale;
        base.icon *= scale;
        base.gap *= scale;
        base.radius *= scale;
        base.square = scale == 3.;
        base
    }
}

#[test]
fn application_geometry_refreshes_without_reconfiguration_or_paint_state_work() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let mut scene = Scene::build(ctx).unwrap();
        scene.setup();
        let scale = StateCell::new(1.);
        let shade = StateCell::new(Color::BLACK);
        let layouts = Rc::new(Cell::new(0));
        let paints = Rc::new(Cell::new(0));
        scene
            .custom
            .configure_with_style(
                ctx,
                &theme,
                ButtonProps {
                    label: "Run",
                    leading_icon: Some(PLUS),
                    ..Default::default()
                },
                ButtonEvents::default(),
                DensityStyle {
                    scale: scale.clone(),
                    shade: shade.clone(),
                    layouts: layouts.clone(),
                    paints: paints.clone(),
                },
            )
            .unwrap();
        scene
            .plain
            .configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Plain",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        let id = scene.custom.id();
        let label = scene.custom.label.id();
        settled_semantic_snapshot(scene.as_mut(), ctx, (480., 120.)).unwrap();
        let paint_calls = paints.get();
        scale.set(2.);
        settled_semantic_snapshot(scene.as_mut(), ctx, (480., 120.)).unwrap();
        assert_eq!(scene.custom.id(), id);
        assert_eq!(scene.custom.label.id(), label);
        assert_eq!(
            ctx.tree.size(id).unwrap().1,
            64.,
            "Application geometry state stayed stale"
        );
        assert_eq!(ctx.tree.size(scene.plain.id()).unwrap().1, 32.);
        assert_eq!(scene.custom.label.get_font_size(), 28.);
        assert_eq!(scene.custom.label.get_line_height(), 40.);
        assert_eq!(
            ctx.tree.size(scene.custom.leading.id()).unwrap(),
            (32., 32.)
        );
        let padding = ctx.tree.layout(scene.custom.surface.id()).unwrap().padding;
        assert_eq!((padding.left, padding.right), (36., 24.));
        assert_eq!(
            paints.get(),
            paint_calls,
            "Geometry invalidated color resolution"
        );
        let layout_calls = layouts.get();
        shade.set(Color::WHITE);
        settled_semantic_snapshot(scene.as_mut(), ctx, (480., 120.)).unwrap();
        assert_eq!(
            layouts.get(),
            layout_calls,
            "Paint invalidated geometry resolution"
        );
        scale.set(3.);
        settled_semantic_snapshot(scene.as_mut(), ctx, (480., 120.)).unwrap();
        assert_eq!(ctx.tree.size(id).unwrap(), (96., 96.));

        scene
            .custom
            .configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Reset",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        settled_semantic_snapshot(scene.as_mut(), ctx, (480., 120.)).unwrap();
        let retired_calls = layouts.get();
        let retired_paints = paints.get();
        scale.set(1.5);
        shade.set(Color::BLACK);
        settled_semantic_snapshot(scene.as_mut(), ctx, (480., 120.)).unwrap();
        assert_eq!(
            (layouts.get(), paints.get()),
            (retired_calls, retired_paints)
        );
        assert_eq!(ctx.tree.size(id).unwrap().1, 32.);
    });
}

#[test]
fn invalid_live_application_geometry_keeps_the_last_layout_and_recovers() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut scene = Scene::build(ctx).unwrap();
        scene.setup();
        let scale = StateCell::new(1.);
        let layouts = Rc::new(Cell::new(0));
        scene
            .custom
            .configure_with_style(
                ctx,
                &theme,
                ButtonProps {
                    label: "Run",
                    ..Default::default()
                },
                ButtonEvents::default(),
                DensityStyle {
                    scale: scale.clone(),
                    shade: StateCell::new(Color::BLACK),
                    layouts: layouts.clone(),
                    paints: Rc::new(Cell::new(0)),
                },
            )
            .unwrap();
        settled_semantic_snapshot(scene.as_mut(), ctx, (480., 120.)).unwrap();
        let id = scene.custom.id();
        let initial = ctx.tree.size(id).unwrap();
        for invalid in [f32::NAN, f32::INFINITY, -1., 0.] {
            scale.set(invalid);
            assert!(
                settled_semantic_snapshot(scene.as_mut(), ctx, (480., 120.))
                    .unwrap_err()
                    .to_string()
                    .contains("Invalid Button style height")
            );
            assert_eq!(ctx.tree.size(id).unwrap(), initial);
        }
        scale.set(1.5);
        settled_semantic_snapshot(scene.as_mut(), ctx, (480., 120.)).unwrap();
        assert_eq!(ctx.tree.size(id).unwrap().1, 48.);
        scene.custom.drop_widget(ctx).unwrap();
        let calls = layouts.get();
        scale.set(2.);
        assert_eq!(
            layouts.get(),
            calls,
            "Removed native owner retained its style subscription"
        );
    });
}
