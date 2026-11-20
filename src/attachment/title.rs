//! The attachment title's authored brush moves through the original descendant glyphs.
use super::{
    context::{Kind, Part},
    skin,
};
use crate::{
    animation_cycle::RetainedCycle,
    data,
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    text_shimmer,
    theme::Theme,
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::DynChildren,
    lib::peniko::kurbo::Point,
    macros::component,
    motion::MotionPolicy,
    text::{TextGlyphFill, TextStyle, TextStyleReading, TextStyleScope},
    var::{State, StateCell},
};
use std::{rc::Rc, time::Duration};

#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct AttachmentTitle {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    decoration: Option<Decoration>,
}

struct Decoration {
    part: Part,
    data: data::Provider,
    cycle: RetainedCycle,
    style: TextStyleReading,
    direction: LayoutDirectionReading,
    size: StateCell<(f32, f32)>,
    spread: StateCell<f32>,
    typography: Option<TextStyle>,
}

impl AttachmentTitle {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let id = self.id();
        let size = StateCell::new((0., 0.));
        let output = size.clone();
        self.root.on_layout_paint_update(ctx, move |e| {
            output.set_if_changed(e.size(id)?);
            Ok(())
        });
        self.decoration = Some(Decoration {
            part: Part::new(ctx, self.root.as_ref(), Kind::Title)?,
            data: data::Provider::new(ctx, self.root.as_ref())?,
            cycle: RetainedCycle::new(ctx, self.root.as_mut(), Duration::from_secs(2))?,
            style: ctx.text_style_reader(id, TextStyleScope::SelfAndAncestors)?,
            direction: use_layout_direction(ctx, self.root.as_ref())?,
            size,
            spread: StateCell::new(0.),
            typography: None,
        });
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let d = self.decoration.as_mut().unwrap();
        d.part.prepare(ctx)?;
        d.style.prepare(ctx)?;
        d.direction.prepare(ctx)?;
        if d.part.facts().get_val().shimmer {
            let style = d.style.source();
            let style = style.get_ref();
            let metrics = TextStyle {
                family: style.family,
                font_size: style.font_size,
                weight: style.weight,
                font_features: style.font_features.clone(),
                ..Default::default()
            };
            if d.typography.as_ref() != Some(&metrics) {
                d.spread
                    .set_if_changed(text_shimmer::spread(ctx.text_zero_advance(&metrics)?));
                d.typography = Some(metrics);
            }
        }
        Ok(())
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        let d = self.decoration.as_ref().unwrap();
        let part = &d.part;
        part.validate(ctx)?;
        let bindings = &part.bindings;
        bindings.clear();
        d.data.bind(
            ctx,
            &State::new(data::Attributes::default().with("slot", "attachment-title")),
        )?;
        skin::plain(ctx, &mut self.root, part, theme, Kind::Title)?;

        let facts = part.facts();
        let motion = theme.motion.clone();
        let policy = bindings.cell([facts.dependency(), motion.dependency()], move || {
            if facts.get_val().shimmer {
                motion.get_val()
            } else {
                MotionPolicy::Instant
            }
        });
        d.cycle.bind_policy(bindings, policy.as_state());

        let policy = policy.as_state().clone();
        let tokens = theme.tokens.clone();
        let style = d.style.source();
        let stops = bindings.value(
            [policy.dependency(), tokens.dependency(), style.dependency()],
            move || {
                policy.get_val().duration()?;
                let tokens = tokens.get_val();
                let style = style.get_ref();
                match style.color.as_ref() {
                    Some(Brush::Solid(color)) => {
                        Some(Rc::new(text_shimmer::stops(*color, tokens.mode)))
                    }
                    None => Some(Rc::new(text_shimmer::stops(tokens.foreground, tokens.mode))),
                    Some(_) => None,
                }
            },
        );
        let stops = stops.as_state().clone();
        let phase = d.cycle.phase.clone();
        let size = d.size.clone();
        let spread = d.spread.clone();
        let direction = d.direction.source();
        self.root.text_glyph_fill(bindings.value(
            [
                stops.dependency(),
                phase.dependency(),
                size.dependency(),
                spread.dependency(),
                direction.dependency(),
            ],
            move || {
                let (width, height) = size.get_val();
                let spread = spread.get_val();
                let stops = stops.get_ref();
                let stops = stops
                    .as_ref()
                    .filter(|_| width > 0. && height > 0. && spread > 0.)?;
                let mut phase = phase.get_val();
                if direction.get_val().unwrap_or_default().is_rtl() {
                    phase = 1. - phase;
                }
                let [start, end] = text_shimmer::pixel_endpoints(width, height, phase, spread);
                Some(TextGlyphFill {
                    start: Point::new(f64::from(start[0]), f64::from(start[1])),
                    end: Point::new(f64::from(end[0]), f64::from(end[1])),
                    stops: Rc::clone(stops),
                })
            },
        ));
        Ok(())
    }
}
