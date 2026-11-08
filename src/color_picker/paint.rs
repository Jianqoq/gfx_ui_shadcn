//! Retained decorative color surfaces. Geometry is rebuilt only for scene/extent/DPI changes.
use super::color::Hsva;
use crate::theme::{Mode, Tokens};
use gfx_ui::{
    Brush, Color,
    elements::CanvasScene,
    rendering::backend::{PaintColor, Radius, kurbo::Rect},
    utils::gradient::{ColorStop, GradientStops},
};
fn linear(colors: impl IntoIterator<Item = (f32, Color)>) -> Brush {
    Brush::Linear {
        stops: GradientStops {
            stops: colors
                .into_iter()
                .map(|(position, color)| ColorStop { position, color })
                .collect(),
        },
        p0: [0., 0.],
        p1: [1., 0.],
    }
}
pub(super) fn hue() -> Brush {
    linear((0..=6).map(|index| {
        let [r, g, b, a] = Hsva::new(f64::from(index) * 60., 1., 1., 255)
            .unwrap()
            .rgba();
        (index as f32 / 6., Color { r, g, b, a })
    }))
}
pub(super) fn alpha(color: Color) -> Brush {
    linear([
        (0., Color { a: 0, ..color }),
        (1., Color { a: 255, ..color }),
    ])
}
pub(super) fn checker(tokens: Tokens) -> CanvasScene {
    let (light, dark) = if tokens.mode == Mode::Light {
        (Color::WHITE, Color::rgb(215, 215, 215))
    } else {
        (Color::rgb(85, 85, 85), Color::rgb(50, 50, 50))
    };
    CanvasScene::new(move |canvas, metrics| {
        let width = f64::from(metrics.width);
        let height = f64::from(metrics.height);
        if width <= 0. || height <= 0. {
            return Ok(());
        }
        let paint = |color: Color| PaintColor::from_rgba8(color.r, color.g, color.b, color.a);
        canvas.push_rect(Rect::new(0., 0., width, height), Radius::ZERO, paint(light));
        const CELL: f64 = 6.;
        for row in 0..(height / CELL).ceil() as usize {
            for column in 0..(width / CELL).ceil() as usize {
                if (row + column) % 2 == 0 {
                    continue;
                }
                let x = column as f64 * CELL;
                let y = row as f64 * CELL;
                canvas.push_rect(
                    Rect::new(x, y, (x + CELL).min(width), (y + CELL).min(height)),
                    Radius::ZERO,
                    paint(dark),
                );
            }
        }
        Ok(())
    })
}
