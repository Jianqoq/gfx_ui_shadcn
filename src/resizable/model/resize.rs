//! Native input, programmatic writes and collapse share the same constrained solver.
use super::{Model, Runtime, ordered_layout, parts::HandlePhase, validate_input_layout};
use crate::resizable::{
    PanelLength, PanelSize, ResizableLayout, ResizableOrientation,
    geometry::Target,
    math::{self, Source},
};
use gfx_ui::{
    ids::ElementId,
    input::{CursorIcon, NamedKey},
    lib::peniko::kurbo::{Affine, Point},
};
use std::time::{Duration, Instant};

pub(super) struct Capture {
    owner: ElementId,
    target: Target,
    start: f64,
    inverse: Affine,
    extent: f64,
    initial: Vec<f64>,
    last: f64,
    moved: bool,
    blocked: Option<BlockedDirection>,
}

#[derive(Clone, Copy)]
enum BlockedDirection {
    Negative,
    Positive,
}

impl Model {
    pub fn get_layout(&self) -> ResizableLayout {
        let state = self.state.borrow();
        if self.alive.get() && state.measured {
            state.layout_map()
        } else {
            ResizableLayout::new()
        }
    }

    pub fn set_layout(&self, layout: &ResizableLayout) -> anyhow::Result<ResizableLayout> {
        self.ensure_live()?;
        validate_input_layout(layout)?;
        let mut state = self.state.borrow_mut();
        if !state.measured {
            return Ok(ResizableLayout::new());
        }
        let mut next = ordered_layout(&state.panel_keys, layout).ok_or_else(|| {
            anyhow::anyhow!("Resizable layout must name every current panel exactly once")
        })?;
        math::validate(&mut next, &state.constraints);
        self.abort_drag(&mut state);
        self.remember_expanded(&mut state, &next);
        Self::apply_weights(&mut state, next);
        self.update_readings(&mut state);
        let result = state.layout_map();
        drop(state);
        self.notify(true)?;
        Ok(result)
    }

    pub fn get_size(&self, id: ElementId) -> anyhow::Result<PanelSize> {
        self.ensure_live()?;
        let state = self.state.borrow();
        let index = Self::panel_index(&state, id)?;
        Ok(PanelSize {
            as_percentage: state.layout[index],
            in_pixels: state.panels[index].pixels.get(),
        })
    }

    pub fn is_collapsed(&self, id: ElementId) -> anyhow::Result<bool> {
        self.ensure_live()?;
        let state = self.state.borrow();
        let index = Self::panel_index(&state, id)?;
        Ok(state.constraints[index].collapsed == Some(state.layout[index]))
    }

    pub fn resize_panel(&self, id: ElementId, value: PanelLength) -> anyhow::Result<()> {
        self.ensure_live()?;
        value.validate()?;
        let mut state = self.state.borrow_mut();
        let index = Self::panel_index(&state, id)?;
        let mut units = state.units;
        units.span = state.geometry.extent;
        units.em = state.panels[index].props.borrow().font_size;
        if let Some(size) = value.percent(units) {
            self.resize_panel_to(&mut state, index, size);
        }
        drop(state);
        self.notify(true)
    }

    pub fn collapse_panel(&self, id: ElementId, collapse: bool) -> anyhow::Result<()> {
        self.ensure_live()?;
        let mut state = self.state.borrow_mut();
        let index = Self::panel_index(&state, id)?;
        let c = state.constraints[index];
        let current = state.layout[index];
        if let Some(collapsed) = c.collapsed {
            if collapse && current != collapsed {
                state.panels[index].expand_to.set(Some(current));
                self.resize_panel_to(&mut state, index, collapsed);
            } else if !collapse && current == collapsed {
                let size = state.panels[index].expand_to.get().unwrap_or(c.min);
                self.resize_panel_to(&mut state, index, if size == 0. { 1. } else { size });
            }
        }
        drop(state);
        self.notify(true)
    }

    fn ensure_live(&self) -> anyhow::Result<()> {
        anyhow::ensure!(self.alive.get(), "ResizablePanelGroup has retired");
        Ok(())
    }

