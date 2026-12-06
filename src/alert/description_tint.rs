//! Color for the direct description-slot selector, independent of the child's native widget type.
use super::structure::DESCRIPTION_SLOT;
use crate::data;
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    text::{TextStyle, TextStyleOverlay},
    var::State,
};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};

#[derive(Default)]
struct Matches {
    revision: Option<(u64, (u64, u64))>,
    children: HashSet<ElementId>,
}

pub(super) struct DescriptionTint(Rc<Selector>);

struct Selector {
    owner: ElementId,
    data: data::Reading,
    style: State<TextStyle>,
    matching: RefCell<Matches>,
    applied: RefCell<HashMap<ElementId, TextStyleOverlay>>,
}

impl DescriptionTint {
    pub(super) fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        style: &State<TextStyle>,
    ) -> gfx_ui::errors::Result<Self> {
        let owner = root.id();
        let selector = Rc::new(Selector {
            owner,
            data: data::Reading::new(ctx, Rc::downgrade(&root.get_base().get_redraw_signal())),
            style: style.clone(),
            matching: RefCell::default(),
            applied: RefCell::default(),
        });
        let weak = Rc::downgrade(&selector);
        ctx.on_layout_inputs_prepared(owner, move |ctx| {
            let Some(selector) = weak.upgrade() else {
                return Ok(false);
            };
            // A queued factory can change the physical children after the Alert prepared.
            // Reuse the prepared targets on the retry and install each lease before text layout.
            Ok(selector.refresh(ctx)?)
        })?;
        Ok(Self(selector))
    }

    pub(super) fn prepare(&self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let selector = &self.0;
        if !selector.refresh(ctx)? {
            return Ok(());
        }
        let matching = selector.matching.borrow();
        let mut applied = selector.applied.borrow_mut();
        applied.retain(|id, _| matching.children.contains(id));
        for &child in &matching.children {
            if let std::collections::hash_map::Entry::Vacant(entry) = applied.entry(child) {
                let overlay = ctx.text_style_overlay_at(child)?;
                overlay.set(ctx, &selector.style)?;
                entry.insert(overlay);
            }
        }
        Ok(())
    }
}

impl Selector {
    fn refresh(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<bool> {
        let revision = (ctx.tree.structure_generation(), self.data.slot_revision());
        let mut matching = self.matching.borrow_mut();
        if matching.revision != Some(revision) {
            matching.children.clear();
            self.data.visit_source_children(ctx, self.owner, |child| {
                if self.data.matches(ctx, child, "slot", DESCRIPTION_SLOT) {
                    matching.children.insert(child);
                }
            })?;
            matching.revision = Some(revision);
        }
        let applied = self.applied.borrow();
        Ok(applied.len() != matching.children.len()
            || matching.children.iter().any(|id| !applied.contains_key(id)))
    }
}
