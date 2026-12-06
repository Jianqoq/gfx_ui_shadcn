//! Project source child widths in the same frame as topology or breakpoint changes.
use super::Orientation;
use crate::data;
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    lib::taffy::Dimension,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

pub(super) struct ChildWidths(Rc<Projection>);

type Key = (Dimension, u64, u64);

#[derive(Default)]
struct Capture {
    key: Option<Key>,
    widths: Vec<(ElementId, Dimension)>,
    pending: bool,
}

struct Projection {
    owner: ElementId,
    source: data::Reading,
    orientation: Cell<Option<Orientation>>,
    horizontal: StateCell<bool>,
    capture: RefCell<Capture>,
}

impl Projection {
    fn key(&self, ctx: &BuildContext) -> Option<Key> {
        let width = match self.orientation.get() {
            Some(Orientation::Responsive) if self.horizontal.get_val() => Dimension::auto(),
            Some(Orientation::Responsive | Orientation::Vertical) => Dimension::percent(1.),
            _ => return None,
        };
        Some((
            width,
            ctx.tree.structure_generation(),
            self.source.presence_revision(),
        ))
    }

    fn observe(&self, ctx: &BuildContext) -> anyhow::Result<bool> {
        let key = self.key(ctx);
        let mut capture = self.capture.borrow_mut();
        if capture.key != key {
            let mut widths = Vec::new();
            if let Some((width, _, _)) = key {
                self.source
                    .visit_source_children(ctx, self.owner, |child| widths.push((child, width)))?;
            }
            capture.key = key;
            if capture.widths != widths {
                capture.widths = widths;
                capture.pending = true;
            }
        }
        // Observation runs after committed dynamic children. Retry preparation within
        // the frame so the mutable tree sees those declarations before Taffy runs.
        Ok(capture.pending)
    }
}

impl ChildWidths {
    pub fn new(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        horizontal: &StateCell<bool>,
    ) -> gfx_ui::errors::Result<Self> {
        let owner_id = owner.id();
        let projection = Rc::new(Projection {
            owner: owner_id,
            source: data::Reading::new(ctx, Rc::downgrade(&owner.get_base().get_redraw_signal())),
            orientation: Cell::new(None),
            horizontal: horizontal.clone(),
            capture: RefCell::default(),
        });
        let live = Rc::downgrade(&projection);
        ctx.on_layout_inputs_prepared(owner_id, move |ctx| {
            live.upgrade()
                .map_or(Ok(false), |projection| projection.observe(ctx))
        })?;
        Ok(Self(projection))
    }

    pub fn configure(&self, orientation: Orientation) {
        self.0.orientation.set(Some(orientation));
    }

    pub fn prepare(&self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        // Static and already-committed children can be projected in the first pass.
        // The post-preparation observer only requests a retry for later mutations.
        self.0.observe(ctx)?;
        let mut capture = self.0.capture.borrow_mut();
        if capture.pending {
            ctx.tree
                .set_owned_child_widths(self.0.owner, capture.widths.iter().copied())?;
            capture.pending = false;
        }
        Ok(())
    }
}
