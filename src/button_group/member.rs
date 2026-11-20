//! Retained group membership; no widget borrowing or structural edits during state delivery.
use super::Orientation;
use crate::{bindings::Bindings, data::Reading};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildId,
    ids::ElementId,
    props::{BorderRadius, BorderWidths},
    var::{DerivedCell, StateCell, WatchHandle},
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonGroupItemKind {
    #[default]
    Slotted,
    NestedGroup,
    /// Arbitrary content without data-slot: it does not participate in corner/border joining.
    Plain,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ButtonGroupGeometry {
    pub joined: bool,
    pub orientation: Orientation,
    pub first: bool,
    pub last: bool,
    pub end_radius: f32,
}
impl ButtonGroupGeometry {
    pub fn corners(self, base: f32, group_start_radius: bool) -> BorderRadius {
        if !self.joined {
            return BorderRadius::all(base);
        }
        let start = if self.first {
            if group_start_radius {
                self.end_radius
            } else {
                base
            }
        } else {
            0.0
        };
        let end = if self.last { self.end_radius } else { 0.0 };
        match self.orientation {
            Orientation::Horizontal => BorderRadius {
                top_left: start,
                bottom_left: start,
                top_right: end,
                bottom_right: end,
            },
            Orientation::Vertical => BorderRadius {
                top_left: start,
                top_right: start,
                bottom_left: end,
                bottom_right: end,
            },
        }
    }
    pub fn borders(self, width: f32) -> BorderWidths {
        let mut borders = BorderWidths::all(width);
        if self.joined && !self.first {
            match self.orientation {
                Orientation::Horizontal => borders.left = 0.0,
                Orientation::Vertical => borders.top = 0.0,
            }
        }
        borders
    }
}
struct Item {
    key: Cell<Option<DynChildId>>,
    alive: Cell<bool>,
    geometry: StateCell<ButtonGroupGeometry>,
    foreground: StateCell<Option<DynChildId>>,
    default_kind: ButtonGroupItemKind,
    kind: Cell<ButtonGroupItemKind>,
    root: Cell<Option<ElementId>>,
}
/// Read-only membership supplied before a queued child's configure call.
/// Custom native parts can observe geometry; only the committed parent order owns its value.
#[derive(Clone)]
pub struct ButtonGroupItem(Rc<Item>);
impl ButtonGroupItem {
    pub(super) fn new(
        kind: ButtonGroupItemKind,
        foreground: &StateCell<Option<DynChildId>>,
    ) -> Self {
        Self(Rc::new(Item {
            key: Cell::new(None),
            alive: Cell::new(true),
            geometry: StateCell::default(),
            foreground: foreground.clone(),
            default_kind: kind,
            kind: Cell::new(kind),
            root: Cell::new(None),
        }))
    }
    pub fn geometry(&self) -> ButtonGroupGeometry {
        self.0.geometry.get_val()
    }
    pub(crate) fn geometry_source(&self) -> &StateCell<ButtonGroupGeometry> {
        &self.0.geometry
    }
    pub fn watch_geometry(&self, apply: impl Fn(ButtonGroupGeometry) + 'static) -> WatchHandle {
        self.0.geometry.watch(apply)
    }
    pub(super) fn set_key(&self, key: DynChildId) {
        self.0.key.set(Some(key))
    }
    pub(super) fn kind(&self) -> ButtonGroupItemKind {
        self.0.kind.get()
    }
    pub(super) fn reconcile_slot(&self, ctx: &BuildContext, data: &Reading) -> bool {
        let Some(root) = self.0.root.get().filter(|_| self.0.alive.get()) else {
            return false;
        };
        let kind = match data.read_declaration(ctx, root, "slot", |slot| slot == "button-group") {
            Some(Some(true)) => ButtonGroupItemKind::NestedGroup,
            Some(Some(false)) => ButtonGroupItemKind::Slotted,
            Some(None) => ButtonGroupItemKind::Plain,
            None => self.0.default_kind,
        };
        self.0.kind.replace(kind) != kind
    }
    pub(super) fn publish(&self, geometry: ButtonGroupGeometry) {
        self.0.geometry.set_if_changed(geometry);
    }
    pub(super) fn retire(&self) {
        if self.0.alive.replace(false) {
            self.focus(false);
            self.publish(ButtonGroupGeometry::default());
        }
    }
    fn focus(&self, focused: bool) {
        let Some(key) = self.0.key.get() else { return };
        if focused && self.0.alive.get() {
            self.0.foreground.set_if_changed(Some(key));
        } else if self.0.foreground.get_val() == Some(key) {
            self.0.foreground.set_if_changed(None);
        }
    }
    pub(super) fn attach<W: Widget>(
        &self,
        ctx: &mut BuildContext,
        widget: &mut W,
        managed_focus: bool,
    ) -> gfx_ui::errors::Result<()> {
        self.0.root.set(Some(widget.id()));
        if !managed_focus {
            // Focus-visible only changes painter order. Passive children must remain outside Tab.
            let id = widget.id();
            let item = self.clone();
            ctx.observe_focused(id, move |e| {
                item.focus(e.event.focus_visible);
                Ok(())
            })?;
            let item = self.clone();
            ctx.observe_blurred(id, move |_| {
                item.focus(false);
                Ok(())
            })?;
        }
        let item = self.clone();
        ctx.on_unmount(widget.id(), move |_| {
            item.retire();
            Ok(())
        })?;
        Ok(())
    }
    pub(crate) fn watch_focus<T: Copy + 'static>(
        &self,
        scope: &Bindings,
        source: &StateCell<T>,
        focused: impl Fn(T) -> bool + 'static,
    ) {
        let item = self.clone();
        scope.watch(source, move |value| item.focus(focused(value)));
    }

    pub(crate) fn radius(
        &self,
        scope: &Bindings,
        base: &DerivedCell<BorderRadius>,
        group_start: bool,
    ) -> DerivedCell<BorderRadius> {
        let geometry = self.0.geometry.clone();
        let base = base.clone();
        scope.cell([geometry.dependency(), base.dependency()], move || {
            geometry
                .get_val()
                .corners(base.get_val().top_left, group_start)
        })
    }
    pub(crate) fn border_widths(&self, scope: &Bindings, width: f32) -> DerivedCell<BorderWidths> {
        let geometry = self.0.geometry.clone();
        scope.cell([geometry.dependency()], move || {
            geometry.get_val().borders(width)
        })
    }
}
/// A native component's data-slot adapter. The parent installs it before setup, not by remounting.
pub trait ButtonGroupMember: Widget {
    fn set_button_group_item(&mut self, item: ButtonGroupItem);
    fn button_group_kind() -> ButtonGroupItemKind {
        ButtonGroupItemKind::Slotted
    }
    fn manages_group_focus() -> bool {
        false
    }
}
pub(crate) fn ring_radius(radius: BorderRadius) -> BorderRadius {
    BorderRadius {
        top_left: radius.top_left + 3.0,
        top_right: radius.top_right + 3.0,
        bottom_left: radius.bottom_left + 3.0,
        bottom_right: radius.bottom_right + 3.0,
    }
}
