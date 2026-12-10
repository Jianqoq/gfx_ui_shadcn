//! Retained anchored geometry and paint transform, shared by actual native popup surfaces.
mod inputs;
pub(crate) use inputs::AnchoredInputs;

use crate::{
    anchored::{
        AnchorClipping, AnchorRect, ArrowGeometry, Collision, FlipTrace, InlineAnchor, Placement,
        Position, PositionOffsets, ResolveInput, Side,
    },
    bindings::Bindings,
    direction::{Direction, DirectionReading, use_direction},
    owner::Owner,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::Rect,
    lib::peniko::kurbo::Affine,
    scene::scene_ctx::SceneCtx,
    var::{State, StateCell},
};
use std::{cell::Cell, rc::Rc};
#[derive(Clone, Copy)]
pub struct AnchoredContentProps<'a> {
    pub anchor: &'a StateCell<Option<AnchorRect>>,
    pub position: Position,
    pub position_source: Option<&'a StateCell<Position>>,
    pub offsets: Option<&'a State<PositionOffsets>>,
    pub progress: Option<&'a StateCell<f32>>,
    pub viewport: Option<&'a StateCell<(f32, f32)>>,
    /// Equivalent to the positioner's inherited CSS direction; independent of DirectionProvider.
    pub layout_direction: Option<&'a StateCell<crate::direction::Direction>>,
}
impl<'a> AnchoredContentProps<'a> {
    pub fn new(anchor: &'a StateCell<Option<AnchorRect>>) -> Self {
        Self {
            anchor,
            position: Position::default(),
            position_source: None,
            offsets: None,
            progress: None,
            viewport: None,
            layout_direction: None,
        }
    }
}

struct PopupSizing {
    available: StateCell<Option<(f32, f32)>>,
    resume: Cell<bool>,
}

struct LazySide {
    open: StateCell<bool>,
    next: Cell<Option<Side>>,
}

#[derive(PartialEq)]
struct SizingInputs {
    anchor: AnchorRect,
    viewport: (f64, f64),
    position: Position,
    direction: Direction,
    flow: Direction,
    offset_revision: Option<u64>,
    inline_revision: Option<u64>,
    preferred_side: Option<Side>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum AnchorAvailability {
    #[default]
    VisibleReference,
    KeepOpen,
    VisibleWithinOverride,
}

pub(crate) struct AnchoredLayout {
    collision: Collision,
    pub bindings: Bindings,
    owner: Owner,
    direction: DirectionReading,
    size: StateCell<Option<(f32, f32)>>,
    origin: StateCell<(f32, f32)>,
    viewport: StateCell<(f32, f32)>,
    pub accepted: StateCell<Option<Placement>>,
    matrix: StateCell<Affine>,
    scale: StateCell<f32>,
    pub arrow: StateCell<Option<f64>>,
    sizing: Option<Rc<PopupSizing>>,
    lazy_side: Option<Rc<LazySide>>,
    entry_slide_open: Option<StateCell<bool>>,
    availability: StateCell<AnchorAvailability>,
    available: StateCell<bool>,
    reference_in_viewport: StateCell<bool>,
    anchor_clipped: StateCell<AnchorClipping>,
    pub inline_anchor: Option<State<Option<InlineAnchor>>>,
    pub bounds: StateCell<Option<AnchorRect>>,
}
impl AnchoredLayout {
    pub fn new(ctx: &mut BuildContext, root: &mut Rect) -> gfx_ui::errors::Result<Self> {
        let bindings = Bindings::default();
        bindings.attach(ctx, root.id())?;
        let owner = Owner::new(ctx, root, "Anchored content")?;
        let direction = use_direction(ctx, root)?;
        let viewport = StateCell::new(ctx.viewport_size().unwrap_or((960.0, 720.0)));
        let measured = viewport.clone();
        root.on_viewport_resize_before_layout(ctx, move |e| {
            measured.set_if_changed(e.window_size()?);
            Ok(())
        });
        Ok(Self {
            collision: Collision::Popup,
            bindings,
            owner,
            direction,
            size: StateCell::new(None),
            origin: StateCell::new((0.0, 0.0)),
            viewport,
            accepted: StateCell::new(None),
            matrix: StateCell::new(Affine::IDENTITY),
            scale: StateCell::new(ctx.scale_factor()),
            arrow: StateCell::new(None),
            sizing: None,
            lazy_side: None,
            entry_slide_open: None,
            availability: StateCell::default(),
            available: StateCell::new(false),
            reference_in_viewport: StateCell::new(false),
            anchor_clipped: StateCell::default(),
            inline_anchor: None,
            bounds: StateCell::new(None),
        })
    }
    pub fn set_collision(&mut self, collision: Collision) {
        self.collision = collision;
    }

