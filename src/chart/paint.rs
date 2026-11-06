use super::layout::{Anchor, ChartTick, Cursor, Layout, VerticalAnchor};
use crate::theme::{Tokens, alpha};
use gfx_ui::{
    Color,
    elements::CanvasScene,
    lib::cosmic_text::{Align, Family, Wrap},
    rendering::backend::{
        Canvas, FillRule, PaintColor, Radius, TextAttrs, TextContext, TextFontSystem,
        TextLayoutOptions,
        kurbo::{Affine, BezPath, Cap, Circle, Line, Point, Stroke},
    },
};
use std::rc::Rc;

const TOLERANCE: f64 = 0.08;

pub(super) fn axes(layout: Rc<Layout>, tokens: Tokens) -> CanvasScene {
    CanvasScene::with_text(move |canvas, _, fonts, text| {
        let geometry = &layout.geometry;
        let grid = if layout.polar {
            tokens.border
        } else {
            alpha(tokens.border, 0.5)
        };
        for line in &geometry.grid {
            stroke(canvas, line, grid, 1.0);
        }
        // Recharts 3.8 uses separate Cartesian tick-label groups, so the pinned
        // wrapper's nested tick-text selector leaves these SVG defaults intact.
        let shade = if layout.polar { 128 } else { 102 };
        let color = paint(Color::rgb(shade, shade, shade));
        let extent = (geometry.viewport.width() * 2.0).max(32.0);
        for tick in geometry
            .x_ticks
            .iter()
            .chain(&geometry.y_ticks)
            .chain(&geometry.polar_ticks)
        {
            axis_text(canvas, text, fonts, tick, color, extent);
        }
        Ok(())
    })
}

pub(super) fn marks(layout: Rc<Layout>) -> CanvasScene {
    CanvasScene::new(move |canvas, _| {
        let geometry = &layout.geometry;
        for mark in &geometry.marks {
            if let Some(color) = mark.fill {
                canvas.push_path(
                    mark.path.clone(),
                    paint(color),
                    Affine::IDENTITY,
                    FillRule::NonZero,
                    TOLERANCE,
                );
            }
            if let Some((color, width)) = mark.stroke {
                stroke(canvas, &mark.path, color, width);
            }
        }
        Ok(())
    })
}

pub(super) fn cursor(layout: Rc<Layout>, active: Option<usize>, tokens: Tokens) -> CanvasScene {
    CanvasScene::new(move |canvas, _| {
        let Some(index) = active else {
            return Ok(());
        };
        match layout.cursor(index) {
            Cursor::None => {}
            Cursor::Band(rect) => {
                canvas.push_rect(rect, Radius::ZERO, paint(tokens.muted));
            }
            Cursor::Line(x) => {
                let plot = layout.geometry.plot;
                canvas.push_stroke(
                    Line::new((x, plot.y0), (x, plot.y1)),
                    Stroke::new(1.0).with_caps(Cap::Butt),
                    paint(tokens.border),
                    Affine::IDENTITY,
                    FillRule::NonZero,
                    TOLERANCE,
                );
            }
        }
        Ok(())
    })
}

pub(super) fn highlight(layout: Rc<Layout>, active: Option<usize>) -> CanvasScene {
    CanvasScene::new(move |canvas, _| {
        let Some(index) = active else {
            return Ok(());
        };
        for &(point, color) in layout.dots(index) {
            canvas.push_circle(Circle::new(point, 4.0), paint(color));
        }
        Ok(())
    })
}

fn paint(color: Color) -> PaintColor {
    PaintColor::from_rgba8(color.r, color.g, color.b, color.a)
}

fn stroke(canvas: &mut Canvas, path: &BezPath, color: Color, width: f64) {
    if width > 0.0 {
        canvas.push_stroke(
            path,
            Stroke::new(width).with_caps(Cap::Butt),
            paint(color),
            Affine::IDENTITY,
            FillRule::NonZero,
            TOLERANCE,
        );
    }
}

fn axis_text(
    canvas: &mut Canvas,
    text: &mut TextContext,
    fonts: &mut TextFontSystem,
    tick: &ChartTick,
    color: PaintColor,
    extent: f64,
) {
    let (align, dx) = match tick.anchor {
        Anchor::Center => (Align::Center, extent / 2.0),
        Anchor::Start => (Align::Left, 0.0),
        Anchor::End => (Align::Right, extent),
    };
    let line = text.layout(
        fonts,
        TextLayoutOptions::new(&tick.label, 12.0)
            .with_attrs(TextAttrs::new().family(Family::Name("Inter")))
            .with_alignment(Some(align))
            .with_line_height(16.0)
            .with_size(Some(extent as f32), None)
            .with_wrap(Wrap::None),
    );
    let dy = match tick.vertical {
        VerticalAnchor::Top => -3.0,
        VerticalAnchor::Middle => -8.0,
        VerticalAnchor::Bottom => -12.0,
    };
    canvas.push_text_layout(
        &line,
        Point::new(tick.position.x - dx, tick.position.y + dy),
        color,
    );
}
