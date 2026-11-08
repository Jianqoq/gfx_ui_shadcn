//! A retained editing session separates exact committed RGBA from HSV/HEX drawing drafts.
use super::{
    ColorPickerCommit, ColorPickerEvents, ColorPickerSnapshot, ColorPickerState,
    color::{Hsva, hex, parse_hex},
};
use crate::bindings::Bindings;
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    ids::ElementId,
    layout::LayoutTreeScope,
    var::{StateCell, WatchHandle},
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

fn bytes(color: Color) -> [u8; 4] {
    [color.r, color.g, color.b, color.a]
}
fn rgba([r, g, b, a]: [u8; 4]) -> Color {
    Color { r, g, b, a }
}
#[derive(Clone, PartialEq)]
struct Draft {
    hsv: Hsva,
    hex: String,
}
impl Draft {
    fn new(color: Color) -> Self {
        Self {
            hsv: Hsva::from_rgba(bytes(color)),
            hex: hex(bytes(color)),
        }
    }
    fn color(&self) -> Color {
        rgba(self.hsv.rgba())
    }
}
#[derive(Clone)]
struct Configuration {
    state: ColorPickerState,
    events: ColorPickerEvents,
}
impl Configuration {
    fn revisions(&self) -> (u64, u64, u64) {
        (
            self.state.value.revision(),
            self.state.active.revision(),
            self.state.disabled.revision(),
        )
    }
}
struct Inner {
    owner: ElementId,
    scope: LayoutTreeScope,
    alive: Cell<bool>,
    generation: Cell<u64>,
    configuration: RefCell<Option<Configuration>>,
    bindings: Bindings,
    draft: RefCell<Draft>,
    revision: StateCell<u64>,
    reset: Cell<u64>,
    intent: Cell<u64>,
}
#[derive(Clone)]
pub(super) struct Model(Rc<Inner>);
#[derive(Clone)]
pub struct ColorPickerContext(Weak<Inner>);
/// Read-only, immediately delivered editor snapshots. Drop stops even a copied pending delivery.
pub struct ColorPickerSubscription {
    _watch: WatchHandle,
    active: Rc<Cell<bool>>,
}
impl Drop for ColorPickerSubscription {
    fn drop(&mut self) {
        self.active.set(false);
    }
}
struct Lease(Model);
impl Drop for Lease {
    fn drop(&mut self) {
        self.0.retire();
    }
}
impl ColorPickerContext {
    pub(super) fn model(&self) -> anyhow::Result<Model> {
        self.0
            .upgrade()
            .filter(|m| m.alive.get())
            .map(Model)
            .ok_or_else(|| anyhow::anyhow!("Color picker has retired"))
    }
    pub fn snapshot(&self) -> anyhow::Result<ColorPickerSnapshot> {
        self.model()?.snapshot()
    }
    /// Observe validity, dirty state and latent drafts as well as actual preview changes.
    /// Unlike on_preview, this is suitable for enabling a host-owned Apply button.
    pub fn observe(
        &self,
        notify: impl Fn(ColorPickerSnapshot) + 'static,
    ) -> anyhow::Result<ColorPickerSubscription> {
        let model = self.model()?;
        let initial = model.snapshot()?;
        let current = self.clone();
        let active = Rc::new(Cell::new(true));
        let live = active.clone();
        let notify = Rc::new(notify);
        let callback = notify.clone();
        let watch = model.revision().watch(move |_| {
            if live.get()
                && let Ok(snapshot) = current.snapshot()
            {
                callback(snapshot);
            }
        });
        let subscription = ColorPickerSubscription {
            _watch: watch,
            active,
        };
        notify(initial);
        Ok(subscription)
    }
    pub fn set_hue(&self, hue: f64) -> anyhow::Result<bool> {
        self.model()?
            .edit_hsv(move |hsv| Hsva::new(hue, hsv.s, hsv.v, hsv.a))
    }
    /// Saturation and brightness are normalized, encoded-sRGB HSV coordinates.
    pub fn set_saturation_value(&self, saturation: f64, brightness: f64) -> anyhow::Result<bool> {
        self.model()?
            .edit_hsv(move |hsv| Hsva::new(hsv.h, saturation, brightness, hsv.a))
    }
    pub fn set_alpha(&self, alpha: u8) -> anyhow::Result<bool> {
        self.model()?
            .edit_hsv(move |hsv| Some(Hsva { a: alpha, ..hsv }))
    }
    /// Incomplete HEX remains editable without changing the last valid preview.
    pub fn set_hex(&self, value: &str) -> anyhow::Result<bool> {
        self.model()?.edit_hex(value)
    }
    /// Always rebuild all drafts from the latest committed value, even if RGBA is unchanged.
    pub fn cancel(&self) -> anyhow::Result<()> {
        let model = self.model()?;
        model.configuration()?;
        model.0.intent.set(model.0.intent.get().wrapping_add(1));
        model.reset();
        Ok(())
    }
    pub fn commit(&self) -> anyhow::Result<bool> {
        self.model()?.commit()
    }
}
impl Model {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let model = Self(Rc::new(Inner {
            owner: owner.id(),
            scope: ctx.tree.scope().clone(),
            alive: Cell::new(true),
            generation: Cell::new(0),
            configuration: RefCell::default(),
            bindings: Bindings::default(),
            draft: RefCell::new(Draft::new(Color::BLACK)),
            revision: StateCell::new(0),
            reset: Cell::new(0),
            intent: Cell::new(0),
        }));
        let lease = Lease(model.clone());
        ctx.on_unmount(owner.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(model)
    }
    pub fn context(&self) -> ColorPickerContext {
        ColorPickerContext(Rc::downgrade(&self.0))
    }
    pub fn revision(&self) -> &StateCell<u64> {
        &self.0.revision
    }
    pub fn reset_version(&self) -> u64 {
        self.0.reset.get()
    }
    pub(super) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.0.scope == *ctx.tree.scope(),
            "Color picker belongs to another window"
        );
        anyhow::ensure!(
            self.0.alive.get() && ctx.tree.has_node(self.0.owner),
            "Color picker has retired"
        );
        // Pending dynamic children may only configure their own subtree. Reject before
        // restoring or replacing another committed editor's source and event resources.
        ctx.validate_owner(self.0.owner)?;
        Ok(())
    }
    fn configuration(&self) -> anyhow::Result<Configuration> {
        anyhow::ensure!(self.0.alive.get(), "Color picker has retired");
        self.0
            .configuration
            .borrow()
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Color picker is not configured"))
    }
    pub fn configure(
        &self,
        ctx: &BuildContext,
        state: &ColorPickerState,
        events: ColorPickerEvents,
    ) -> anyhow::Result<bool> {
        self.validate(ctx)?;
        let generation = self.0.generation.get().wrapping_add(1);
        self.0.generation.set(generation);
        // Restore the old role through its own callback before replacing its configuration.
        // A callback may configure a newer role; its generation must win.
        self.reset();
        if !self.current(generation) {
            return Ok(false);
        }
        let previous = self.0.configuration.replace(Some(Configuration {
            state: state.clone(),
            events,
        }));
        self.0.bindings.clear();
        if !self.current(generation) {
            return Ok(false);
        }
        let weak = self.context();
        let watch = state.value.watch(move |_| {
            if let Ok(model) = weak.model()
                && model.current(generation)
            {
                model.reset();
            }
        });
        self.0.bindings.on_retire(move || drop(watch));
        let weak = self.context();
        let watch = state.active.watch(move |_| {
            if let Ok(model) = weak.model()
                && model.current(generation)
            {
                model.reset();
            }
        });
        self.0.bindings.on_retire(move || drop(watch));
        let weak = self.context();
        let watch = state.disabled.watch(move |_| {
            if let Ok(model) = weak.model()
                && model.current(generation)
            {
                let next = model.0.revision.get_val().wrapping_add(1);
                model.0.revision.set(next);
            }
        });
        self.0.bindings.on_retire(move || drop(watch));
        self.reset();
        // Old captured resources may read or edit their replacement from Drop. Initialize
        // the new source and draft first, and never reset over that newer edit afterward.
        drop(previous);
        Ok(self.current(generation))
    }
    fn current(&self, generation: u64) -> bool {
        self.0.alive.get() && self.0.generation.get() == generation
    }
    pub fn snapshot(&self) -> anyhow::Result<ColorPickerSnapshot> {
        let configuration = self.configuration()?;
        let draft = self.0.draft.borrow().clone();
        let value = configuration.state.value.get_val();
        let preview = draft.color();
        Ok(ColorPickerSnapshot {
            value,
            preview,
            hex: draft.hex.clone(),
            hue: draft.hsv.h,
            saturation: draft.hsv.s,
            brightness: draft.hsv.v,
            alpha: draft.hsv.a,
            valid: parse_hex(&draft.hex) == Some(bytes(preview)),
            dirty: preview != value,
            active: configuration.state.active.get_val(),
            disabled: configuration.state.disabled.get_val(),
        })
    }
    fn editable(configuration: &Configuration) -> bool {
        configuration.state.active.get_val() && !configuration.state.disabled.get_val()
    }
    fn replace(&self, configuration: &Configuration, draft: Draft, reset: bool) -> bool {
        let previous = self.0.draft.borrow().clone();
        if !reset && draft == previous {
            return false;
        }
        if !reset {
            self.0.intent.set(self.0.intent.get().wrapping_add(1));
        }
        let before = previous.color();
        let after = draft.color();
        let generation = self.0.generation.get();
        let revisions = configuration.revisions();
        self.0.draft.replace(draft);
        if reset {
            self.0.reset.set(self.0.reset.get().wrapping_add(1));
        }
        let revision = self.0.revision.get_val().wrapping_add(1);
        self.0.revision.set(revision);
        let current = || {
            self.current(generation)
                && self.0.revision.get_val() == revision
                && configuration.revisions() == revisions
        };
        if current()
            && before != after
            && let Some(callback) = &configuration.events.on_preview
        {
            callback(after);
        }
        current()
    }
    fn reset(&self) {
        if let Ok(configuration) = self.configuration() {
            self.replace(
                &configuration,
                Draft::new(configuration.state.value.get_val()),
                true,
            );
        }
    }
    fn edit_hsv(&self, edit: impl FnOnce(Hsva) -> Option<Hsva>) -> anyhow::Result<bool> {
        let configuration = self.configuration()?;
        let hsv = edit(self.0.draft.borrow().hsv)
            .ok_or_else(|| anyhow::anyhow!("Color coordinates must be finite and in range"))?;
        if !Self::editable(&configuration) {
            return Ok(false);
        }
        Ok(self.replace(
            &configuration,
            Draft {
                hsv,
                hex: hex(hsv.rgba()),
            },
            false,
        ))
    }
    fn edit_hex(&self, value: &str) -> anyhow::Result<bool> {
        let configuration = self.configuration()?;
        if !Self::editable(&configuration) {
            return Ok(false);
        }
        let mut draft = self.0.draft.borrow().clone();
        draft.hex = value.to_owned();
        if let Some(color) = parse_hex(value) {
            draft.hsv = Hsva::from_rgba(color);
        }
        Ok(self.replace(&configuration, draft, false))
    }
    fn commit(&self) -> anyhow::Result<bool> {
        let configuration = self.configuration()?;
        let snapshot = self.snapshot()?;
        if !Self::editable(&configuration) || !snapshot.valid || !snapshot.dirty {
            return Ok(false);
        }
        let generation = self.0.generation.get();
        let value_revision = configuration.state.value.revision();
        let intent = self.0.intent.get();
        let mut proposal = ColorPickerCommit {
            value: snapshot.preview,
            canceled: false,
        };
        if let Some(callback) = &configuration.events.on_commit {
            callback(&mut proposal)?;
        }
        // A new edit or explicit Cancel from the callback supersedes the captured Apply.
        // Session close/disability is separate: an already accepted Apply can close its popup.
        if proposal.canceled || !self.current(generation) || self.0.intent.get() != intent {
            return Ok(false);
        }
        if configuration.state.value.revision() != value_revision {
            // A host can commit this exact proposal itself; never publish over a newer source.
            return Ok(configuration.state.value.get_val() == proposal.value);
        }
        // Closing/disabling inside an accepted Apply callback does not cancel that commit.
        configuration.state.value.set(proposal.value);
        Ok(true)
    }
    fn retire(&self) {
        if !self.0.alive.replace(false) {
            return;
        }
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        let configuration = self.0.configuration.take();
        self.0.bindings.clear();
        if let Some(configuration) = configuration {
            let before = self.0.draft.borrow().color();
            let value = configuration.state.value.get_val();
            self.0.draft.replace(Draft::new(value));
            self.0.reset.set(self.0.reset.get().wrapping_add(1));
            if before != value
                && let Some(callback) = configuration.events.on_preview
            {
                callback(value);
            }
        }
    }
}
