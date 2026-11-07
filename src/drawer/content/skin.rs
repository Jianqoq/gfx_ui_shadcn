//! Authored border, flex and viewport rules; gestures update the view transform only.
use super::{Controller, DrawerSurface, Member, Motion};
use crate::{
    bindings::Bindings,
    dialog::Presentation,
    drawer::{DrawerDirection, model::Geometry},
    motion,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{Dimension, Display, LengthPercentageAuto, Overflow},
    },
    motion::{Ease, MotionPolicy},
    prelude::*,
    props::{BorderRadius, BorderWidths},
    text::TextStyle,
    var::StateCell,
};
use std::time::Duration;

pub(super) struct Sources<'a> {
    pub controller: &'a Controller,
    pub stack: &'a Member,
    pub motion: &'a Motion,
    pub progress: &'a StateCell<f32>,
}
fn direction<T: Copy + PartialEq + 'static>(
    scope: &Bindings,
    geometry: &StateCell<Geometry>,
    map: impl Fn(DrawerDirection) -> T + 'static,
) -> gfx_ui::var::DerivedCell<T> {
    let geometry = geometry.clone();
    scope.cell([geometry.dependency()], move || {
        map(geometry.get_val().direction)
    })
}
fn edge(
    scope: &Bindings,
    geometry: &StateCell<Geometry>,
    excluded: DrawerDirection,
) -> gfx_ui::var::DerivedCell<LengthPercentageAuto> {
    let geometry = geometry.clone();
    scope.cell([geometry.dependency()], move || {
        let value = geometry.get_val();
        if value.direction == excluded {
            LengthPercentageAuto::auto()
        } else {
            LengthPercentageAuto::length(value.inset)
        }
    })
}

