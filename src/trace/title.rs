//! Running Trace title uses the CSS gradient over the original retained text glyphs.
use super::family::{Kind, TracePart};
use crate::{
    animation_cycle,
    bindings::Bindings,
    direction::{Direction, DirectionReading, use_direction},
    theme::{Mode, Theme, alpha, from_oklab, mix_oklch, oklab},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::Text,
    layout::StyleExt,
    macros::component,
    motion::MotionPolicy,
    prelude::*,
    text::{TextColorReading, TextColorScope, TextEllipsize, TextOverflow, TextWrap},
    utils::gradient::{ColorStop, GradientStops},
    var::{StateCell, VarArg},
};
use std::{num::NonZeroUsize, time::Duration};

#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct TraceTitle {
    #[child]
    pub root: Text,
    #[default(None)]
    part: Option<TracePart>,
    #[default(None)]
    color: Option<TextColorReading>,
    #[default(None)]
    direction: Option<DirectionReading>,
    #[default(Bindings::default())]
    config: Bindings,
    #[default(StateCell::new(MotionPolicy::Instant))]
    cycle: StateCell<MotionPolicy>,
    #[default(None)]
    phase: Option<StateCell<f32>>,
    #[default(StateCell::default())]
    size: StateCell<(f32, f32)>,
}
impl TraceTitle {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let part = TracePart::new(ctx, self.root.as_ref(), Kind::Title, "trace-title")?;
        let id = self.id();
        self.config.attach(ctx, id)?;
        self.color = Some(ctx.text_color_reader(id, TextColorScope::Ancestors)?);
        self.direction = Some(use_direction(ctx, self.root.as_ref())?);
        self.root.min_width(px(0.0)).flex_shrink(1.0);
        self.root.wrap(TextWrap::None);
        self.root
            .ellipsize(TextEllipsize::End(NonZeroUsize::MIN))
            .overflow(TextOverflow::Clip);
        let size = self.size.clone();
        self.root.on_layout_paint_update(ctx, move |e| {
            size.set_if_changed(e.size(id)?);
            Ok(())
        });
        self.phase = Some(animation_cycle::bind(
            ctx,
            self.root.as_mut(),
            &part.bindings,
            &self.cycle,
            Duration::from_secs(2),
        ));
        self.part = Some(part);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)?;
        self.part.as_ref().unwrap().prepare(ctx)?;
        self.color.as_ref().unwrap().prepare(ctx)?;
        Ok(())
    }

    pub fn configure<'a>(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        text: impl Into<VarArg<'a, String>>,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        let b = &self.config;
        b.clear();
        let facts = part.facts();
        let motion = theme.motion.clone();
        let policy = b.cell([facts.dependency(), motion.dependency()], move || {
            if facts.get_val().shimmer {
                motion.get_val()
            } else {
                MotionPolicy::Instant
            }
        });
        let cycle = self.cycle.clone();
        b.watch(policy.as_state(), move |value| cycle.set_if_changed(value));
        let cycle = self.cycle.clone();
        let inherited = self.color.as_ref().unwrap().source().clone();
        let tokens = theme.tokens.clone();
        let paint = b.value(
            [
                inherited.dependency(),
                tokens.dependency(),
                cycle.dependency(),
            ],
            move || {
                let tokens = tokens.get_val();
                let base = inherited
                    .get_ref()
                    .clone()
                    .unwrap_or(Brush::Solid(tokens.foreground));
                let stops = match base {
                    Brush::Solid(color) if cycle.get_val().duration().is_some() => {
                        Some(shimmer_stops(color, tokens.mode))
                    }
                    _ => None,
                };
                (base, stops)
            },
        );
        let paint = paint.as_state().clone();
        let phase = self.phase.as_ref().unwrap().clone();
        let direction = self.direction.as_ref().unwrap().source();
        let size = self.size.clone();
        self.root.text(text).color(b.value(
            [
                paint.dependency(),
                size.dependency(),
                direction.dependency(),
                phase.dependency(),
            ],
            move || {
                let state = paint.get_ref();
                let (width, height) = size.get_val();
                let Some(stops) = state.1.as_ref().filter(|_| width > 0.0 && height > 0.0) else {
                    return state.0.clone();
                };
                let phase = phase.get_val();
                let phase = if direction.get_val() == Direction::Rtl {
                    1.0 - phase
                } else {
                    phase
                };
                let (p0, p1) = shimmer_endpoints(width, height, phase);
                Brush::Linear {
                    stops: stops.clone(),
                    p0,
                    p1,
                }
            },
        ));
        Ok(())
    }
}

pub(super) fn shimmer_stops(base: Color, mode: Mode) -> GradientStops {
    let highlight = if mode == Mode::Dark {
        let [l, a, b] = oklab(base);
        from_oklab(
            [(l + 0.4).clamp(0.8, 1.0), a, b],
            (f64::from(base.a) / 255.0 + 0.4).min(1.0),
        )
    } else {
        alpha(base, 0.2)
    };
    let mid = mix_oklch(highlight, base, 0.5);
    GradientStops {
        stops: [
            (0.0, base),
            (0.25, mid),
            (0.5, highlight),
            (0.75, mid),
            (1.0, base),
        ]
        .into_iter()
        .map(|(position, color)| ColorStop { position, color })
        .collect(),
    }
}

pub(super) fn shimmer_endpoints(width: f32, height: f32, phase: f32) -> ([f32; 2], [f32; 2]) {
    // CSS: 3ch + 40px at the 14px Trace line size. Inter's zero is 1292 / 2048 em.
    // The gradient's middle follows background-position in its 200% + 2*spread image.
    const SPREAD: f32 = 40.0 + 3.0 * 14.0 * (1292.0 / 2048.0);
    let (sin, cos) = 20.0_f32.to_radians().sin_cos();
    let center = -SPREAD + (width + 2.0 * SPREAD) * phase;
    let dx = SPREAD * cos;
    let dy = SPREAD * sin;
    (
        [(center - dx) / width, 0.5 - dy / height],
        [(center + dx) / width, 0.5 + dy / height],
    )
}
