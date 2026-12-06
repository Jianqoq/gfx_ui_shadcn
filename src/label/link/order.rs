//! Label membership is current source topology, not mount-event chronology.
use crate::{data, owner::Owner};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
};
use std::{collections::HashSet, rc::Rc};

#[derive(PartialEq, Eq)]
struct PreparedOrder {
    topology: u64,
    connections: u64,
    presence: u64,
    native_sources: Option<(u64, u64)>,
}

#[derive(Default)]
pub(super) struct Order {
    owner: Option<Owner>,
    source: Option<data::Reading>,
    connected: HashSet<ElementId>,
    pub(super) descendants: Vec<ElementId>,
    pending: Vec<ElementId>,
    revision: u64,
    prepared: Option<PreparedOrder>,
}
impl Order {
    pub(super) fn attach(
        &mut self,
        ctx: &mut BuildContext,
        root: &impl Widget,
    ) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, root, "Label link")?);
        self.source = Some(data::Reading::new(
            ctx,
            Rc::downgrade(&root.get_base().get_redraw_signal()),
        ));
        Ok(())
    }
    pub(super) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.owner
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Label link has retired"))?
            .validate(ctx)
    }
    pub(super) fn register(&mut self, id: ElementId) {
        if self.connected.insert(id) {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub(super) fn remove(&mut self, id: ElementId) {
        if self.connected.remove(&id) {
            self.revision = self.revision.wrapping_add(1);
        }
        self.descendants.retain(|candidate| *candidate != id);
    }
    pub(super) fn retire(&mut self) {
        self.owner = None;
        self.source = None;
        self.connected.clear();
        self.descendants.clear();
        self.pending.clear();
        self.prepared = None;
    }
    pub(super) fn prepare(
        &mut self,
        ctx: &BuildContext,
        root: ElementId,
        native_revision: Option<(u64, u64)>,
        labelable: impl Fn(ElementId) -> bool,
    ) -> gfx_ui::errors::Result<bool> {
        self.validate(ctx)?;
        let source = self.source.as_ref().unwrap();
        let key = PreparedOrder {
            topology: ctx.tree.structure_generation(),
            connections: self.revision,
            presence: source.presence_revision(),
            native_sources: native_revision,
        };
        if self.prepared.as_ref() == Some(&key) {
            return Ok(false);
        }
        self.descendants.clear();
        self.pending.clear();
        if native_revision.is_some() || !self.connected.is_empty() {
            self.pending.push(root);
            while let Some(id) = self.pending.pop() {
                let mounted = if native_revision.is_some() && id != root {
                    source.is_source_child(ctx, id)
                } else {
                    source.is_mounted(ctx, id)
                };
                if !mounted {
                    continue;
                }
                if id != root && (self.connected.contains(&id) || labelable(id)) {
                    self.descendants.push(id);
                }
                let start = self.pending.len();
                // Authored order matters even when layout placement projects children elsewhere.
                self.pending.extend(ctx.tree.node(id)?.child_ids());
                self.pending[start..].reverse();
            }
        }
        self.prepared = Some(key);
        Ok(true)
    }
}