    fn panel_index(state: &Runtime, id: ElementId) -> anyhow::Result<usize> {
        anyhow::ensure!(state.measured, "ResizablePanelGroup has no measured layout");
        state
            .panels
            .iter()
            .position(|panel| panel.id == id && panel.alive.get())
            .ok_or_else(|| anyhow::anyhow!("ResizablePanel is not mounted in this group"))
    }

    fn resize_panel_to(&self, state: &mut Runtime, index: usize, target: f64) {
        if state.layout.len() < 2 {
            return;
        }
        let delta = target - state.layout[index];
        self.abort_drag(state);
        if index + 1 == state.layout.len() {
            self.apply_delta(state, index - 1, -delta, Source::Imperative);
        } else {
            self.apply_delta(state, index, delta, Source::Imperative);
        }
    }

    pub fn hover(&self, handle: Option<ElementId>) {
        let mut state = self.state.borrow_mut();
        let handle = handle.filter(|_| !self.disabled.get_val());
        if state.hovered == handle || state.drag.is_some() {
            return;
        }
        for part in &state.handles {
            let phase = if handle == Some(part.id) {
                HandlePhase::Hover
            } else {
                HandlePhase::Inactive
            };
            part.phase.set_if_changed(phase);
        }
        state.hovered = handle;
    }

    pub fn target(&self, point: (f32, f32)) -> Option<Target> {
        if !self.alive.get() || self.disabled.get_val() {
            return None;
        }
        let state = self.state.borrow();
        if !state.measured {
            return None;
        }
        state.geometry.hit(point, self.hit_size.get())
    }

    pub fn cursor(&self) -> Option<CursorIcon> {
        self.cursor_for(None)
    }

    fn cursor_for(&self, blocked: Option<BlockedDirection>) -> Option<CursorIcon> {
        (!self.disable_cursor.get() && !self.disabled.get_val()).then(|| {
            match (self.orientation.get_val(), blocked) {
                (ResizableOrientation::Horizontal, Some(BlockedDirection::Negative)) => {
                    CursorIcon::EResize
                }
                (ResizableOrientation::Horizontal, Some(BlockedDirection::Positive)) => {
                    CursorIcon::WResize
                }
                (ResizableOrientation::Vertical, Some(BlockedDirection::Negative)) => {
                    CursorIcon::SResize
                }
                (ResizableOrientation::Vertical, Some(BlockedDirection::Positive)) => {
                    CursorIcon::NResize
                }
                (ResizableOrientation::Horizontal, None) => CursorIcon::EwResize,
                (ResizableOrientation::Vertical, None) => CursorIcon::NsResize,
            }
        })
    }

    pub fn begin(&self, owner: ElementId, target: Target, point: (f32, f32)) {
        let mut state = self.state.borrow_mut();
        if self.disabled.get_val()
            || !state.measured
            || state.geometry.extent <= 0.
            || state.drag.is_some()
        {
            return;
        }
        let Some(inverse) = state.geometry.inverse else {
            return;
        };
        let start = self.coordinate(inverse, point);
        state.drag = Some(Capture {
            owner,
            target,
            start,
            inverse,
            extent: state.geometry.extent,
            initial: state.layout.clone(),
            last: start,
            moved: false,
            blocked: None,
        });
        for part in &state.handles {
            let phase = if target.handle == Some(part.id) {
                HandlePhase::Active
            } else {
                HandlePhase::Inactive
            };
            part.phase.set_if_changed(phase);
        }
        state.hovered = None;
    }

    fn dragging(&self, owner: ElementId) -> bool {
        self.state
            .borrow()
            .drag
            .as_ref()
            .is_some_and(|drag| drag.owner == owner)
    }

    pub fn native_drag_cursor(
        &self,
        owner: ElementId,
        point: (f32, f32),
    ) -> anyhow::Result<Option<CursorIcon>> {
        if !self.dragging(owner) {
            return Ok(None);
        }
        self.move_drag(point)?;
        // The layout callback can replace or retire the capture synchronously.
        let state = self.state.borrow();
        Ok(state
            .drag
            .as_ref()
            .filter(|drag| drag.owner == owner)
            .and_then(|drag| self.cursor_for(drag.blocked)))
    }