    pub fn set_entry_slide(&mut self, open: Option<StateCell<bool>>) {
        self.entry_slide_open = open;
    }

    pub fn set_availability(&self, availability: AnchorAvailability) {
        self.availability.set_if_changed(availability);
    }

    pub fn bind_anchor_clipping(&self, source: &StateCell<AnchorClipping>) {
        let clipped = self.anchor_clipped.clone();
        self.bindings.watch(source, move |value| {
            clipped.set_if_changed(value);
        });
    }
    pub fn track_available_space(&mut self) -> StateCell<Option<(f32, f32)>> {
        self.sizing
            .get_or_insert_with(|| {
                Rc::new(PopupSizing {
                    available: StateCell::new(None),
                    resume: Cell::new(false),
                })
            })
            .available
            .clone()
    }

    pub fn enable_lazy_flip(&mut self, open: &StateCell<bool>) {
        let next = self
            .lazy_side
            .as_ref()
            .filter(|old| open.get_val() && Rc::ptr_eq(&old.open.get(), &open.get()))
            .and_then(|old| old.next.get());
        self.lazy_side = Some(Rc::new(LazySide {
            open: open.clone(),
            next: Cell::new(next),
        }));
    }

    pub fn remember_side_after_layout(&self) {
        if let Some(lazy) = &self.lazy_side
            && lazy.open.get_val()
            && let Some(placement) = self.accepted.get_val()
        {
            lazy.next.set(Some(placement.side));
        }
    }

    pub fn continue_after_sizing(&self) {
        if let Some(sizing) = &self.sizing {
            sizing.resume.set(true);
        }
    }