pub(super) fn configure<W: Widget + StyleExt + 'static>(
    surface: &mut DrawerSurface<W>,
    ctx: &mut BuildContext,
    theme: &Theme,
    scope: &Bindings,
    sources: Sources<'_>,
) -> gfx_ui::errors::Result<()> {
    let Sources {
        controller,
        stack,
        motion: gesture,
        progress,
    } = sources;
    let geometry = &controller.geometry;
    let viewport = &controller.viewport;
    let nested = &stack.stack;
    let p = &mut surface.popup;
    let (g, v) = (geometry.clone(), viewport.clone());
    let width = scope.cell([g.dependency(), v.dependency()], move || {
        let value = g.get_val();
        let width = v.get_val().0;
        Dimension::length(if value.direction.vertical() {
            (width - 2.0 * value.inset).max(0.0)
        } else if width >= 640.0 {
            384.0
        } else {
            width * 0.75
        })
    });
    let (g, v, points, nested_height) = (
        geometry.clone(),
        viewport.clone(),
        controller.points.clone(),
        nested.clone(),
    );
    let height = scope.cell(
        [
            g.dependency(),
            v.dependency(),
            points.dependency(),
            nested_height.dependency(),
        ],
        move || {
            let value = g.get_val();
            let height = v.get_val().1;
            if !value.direction.vertical() {
                return Dimension::length((height - 2.0 * value.inset).max(0.0));
            }
            if nested_height.get_val().height > 0.0 {
                return Dimension::length(nested_height.get_val().height);
            }
            if points.get_ref().is_empty() {
                Dimension::auto()
            } else {
                Dimension::length(height)
            }
        },
    );
    let (g, v) = (geometry.clone(), viewport.clone());
    let max_height = scope.cell([g.dependency(), v.dependency()], move || {
        if g.get_val().direction.vertical() {
            LengthPercentageAuto::length((v.get_val().1 - 96.0).max(0.0))
        } else {
            LengthPercentageAuto::auto()
        }
    });
    let g = geometry.clone();
    let tokens = theme.tokens.clone();
    let radius = scope.cell([g.dependency(), tokens.dependency()], move || {
        let radius = tokens.get_val().radius * 1.4;
        match g.get_val().direction {
            DrawerDirection::Down => BorderRadius::top(radius),
            DrawerDirection::Up => BorderRadius::bottom(radius),
            DrawerDirection::Left => BorderRadius::right(radius),
            DrawerDirection::Right => BorderRadius::left(radius),
        }
    });
    let widths = direction(scope, geometry, |d| match d {
        DrawerDirection::Down => BorderWidths::top(1.0),
        DrawerDirection::Up => BorderWidths::bottom(1.0),
        DrawerDirection::Left => BorderWidths::right(1.0),
        DrawerDirection::Right => BorderWidths::left(1.0),
    });
    let tokens = theme.tokens.clone();
    let stack_color = nested.clone();
    let background = scope.value([tokens.dependency(), stack_color.dependency()], move || {
        let color = tokens.get_val().popover;
        Brush::Solid(if stack_color.get_val().count > 0 {
            // The native surface has no general subtree brightness filter. Only its own
            // opaque recipe fill is darkened; arbitrary children retain authored colors.
            Color::rgba(
                (f32::from(color.r) * 0.95).round() as u8,
                (f32::from(color.g) * 0.95).round() as u8,
                (f32::from(color.b) * 0.95).round() as u8,
                f32::from(color.a) / 255.0,
            )
        } else {
            color
        })
    });
    let tokens = theme.tokens.clone();
    p.position(absolute())
        .inset_left(&edge(scope, geometry, DrawerDirection::Right))
        .inset_right(&edge(scope, geometry, DrawerDirection::Left))
        .inset_top(&edge(scope, geometry, DrawerDirection::Down))
        .inset_bottom(&edge(scope, geometry, DrawerDirection::Up))
        .width(&width)
        .height(&height)
        .max_height(&max_height)
        .min_height(px(0.0))
        .flex_direction(&direction(scope, geometry, |d| {
            if d.vertical() {
                flex_column()
            } else {
                flex_row()
            }
        }))
        .border_radius(&radius)
        .border_widths(&widths)
        .color(background.clone())
        .border_color(scope.value([tokens.dependency()], move || {
            Brush::Solid(tokens.get_val().border)
        }));

    let owner = p.id();
    let (layers, policy) = (nested.clone(), theme.motion.clone());
    let tuck = scope.cell([layers.dependency(), policy.dependency()], move || {
        let layers = layers.get_val();
        let fraction = (layers.count as f32 - layers.progress).max(0.0);
        (
            fraction,
            transition(policy.get_val(), layers.swiping, 450),
            Presentation::DRAWER_POPUP_EASE,
        )
    });
    let tuck = motion::bind_target(ctx, owner, scope, tuck.as_state());
    let (g, v, size, offset, progress, nested_height) = (
        geometry.clone(),
        viewport.clone(),
        gesture.measured.clone(),
        gesture.offset.clone(),
        progress.clone(),
        nested.clone(),
    );
    let transform = scope.cell(
        [
            g.dependency(),
            v.dependency(),
            size.dependency(),
            offset.dependency(),
            progress.dependency(),
            tuck.dependency(),
            nested_height.dependency(),
        ],
        move || {
            let value = g.get_val();
            let (width, own_height) = size.get_val();
            let front = nested_height.get_val().height;
            let height = if front > 0.0 {
                front.min((v.get_val().1 - 96.0).max(0.0))
            } else {
                own_height
            };
            let extent = value.direction.main((width, height));
            let tuck = tuck.get_val();
            let scale = (1.0 - 0.05 * tuck).clamp(0.0, 1.0);
            let resting = offset.get_val() - (tuck * 16.0) - (1.0 - scale) * extent;
            let closed = extent + value.inset + 2.0;
            let distance = f64::from(
                (closed + (resting - closed) * progress.get_val()) * value.direction.sign(),
            );
            let (move_by, origin) = match value.direction {
                DrawerDirection::Down => {
                    ((0.0, distance), (f64::from(width) / 2.0, f64::from(height)))
                }
                DrawerDirection::Up => ((0.0, distance), (f64::from(width) / 2.0, 0.0)),
                DrawerDirection::Left => ((distance, 0.0), (0.0, f64::from(own_height) / 2.0)),
                DrawerDirection::Right => (
                    (distance, 0.0),
                    (f64::from(width), f64::from(own_height) / 2.0),
                ),
            };
            Affine::translate(move_by)
                * Affine::translate(origin)
                * Affine::scale(f64::from(scale))
                * Affine::translate((-origin.0, -origin.1))
        },
    );
    p.translate(&transform);

    let overlay = |duration, ease| {
        let (layers, policy) = (nested.clone(), theme.motion.clone());
        let source = scope.cell([layers.dependency(), policy.dependency()], move || {
            let layers = layers.get_val();
            let alpha = if layers.count == 0 || layers.swiping {
                1.0
            } else {
                0.0
            };
            (alpha, transition(policy.get_val(), false, duration), ease)
        });
        motion::bind_target(ctx, owner, scope, source.as_state())
    };
    let mut overlay = overlay;
    surface.handle.pill.opacity(&overlay(200, motion::CSS_EASE));
    surface
        .body
        .opacity(&overlay(300, Ease::CubicBezier(0.45, 1.005, 0.0, 1.005)));

    let g = geometry.clone();
    surface
        .handle
        .display(&scope.cell([g.dependency()], move || {
            if g.get_val().handle {
                Display::Flex
            } else {
                Display::None
            }
        }));
    surface
        .body
        .color(Color::TRANSPARENT)
        .flex_direction(flex_column())
        .flex_grow(1.0)
        .flex_shrink(1.0)
        .min_height(px(0.0))
        .min_width(px(0.0))
        .overflow_x(Overflow::Hidden)
        .overflow_y(Overflow::Hidden)
        .border_radius(&radius)
        .clip_children(true);
    surface
        .children
        .flex_grow(1.0)
        .min_width(px(0.0))
        .min_height(px(0.0));
    let tokens = theme.tokens.clone();
    ctx.provide_default_text_style(
        surface.body.id(),
        scope.value([tokens.dependency()], move || TextStyle {
            family: Some(FONT_FAMILY),
            font_size: Some(14.0),
            line_height: Some(20.0.into()),
            color: Some(Brush::Solid(tokens.get_val().popover_foreground)),
            ..Default::default()
        }),
    )?;

    let length = |axis| {
        direction(scope, geometry, move |d| {
            if d.vertical() == axis {
                Dimension::length(48.0)
            } else {
                Dimension::percent(1.0)
            }
        })
    };
    let offset = |edge| {
        direction(scope, geometry, move |d| {
            if d == edge {
                LengthPercentageAuto::percent(1.0)
            } else if d.vertical() != edge.vertical() {
                LengthPercentageAuto::length(0.0)
            } else {
                LengthPercentageAuto::auto()
            }
        })
    };
    let front = nested.clone();
    surface
        .bleed
        .position(absolute())
        .width(&length(false))
        .height(&length(true))
        .inset_top(&offset(DrawerDirection::Down))
        .inset_bottom(&offset(DrawerDirection::Up))
        .inset_left(&offset(DrawerDirection::Right))
        .inset_right(&offset(DrawerDirection::Left))
        .visible(&scope.cell([front.dependency()], move || front.get_val().count == 0))
        .color(background);
    Ok(())
}

fn transition(policy: MotionPolicy, immediate: bool, ms: u64) -> MotionPolicy {
    if immediate || policy == MotionPolicy::Instant {
        MotionPolicy::Instant
    } else {
        MotionPolicy::Animated(Duration::from_millis(ms))
    }
}
