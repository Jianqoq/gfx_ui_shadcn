//! Inspect bound native Rect properties, not an independent palette-only implementation.
use super::*;
use gfx_ui::{
    props::{RectShadow, RectShadowLayer},
    testing::with_build_context,
};

#[test]
fn vega_applies_both_official_shadow_sm_layers_and_live_nova_removes_them() {
    with_build_context(|ctx| {
        let mut thumb = Thumb::build(ctx).unwrap();
        let model = Model::new(ctx, thumb.as_ref(), StateCell::new(Direction::Ltr)).unwrap();
        model
            .configure(
                ctx,
                &SliderState::new(crate::slider::SliderValue::Array(vec![20., 70.])),
                SliderEvents::default(),
            )
            .unwrap();
        let theme = Theme::new(crate::theme::Mode::Light, Style::Vega);
        let part = Rc::new(Part::new(0, false));
        let pointer = pointer::Pointer::new(
            Rc::new(RefCell::new(vec![part.clone()])),
            thumb.get_base().get_redraw_signal(),
        );
        thumb
            .configure(
                ctx,
                &theme,
                model.context(),
                pointer,
                part,
                layers::Layers::default(),
            )
            .unwrap();
        let expected = vec![
            RectShadowLayer::new(
                RectShadow::new(0., 1., 1.5).outer().strength(0.1),
                Color::BLACK,
            ),
            RectShadowLayer::new(
                RectShadow::new(0., 1., 1.)
                    .outer()
                    .spread(-1.)
                    .strength(0.1),
                Color::BLACK,
            ),
        ];
        assert_eq!(
            thumb.inner.visual.get_shadows(),
            expected,
            "Vega shadow-sm must retain its two independently spread source layers"
        );
        theme.style.set(Style::Nova);
        assert!(thumb.inner.visual.get_shadows().is_empty());
        theme.style.set(Style::Vega);
        assert_eq!(thumb.inner.visual.get_shadows(), expected);
    });
}

#[test]
fn physical_press_keeps_only_novas_ring_when_hover_ends_without_inventing_focus_paint() {
    with_build_context(|ctx| {
        let mut root = Rect::build(ctx).unwrap();
        let scope = Bindings::default();
        scope.attach(ctx, root.id()).unwrap();
        let hover = StateCell::new(false);
        let pressed = StateCell::new(false);
        let theme = Theme::default();
        skin::bind(
            &mut root,
            &scope,
            &theme,
            &hover,
            &pressed,
            &StateCell::new(pointer::HoverCapture::Free),
            0,
        );
        assert_eq!(root.get_ring_width(), Some(0.));
        pressed.set(true);
        assert_eq!(root.get_ring_width(), Some(3.));
        theme.style.set(Style::Vega);
        assert_eq!(
            root.get_ring_width(),
            Some(0.),
            "Vega has no active:ring rule"
        );
        hover.set(true);
        assert_eq!(root.get_ring_width(), Some(4.));
        pressed.set(false);
        assert_eq!(root.get_ring_width(), Some(4.));
        hover.set(false);
        assert_eq!(root.get_ring_width(), Some(0.));
        theme.style.set(Style::Nova);
        hover.set(true);
        assert_eq!(root.get_ring_width(), Some(3.));
        hover.set(false);
        assert_eq!(root.get_ring_width(), Some(0.));
    });
}
