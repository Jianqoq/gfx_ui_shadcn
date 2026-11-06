use super::{HandlePart, Model, Runtime};
use crate::resizable::{
    PanelSize, ResizableLayout,
    math::{self, Source},
};
use gfx_ui::{build::BuildContext, semantics::SemanticNumericRange};
use std::rc::Rc;

#[derive(Default)]
pub(super) struct Published {
    dirty: bool,
    change: Option<Rc<ResizableLayout>>,
    commit: Option<Rc<ResizableLayout>>,
}
impl Runtime {
    pub(super) fn layout_map(&self) -> ResizableLayout {
        self.panel_keys
            .iter()
            .cloned()
            .zip(self.layout.iter().copied())
            .collect()
    }

    pub(super) fn layout_changed(&mut self) {
        self.published.dirty = true;
    }
}
impl Model {
    pub(super) fn notify(&self, commit: bool) -> anyhow::Result<()> {
        let (layout, changed) = {
            let mut state = self.state.borrow_mut();
            if !state.measured
                || state.layout.is_empty()
                || (!state.published.dirty
                    && state.published.change.is_some()
                    && (!commit || state.published.change == state.published.commit))
            {
                return Ok(());
            }
            let changed = if state.published.dirty || state.published.change.is_none() {
                state.published.dirty = false;
                let layout = state.layout_map();
                if state.published.change.as_deref() != Some(&layout) {
                    state.published.change = Some(Rc::new(layout));
                    true
                } else {
                    false
                }
            } else {
                false
            };
            (state.published.change.clone().unwrap(), changed)
        };
        let events = self.events.borrow().clone();
        let changing = if let Some(callback) = events.on_layout_change.filter(|_| changed) {
            callback(&layout)
        } else {
            Ok(())
        };
        let should_commit = {
            let mut state = self.state.borrow_mut();
            let current = &mut state.published;
            if commit
                && current
                    .change
                    .as_ref()
                    .is_some_and(|current| Rc::ptr_eq(current, &layout))
                && !current.dirty
                && current.commit.as_deref() != Some(&*layout)
            {
                current.commit = Some(layout.clone());
                true
            } else {
                false
            }
        };
        let committed = if let Some(callback) = events.on_layout_changed.filter(|_| should_commit) {
            callback(&layout)
        } else {
            Ok(())
        };
        changing.and(committed)
    }

    pub(super) fn notify_panels(&self, ctx: &BuildContext, extent: f64) -> anyhow::Result<()> {
        let mut notifications = Vec::new();
        for part in &self.state.borrow().panels {
            let size = ctx.tree.node(part.id)?.size();
            if part.last_reading.get().is_some_and(|(old, _)| old == size) {
                continue;
            }
            let in_pixels = part.pixels.get();
            let reading = PanelSize {
                in_pixels,
                as_percentage: math::round(in_pixels / extent * 100.),
            };
            let previous = part
                .last_reading
                .replace(Some((size, reading)))
                .map(|(_, reading)| reading);
            if let Some(callback) = part.events.borrow().on_resize.clone() {
                notifications.push((part.clone(), callback, reading, previous));
            }
        }
        for (part, callback, reading, previous) in notifications {
            if part.alive.get() {
                callback(reading, &part.key(), previous)?;
            }
        }
        Ok(())
    }

    pub(super) fn update_readings(&self, state: &mut Runtime) {
        for handle in &state.handles {
            let reading = state
                .geometry
                .targets
                .iter()
                .find(|target| target.handle == Some(handle.id))
                .map(|target| {
                    let i = target.pivot;
                    let value = state.layout[i];
                    let limits = state.constraints[i];
                    let read = |target: f64, scratch: &mut Vec<f64>| {
                        if math::resize(
                            i,
                            target - value,
                            &state.layout,
                            &state.layout,
                            &state.constraints,
                            Source::Imperative,
                            scratch,
                        ) {
                            math::validate(scratch, &state.constraints);
                            scratch[i]
                        } else {
                            value
                        }
                    };
                    let min = read(limits.collapsed.unwrap_or(limits.min), &mut state.scratch);
                    let max = read(limits.max, &mut state.scratch);
                    super::parts::HandleReading {
                        panel: state.panels[i].id,
                        value,
                        range: (min <= max).then_some((min, max)),
                        enabled: !self.disabled.get_val(),
                    }
                });
            Self::update_handle_reading(handle, reading);
        }
    }

    pub(super) fn update_handle_reading(
        handle: &HandlePart,
        reading: Option<super::parts::HandleReading>,
    ) {
        if handle.reading.replace(reading) == reading {
            return;
        }
        let semantics = &handle.semantics;
        if let Some(reading) = reading {
            semantics.set_value(reading.value);
            semantics.set_controls([reading.panel]);
            if let Some(range) = reading
                .range
                .and_then(|(min, max)| SemanticNumericRange::new(min, max).ok())
            {
                semantics.set_numeric_range(range);
            } else {
                semantics.clear_numeric_range();
            }
            semantics.set_value_settable(reading.enabled);
        } else {
            semantics.clear_value();
            semantics.clear_controls();
            semantics.clear_numeric_range();
            semantics.set_value_settable(false);
        }
    }
}