    pub fn size(&self) -> StateCell<Option<(f32, f32)>> {
        self.size.clone()
    }
    pub fn direction(&self) -> StateCell<crate::direction::Direction> {
        self.direction.source()
    }
    pub fn matrix(&self) -> StateCell<Affine> {
        self.matrix.clone()
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        self.direction.prepare(ctx)?;
        self.scale.set_if_changed(ctx.scale_factor());
        if let Some(viewport) = ctx.viewport_size() {
            self.viewport.set_if_changed(viewport);
        }
        Ok(())
    }
    pub fn measure(&self, ctx: &SceneCtx, popup: &Rect) -> gfx_ui::errors::Result<bool> {
        let old = self.matrix.get_val();
        self.scale.set_if_changed(ctx.scale_factor());
        let measured_size = Some(popup.get_base().get_size());
        if let Some(sizing) = &self.sizing
            && measured_size == self.size.get_val()
        {
            // A cap with no effect on layout must not resume this pass on a later resize.
            sizing.resume.set(false);
        }
        self.size.set_if_changed(measured_size);
        let parent = popup.get_base().get_parent_pos();
        let local = ctx.tree.layout(popup.id())?.location;
        self.origin
            .set_if_changed((parent.0 + local.x, parent.1 + local.y));
        Ok(old != self.matrix.get_val())
    }
    pub fn project(&self, popup: &Rect) {
        let bounds = if self.available.get_val() && self.accepted.get_val().is_some() {
            let b = popup.get_base().world_bounds();
            Some(AnchorRect {
                x: b.x0,
                y: b.y0,
                width: b.width(),
                height: b.height(),
            })
        } else {
            None
        };
        self.bounds.set_if_changed(bounds);
    }
    pub fn configure(
        &self,
        ctx: &mut BuildContext,
        root: &mut Rect,
        popup: &mut Rect,
        props: AnchoredContentProps<'_>,
        arrow_size: (f64, f64),
        viewport_override: Option<&StateCell<Option<(f32, f32)>>>,
    ) -> gfx_ui::errors::Result<()> {
        let position = props
            .position_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.position));
        position.get_val().validate()?;
        self.owner.validate(ctx)?;
        self.bindings.clear();
        self.anchor_clipped
            .set_if_changed(AnchorClipping::default());
        let b = &self.bindings;
        let viewport = props
            .viewport
            .cloned()
            .unwrap_or_else(|| self.viewport.clone());
        let viewport = if let Some(input) = viewport_override {
            let (input, fallback) = (input.clone(), viewport);
            b.cell([input.dependency(), fallback.dependency()], move || {
                input.get_val().unwrap_or_else(|| fallback.get_val())
            })
            .as_state()
            .clone()
        } else {
            viewport
        };
        let progress = props
            .progress
            .cloned()
            .unwrap_or_else(|| StateCell::new(1.0));
        let (a, s, v, p, d) = (
            props.anchor.clone(),
            self.size.clone(),
            viewport,
            position.clone(),
            self.direction.source(),
        );
        let flow = props
            .layout_direction
            .cloned()
            .unwrap_or_else(|| StateCell::new(crate::direction::Direction::Ltr));
        let collision = self.collision;
        let offsets = props.offsets.cloned();
        let offset_dependency = offsets.as_ref().map(State::dependency);
        let inline = self.inline_anchor.clone();
        let inline_dependency = inline.as_ref().map(State::dependency);
        let sizing = self.sizing.clone();
        let lazy_side = self.lazy_side.clone();
        let open_dependency = lazy_side.as_ref().map(|lazy| lazy.open.dependency());
        let trace = Cell::new(None::<(SizingInputs, FlipTrace)>);
        let reading = b.cell(
            [
                a.dependency(),
                s.dependency(),
                v.dependency(),
                p.dependency(),
                d.dependency(),
                flow.dependency(),
            ]
            .into_iter()
            .chain(offset_dependency)
            .chain(inline_dependency)
            .chain(open_dependency),
            move || {
                let open = lazy_side.as_ref().is_none_or(|lazy| lazy.open.get_val());
                if !open && let Some(lazy) = &lazy_side {
                    lazy.next.set(None);
                }
                let Some(anchor) = a.get_val().filter(|_| open) else {
                    trace.set(None);
                    if let Some(sizing) = &sizing {
                        sizing.resume.set(false);
                    }
                    return Ok(None);
                };
                let (viewport_width, viewport_height) = v.get_val();
                // Release the state borrow before invoking application callbacks.
                let callbacks = offsets.as_ref().and_then(|source| {
                    let value = source.get_ref();
                    (!value.is_empty()).then(|| (source.revision(), value.clone()))
                });
                let inline_value = inline.as_ref().and_then(|source| source.get_ref().clone());
                // Numeric positioning is already observable before layout. Callbacks need
                // measured dimensions; a legitimate measured zero is still delivered.
                let (width, height) = match s.get_val() {
                    Some(size) => size,
                    None if callbacks.is_some() => return Ok(None),
                    None => (0.0, 0.0),
                };
                let input = ResolveInput {
                    anchor,
                    inline: inline_value.as_ref(),
                    size: (width.into(), height.into()),
                    viewport: (viewport_width.into(), viewport_height.into()),
                    position: p.get_val(),
                    direction: d.get_val(),
                    flow: flow.get_val(),
                    arrow: ArrowGeometry {
                        size: arrow_size,
                        client: (f64::from(width).round(), f64::from(height).round()),
                    },
                    collision,
                    offsets: callbacks.as_ref().map(|(_, value)| value),
                    preferred_side: lazy_side.as_ref().and_then(|lazy| lazy.next.get()),
                };
                if let Some(sizing) = &sizing {
                    let key = SizingInputs {
                        anchor,
                        viewport: input.viewport,
                        position: input.position,
                        direction: input.direction,
                        flow: input.flow,
                        offset_revision: callbacks.as_ref().map(|(revision, _)| *revision),
                        inline_revision: inline.as_ref().map(State::revision),
                        preferred_side: input.preferred_side,
                    };
                    let resume = sizing.resume.replace(false);
                    let mut flip = trace
                        .take()
                        .filter(|(prior, _)| resume && *prior == key)
                        .map_or_else(FlipTrace::default, |(_, flip)| flip);
                    let result = input.resolve_with_flip(&mut flip);
                    if result.is_ok() {
                        trace.set(Some((key, flip)));
                    }
                    return result.map(Some);
                }
                input.resolve().map(Some)
            },
        );
        // Clip-only changes update the published status without rerunning collision or offset
        // callbacks. Placement is still driven by the reference's full border box.
        let geometry = reading.as_state().clone();
        let clipped = self.anchor_clipped.clone();
        let positioned = b.cell([geometry.dependency(), clipped.dependency()], move || {
            geometry.get_val().map(|measurement| {
                measurement.map(|mut result| {
                    let in_viewport = !result.placement.anchor_hidden;
                    result.placement.anchor_hidden |= clipped
                        .get_val()
                        .hidden(result.placement.side, result.reference);
                    (result, in_viewport)
                })
            })
        });
        let accepted = self.accepted.clone();
        let reference_in_viewport = self.reference_in_viewport.clone();
        let arrow = self.arrow.clone();
        let sizing = self.sizing.clone();
        let reporter = ctx.error_reporter();
        b.watch(positioned.as_state(), move |value| match value {
            Ok(value) => {
                // The renderer remembers reactive failures until the reporting owner clears them.
                // A valid placement or an unavailable anchor retires only this surface's error.
                reporter.clear();
                gfx_ui::var::batch(|| {
                    reference_in_viewport.set_if_changed(value.is_some_and(|(_, visible)| visible));
                    let value = value.map(|(result, _)| result);
                    arrow.set_if_changed(value.map(|v| v.offset));
                    if let Some(sizing) = &sizing {
                        sizing.available.set_if_changed(
                            value.map(|v| (v.available_width as f32, v.available_height as f32)),
                        );
                    }
                    accepted.set_if_changed(value.map(|v| v.placement));
                });
            }
            Err(error) => reporter.report(anyhow::Error::from(error)),
        });
        // The native Tooltip viewport override can suppress the surface independently of
        // ancestor clipping, which the hosted source uses as status only.
        let interaction = root.interaction_handle();
        let semantics = root.semantics_handle();
        let accepted = self.accepted.clone();
        let reference_in_viewport = self.reference_in_viewport.clone();
        let availability = self.availability.clone();
        let explicit = viewport_override.cloned();
        let explicit_dependency = explicit.as_ref().map(StateCell::dependency);
        let available = b.cell(
            [
                accepted.dependency(),
                reference_in_viewport.dependency(),
                availability.dependency(),
            ]
            .into_iter()
            .chain(explicit_dependency),
            move || match availability.get_val() {
                AnchorAvailability::VisibleReference => {
                    accepted.get_val().is_some_and(|p| !p.anchor_hidden)
                }
                AnchorAvailability::KeepOpen => true,
                AnchorAvailability::VisibleWithinOverride => {
                    explicit
                        .as_ref()
                        .is_none_or(|source| source.get_val().is_none())
                        || reference_in_viewport.get_val()
                }
            },
        );
        let surface_available = self.available.clone();
        b.watch(available.as_state(), move |available| {
            surface_available.set_if_changed(available);
            interaction.set_enabled(available);
            semantics.set_excluded(!available);
        });
        let (accepted, origin, paint, p, d) = (
            self.accepted.clone(),
            self.origin.clone(),
            progress.clone(),
            position,
            self.direction.source(),
        );
        let matrix = self.matrix.clone();
        let scale = self.scale.clone();
        let entry_slide_open = self.entry_slide_open.clone();
        let transform = b.cell(
            [
                accepted.dependency(),
                origin.dependency(),
                paint.dependency(),
                p.dependency(),
                d.dependency(),
                scale.dependency(),
            ]
            .into_iter()
            .chain(entry_slide_open.as_ref().map(StateCell::dependency)),
            move || {
                let Some(placement) = accepted.get_val() else {
                    return Affine::IDENTITY;
                };
                let origin = origin.get_val();
                let progress = paint.get_val().clamp(0.0, 1.0);
                let slide = if entry_slide_open.as_ref().is_none_or(StateCell::get_val) {
                    f64::from(1.0 - progress)
                } else {
                    0.0
                };
                let (sx, sy) = match placement.rendered_side(p.get_val().side, d.get_val()) {
                    Side::Top => (0.0, 8.0),
                    Side::Bottom => (0.0, -8.0),
                    Side::Left | Side::InlineStart => (8.0, 0.0),
                    Side::Right | Side::InlineEnd => (-8.0, 0.0),
                };
                Affine::translate((
                    device_position(placement.x, scale.get_val()) - f64::from(origin.0)
                        + sx * slide,
                    device_position(placement.y, scale.get_val()) - f64::from(origin.1)
                        + sy * slide,
                )) * Affine::translate(placement.origin)
                    * Affine::scale(0.95 + 0.05 * f64::from(progress))
                    * Affine::translate((-placement.origin.0, -placement.origin.1))
            },
        );
        b.watch(transform.as_state(), move |value| {
            matrix.set_if_changed(value)
        });
        let (accepted, paint, available) = (
            self.accepted.clone(),
            progress.clone(),
            self.available.clone(),
        );
        popup.opacity(&b.cell(
            [
                accepted.dependency(),
                paint.dependency(),
                available.dependency(),
            ],
            move || {
                if available.get_val() && accepted.get_val().is_some() {
                    paint.get_val()
                } else {
                    0.0
                }
            },
        ));
        // Progress changes presentation, never the caller's fitting permission. Switching the
        // policy at completion jumps fractional text/edges and detaches explicit caller bindings.
        Ok(())
    }
}

// CSS getFloatingStyles fits only the translated position, retaining fractional content width.
// floor(x + .5) also preserves Math.round's behavior for negative half-pixel coordinates.
fn device_position(value: f64, scale: f32) -> f64 {
    let scale = f64::from(scale);
    (value * scale + 0.5).floor() / scale
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn device_position_keeps_css_negative_ties_and_current_monitor_units() {
        for (v, scale, expected) in [
            (-0.5, 1.0, 0.0),
            (-1.5, 1.0, -1.0),
            (0.25, 2.0, 0.5),
            (-0.25, 2.0, 0.0),
            (2.0, 1.25, 2.4),
            (1.0, 1.5, 4.0 / 3.0),
            (62.46875, 1.0, 62.0),
        ] {
            assert!((device_position(v, scale) - expected).abs() < 1e-10);
        }
    }
}
