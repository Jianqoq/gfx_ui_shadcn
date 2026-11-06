use gfx_ui_shadcn::{
    button::{
        Button, ButtonEvents, ButtonLayout, ButtonProps, ButtonSize, ButtonStyle, ButtonVariant,
        ButtonVisualState, ControlColors,
    },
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
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

const PLUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" fill="none" stroke="currentColor" stroke-width="2"/></svg>"#;

#[component(hierarchy:root {button neighbor})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    button: Button,
    #[child]
    neighbor: Button,
}
impl Scene {
    fn layout(&mut self) {
        self.root
            .width(px(420.0))
            .height(px(120.0))
            .flex_direction(flex_row())
            .align_items(align_start())
            .gap(px(12.0));
    }
}

struct CustomStyle {
    seen: Rc<RefCell<Vec<ButtonVisualState>>>,
    layout_calls: Rc<Cell<u32>>,
    shade: StateCell<Color>,
}
impl ButtonStyle for CustomStyle {
    fn color_dependencies(&self) -> Vec<Dependency> {
        vec![self.shade.dependency()]
    }

    fn colors(&self, state: ButtonVisualState, mut base: ControlColors) -> ControlColors {
        self.seen.borrow_mut().push(state);
        base.background = self.shade.get_val();
        base
    }

    fn metrics(&self, size: ButtonSize, mut base: ButtonLayout) -> ButtonLayout {
        assert_eq!(size, ButtonSize::Default);
        self.layout_calls.set(self.layout_calls.get() + 1);
        base.padding_left = 21.0;
        base.padding_right = 14.0;
        base.height += 8.0;
        base.icon = 18.0;
        // The live recipe can switch to a square without recreating the widget.
        base.square = base.height == 44.0;
        base
    }
}

#[test]
fn custom_geometry_applies_to_icon_edges_and_tracks_theme_without_rebuilding_the_button() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let mut scene = Scene::build(ctx).unwrap();
        scene.layout();
        let disabled = StateCell::new(false);
        let invalid = StateCell::new(false);
        let expanded = StateCell::new(false);
        let variant = StateCell::new(ButtonVariant::Default);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let calls = Rc::new(Cell::new(0));
        let shade = StateCell::new(Color::BLACK);
        scene
            .button
            .configure_with_style(
                ctx,
                &theme,
                ButtonProps {
                    label: "Run",
                    leading_icon: Some(PLUS),
                    disabled: Some(&disabled),
                    invalid: Some(&invalid),
                    expanded: Some(&expanded),
                    variant_source: Some(&variant),
                    ..Default::default()
                },
                ButtonEvents::default(),
                CustomStyle {
                    seen: seen.clone(),
                    layout_calls: calls.clone(),
                    shade: shade.clone(),
                },
            )
            .unwrap();
        scene
            .neighbor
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
        let id = scene.button.id();
        let surface = scene.button.surface.id();
        let icon = scene.button.leading.id();
        settled_semantic_snapshot(scene.as_mut(), ctx, (420.0, 120.0)).unwrap();
        assert_eq!(ctx.tree.size(id).unwrap().1, 40.0);
        assert_eq!(ctx.tree.size(scene.neighbor.id()).unwrap().1, 32.0);
        let padding = ctx.tree.layout(surface).unwrap().padding;
        assert_eq!([padding.left, padding.right], [21.0, 14.0]);
        assert_eq!(ctx.tree.size(icon).unwrap(), (18.0, 18.0));

        let initial_layout_calls = calls.get();
        let initial_color_calls = seen.borrow().len();
        shade.set(Color::WHITE);
        settled_semantic_snapshot(scene.as_mut(), ctx, (420., 120.)).unwrap();
        assert!(seen.borrow().len() > initial_color_calls);
        assert_eq!(ctx.tree.size(id).unwrap().1, 40.);
        variant.set(ButtonVariant::Outline);
        invalid.set(true);
        expanded.set(true);
        disabled.set(true);
        let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (420.0, 120.0)).unwrap();
        assert_eq!(
            calls.get(),
            initial_layout_calls,
            "changing visual state resolved geometry"
        );
        let state = *seen.borrow().last().unwrap();
        assert_eq!(state.variant, ButtonVariant::Outline);
        assert!(state.disabled && state.invalid && state.expanded);
        let node = snapshot
            .nodes
            .iter()
            .find(|node| node.name.as_deref() == Some("Run"))
            .unwrap();
        assert!(node.disabled && !node.focusable);

        disabled.set(false);
        theme.style.set(Style::Vega);
        theme.set_mode(Mode::Dark);
        settled_semantic_snapshot(scene.as_mut(), ctx, (420.0, 120.0)).unwrap();
        assert_eq!(scene.button.id(), id);
        assert_eq!(ctx.tree.size(id).unwrap(), (44.0, 44.0));
        assert_eq!(ctx.tree.size(scene.neighbor.id()).unwrap().1, 36.0);
        assert_eq!(seen.borrow().last().unwrap().mode, Mode::Dark);

        scene
            .button
            .configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Default",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        let retired_calls = seen.borrow().len();
        shade.set(Color::BLACK);
        settled_semantic_snapshot(scene.as_mut(), ctx, (420., 120.)).unwrap();
        assert_eq!(seen.borrow().len(), retired_calls);
    });
}