    fn move_drag(&self, point: (f32, f32)) -> anyhow::Result<()> {
        let mut state = self.state.borrow_mut();
        if self.disabled.get_val() {
            return Ok(());
        }
        let Some(drag) = state.drag.as_mut() else {
            return Ok(());
        };
        let coordinate = self.coordinate(drag.inverse, point);
        if !coordinate.is_finite() || coordinate == drag.last {
            return Ok(());
        }
        drag.last = coordinate;
        drag.moved = true;
        let delta = (coordinate - drag.start) / drag.extent * 100.;
        let pivot = drag.target.pivot;
        let changed = self.apply_delta(&mut state, pivot, delta, Source::Pointer);
        // Upstream marks a direction only when an axial move with nonzero total delta
        // leaves the committed layout unchanged. Perpendicular moves retain the flag.
        state.drag.as_mut().unwrap().blocked = if changed || delta == 0. {
            None
        } else if delta < 0. {
            Some(BlockedDirection::Negative)
        } else {
            Some(BlockedDirection::Positive)
        };
        drop(state);
        self.notify(false)
    }

    pub fn finish(
        &self,
        owner: ElementId,
        point: (f32, f32),
        cancelled: bool,
        released_over_target: bool,
    ) -> anyhow::Result<()> {
        let mut state = self.state.borrow_mut();
        if state.drag.as_ref().is_none_or(|drag| drag.owner != owner) {
            return Ok(());
        }
        let drag = state.drag.take().unwrap();
        Self::clear_hover(&mut state);
        if !cancelled
            && released_over_target
            && !drag.moved
            && !self.disabled.get_val()
            && let Some(id) = drag.target.handle
        {
            let now = Instant::now();
            let previous = state.last_click.replace((id, point, now));
            if previous.is_some_and(|(previous_id, (x, y), time)| {
                previous_id == id
                    && now.duration_since(time) <= Duration::from_millis(500)
                    && (point.0 - x).abs() <= 4.
                    && (point.1 - y).abs() <= 4.
            }) {
                state.last_click = None;
                if let Some(index) = [drag.target.pivot, drag.target.pivot + 1]
                    .into_iter()
                    .find(|&index| state.constraints[index].default.is_some())
                {
                    let default = state.constraints[index].default.unwrap();
                    self.resize_panel_to(&mut state, index, default);
                }
            }
        } else {
            state.last_click = None;
        }
        drop(state);
        self.notify(true)
    }

    pub fn key(
        &self,
        handle: ElementId,
        key: &NamedKey,
        shift: bool,
    ) -> anyhow::Result<Option<ElementId>> {
        let mut state = self.state.borrow_mut();
        if self.disabled.get_val() || !state.measured || state.drag.is_some() {
            return Ok(None);
        }
        if *key == NamedKey::F6 {
            let handles = &state.handles;
            return Ok(handles.iter().position(|p| p.id == handle).map(|index| {
                let next = if shift {
                    (index + handles.len() - 1) % handles.len()
                } else {
                    (index + 1) % handles.len()
                };
                handles[next].id
            }));
        }
        let Some(pivot) = state
            .geometry
            .targets
            .iter()
            .find(|target| target.handle == Some(handle))
            .map(|target| target.pivot)
        else {
            return Ok(None);
        };
        let delta = match (self.orientation.get_val(), key) {
            (ResizableOrientation::Horizontal, NamedKey::ArrowLeft)
            | (ResizableOrientation::Vertical, NamedKey::ArrowUp) => -5.,
            (ResizableOrientation::Horizontal, NamedKey::ArrowRight)
            | (ResizableOrientation::Vertical, NamedKey::ArrowDown) => 5.,
            (_, NamedKey::Home) => -100.,
            (_, NamedKey::End) => 100.,
            (_, NamedKey::Enter) => {
                let limits = state.constraints[pivot];
                let Some(collapsed) = limits.collapsed else {
                    return Ok(None);
                };
                let before = state.layout[pivot];
                let after = if before == collapsed {
                    state
                        .expanded
                        .get(&state.panel_keys[pivot])
                        .copied()
                        .unwrap_or(limits.min)
                } else {
                    collapsed
                };
                after - before
            }
            _ => return Ok(None),
        };
        self.apply_delta(&mut state, pivot, delta, Source::Keyboard);
        drop(state);
        self.notify(true)?;
        Ok(None)
    }

