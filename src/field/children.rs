//! Resolve Field's direct-child selectors against committed source structure.
use super::{FieldContext, Orientation};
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

pub(super) const CONTENT_SLOT: &str = "field-content";

pub(super) struct ChildLayout(Rc<Projection>);

type Key = (Option<Dimension>, u64, (u64, u64));

#[derive(Default)]
struct Capture {
    key: Option<Key>,
    widths: Vec<(ElementId, Dimension)>,
    direct_content: bool,
    pending_widths: bool,
}

struct Projection {
    owner: ElementId,
    source: data::Reading,
    orientation: Cell<Option<Orientation>>,
    authored_content: Cell<bool>,
    has_content: StateCell<bool>,
    horizontal: StateCell<bool>,
    capture: RefCell<Capture>,
}

impl Projection {
    fn key(&self, ctx: &BuildContext) -> Option<Key> {
        let width = match self.orientation.get()? {
            Orientation::Responsive if self.horizontal.get_val() => Some(Dimension::auto()),
            Orientation::Responsive | Orientation::Vertical => Some(Dimension::percent(1.)),
            Orientation::Horizontal => None,
        };
        Some((
            width,
            ctx.tree.structure_generation(),
            self.source.slot_revision(),
        ))
    }

    fn observe(&self, ctx: &BuildContext) -> anyhow::Result<bool> {
        let Some(key) = self.key(ctx) else {
            return Ok(false);
        };
        let (pending_widths, direct_content) = {
            let mut capture = self.capture.borrow_mut();
            if capture.key == Some(key) {
                return Ok(capture.pending_widths);
            }
            let mut widths = Vec::new();
            let mut direct_content = false;
            self.source
                .visit_source_children(ctx, self.owner, |child| {
                    if let Some(width) = key.0 {
                        widths.push((child, width));
                    }
                    direct_content =
                        direct_content || self.source.matches(ctx, child, "slot", CONTENT_SLOT);
                })?;
            capture.key = Some(key);
            capture.direct_content = direct_content;
            if capture.widths != widths {
                capture.widths = widths;
                capture.pending_widths = true;
            }
            (capture.pending_widths, direct_content)
        };
        let content = direct_content || self.authored_content.get();
        let alignment_changed = self.has_content.get_val() != content;
        self.has_content.set_if_changed(content);
        // Dynamic children can commit after widget preparation. Resolve their widths and
        // cross-axis alignment again before Taffy lays out the frame.
        Ok(pending_widths || alignment_changed)
    }
}

impl ChildLayout {
    pub fn new(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        field: &FieldContext,
    ) -> gfx_ui::errors::Result<Self> {
        let owner_id = owner.id();
        let projection = Rc::new(Projection {
            owner: owner_id,
            source: data::Reading::new(ctx, Rc::downgrade(&owner.get_base().get_redraw_signal())),
            orientation: Cell::new(None),
            authored_content: Cell::new(false),
            has_content: field.has_content.clone(),
            horizontal: field.horizontal.clone(),
            capture: RefCell::default(),
        });
        let live = Rc::downgrade(&projection);
        ctx.on_layout_inputs_prepared(owner_id, move |ctx| {
            live.upgrade()
                .map_or(Ok(false), |projection| projection.observe(ctx))
        })?;
        Ok(Self(projection))
    }

    pub fn configure(&self, orientation: Orientation, has_content: bool) {
        self.0.orientation.set(Some(orientation));
        self.0.authored_content.set(has_content);
        let direct_content = self.0.capture.borrow().direct_content;
        self.0
            .has_content
            .set_if_changed(has_content || direct_content);
    }

    pub fn prepare(&self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.0.observe(ctx)?;
        let mut capture = self.0.capture.borrow_mut();
        if capture.pending_widths {
            ctx.tree
                .set_owned_child_widths(self.0.owner, capture.widths.iter().copied())?;
            capture.pending_widths = false;
        }
        Ok(())
    }
}