struct InvalidStyle;
impl ButtonStyle for InvalidStyle {
    fn metrics(&self, _: ButtonSize, mut base: ButtonLayout) -> ButtonLayout {
        base.padding_right = f32::NAN;
        base
    }
}

#[test]
fn invalid_custom_geometry_does_not_replace_an_existing_button_configuration() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut scene = Scene::build(ctx).unwrap();
        scene.layout();
        scene
            .button
            .configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Original",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        let id = scene.button.id();
        let before = settled_semantic_snapshot(scene.as_mut(), ctx, (420.0, 120.0)).unwrap();
        let result = scene.button.configure_with_style(
            ctx,
            &theme,
            ButtonProps {
                label: "Replacement",
                ..Default::default()
            },
            ButtonEvents::default(),
            InvalidStyle,
        );
        assert!(result.unwrap_err().to_string().contains("padding_right"));
        let after = settled_semantic_snapshot(scene.as_mut(), ctx, (420.0, 120.0)).unwrap();
        assert_eq!(scene.button.id(), id);
        assert_eq!(before.nodes, after.nodes);
    });
}

struct ThemeSensitiveStyle;
impl ButtonStyle for ThemeSensitiveStyle {
    fn metrics(&self, _: ButtonSize, mut base: ButtonLayout) -> ButtonLayout {
        if base.height == 36.0 {
            base.radius = -1.0;
        }
        base
    }
}

#[test]
fn a_live_theme_error_preserves_valid_geometry_and_recovers() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut scene = Scene::build(ctx).unwrap();
        scene.layout();
        scene
            .button
            .configure_with_style(
                ctx,
                &theme,
                ButtonProps {
                    label: "Run",
                    ..Default::default()
                },
                ButtonEvents::default(),
                ThemeSensitiveStyle,
            )
            .unwrap();
        let id = scene.button.id();
        settled_semantic_snapshot(scene.as_mut(), ctx, (420.0, 120.0)).unwrap();
        let before = ctx.tree.size(id).unwrap();
        theme.style.set(Style::Vega);
        assert!(
            settled_semantic_snapshot(scene.as_mut(), ctx, (420.0, 120.0))
                .unwrap_err()
                .to_string()
                .contains("Invalid Button style radius")
        );
        assert_eq!(ctx.tree.size(id).unwrap(), before);
        theme.style.set(Style::Nova);
        settled_semantic_snapshot(scene.as_mut(), ctx, (420.0, 120.0)).unwrap();
        assert_eq!(ctx.tree.size(id).unwrap(), before);
    });
}