    pub fn accessibility_resize(&self, handle: ElementId, value: f64) -> anyhow::Result<()> {
        anyhow::ensure!(value.is_finite(), "Resizable splitter needs a finite value");
        let mut state = self.state.borrow_mut();
        if self.disabled.get_val() || !state.measured || state.drag.is_some() {
            return Ok(());
        }
        if let Some(pivot) = state
            .geometry
            .targets
            .iter()
            .find(|target| target.handle == Some(handle))
            .map(|target| target.pivot)
        {
            let delta = value.clamp(0., 100.) - state.layout[pivot];
            self.apply_delta(&mut state, pivot, delta, Source::Imperative);
        }
        drop(state);
        self.notify(true)
    }

    fn coordinate(&self, inverse: Affine, (x, y): (f32, f32)) -> f64 {
        let point = inverse * Point::new(f64::from(x), f64::from(y));
        match self.orientation.get_val() {
            ResizableOrientation::Horizontal => point.x,
            ResizableOrientation::Vertical => point.y,
        }
    }

    fn apply_delta(&self, state: &mut Runtime, pivot: usize, delta: f64, source: Source) -> bool {
        if !delta.is_finite() {
            return false;
        }
        let initial = if source == Source::Pointer {
            &state
                .drag
                .as_ref()
                .expect("pointer delta has a captured start")
                .initial
        } else {
            &state.layout
        };
        if !math::resize(
            pivot,
            delta,
            initial,
            &state.layout,
            &state.constraints,
            source,
            &mut state.scratch,
        ) {
            return false;
        }
        if source != Source::Pointer {
            math::validate(&mut state.scratch, &state.constraints);
        }
        let next = std::mem::take(&mut state.scratch);
        self.remember_expanded(state, &next);
        let old = std::mem::take(&mut state.layout);
        Self::apply_weights(state, next);
        state.scratch = old;
        if source == Source::Pointer {
            if let Some(saved) = state.saved_layouts.get_mut(&state.panel_keys) {
                saved.clone_from(&state.layout);
            } else {
                state
                    .saved_layouts
                    .insert(state.panel_keys.clone(), state.layout.clone());
            }
        }
        self.update_readings(state);
        true
    }

    fn remember_expanded(&self, state: &mut Runtime, next: &[f64]) {
        for (i, (&previous, &value)) in state.layout.iter().zip(next).enumerate() {
            if previous != value && state.constraints[i].collapsed == Some(value) {
                state.expanded.insert(state.panel_keys[i].clone(), previous);
            }
        }
    }

    fn clear_hover(state: &mut Runtime) {
        for part in &state.handles {
            part.phase.set_if_changed(HandlePhase::Inactive);
        }
        state.hovered = None;
    }

    pub(super) fn clear_interaction(&self, state: &mut Runtime) {
        state.drag = None;
        state.last_click = None;
        Self::clear_hover(state);
    }

    pub(super) fn reconcile_capture(&self, state: &mut Runtime) {
        if state.geometry.inverse.is_none()
            || state.geometry.extent <= 0.
            || state.drag.as_ref().is_some_and(|drag| {
                !state.geometry.targets.iter().any(|target| {
                    target.pivot == drag.target.pivot && target.handle == drag.target.handle
                })
            })
        {
            self.clear_interaction(state);
        }
    }

    fn abort_drag(&self, state: &mut Runtime) {
        if state.drag.is_some() {
            self.clear_interaction(state);
        }
    }
}
