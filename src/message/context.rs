//! Named groups match every qualifying ancestor, including nested Message roots.
use crate::{
    data,
    part_index::{Entries, Family as PartFamily},
};
use gfx_ui::{build::BuildContext, ids::ElementId};
use std::collections::HashMap;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Group,
    Message,
    Avatar,
    Content,
    Header,
    Footer,
}
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Facts {
    pub end: bool,
    pub footer: bool,
    pub ghost: bool,
}
pub(super) struct Family;
pub(super) type Part = crate::part_index::Part<Family>;
impl PartFamily for Family {
    const NAME: &'static str = "Message";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = Kind;
    type Scope = ();
    type Facts = Facts;
    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Facts>> {
        let mut roots = HashMap::new();
        for (&id, entry) in live {
            if entry.kind != Kind::Message {
                continue;
            }
            let mut facts = Facts {
                end: data.matches(ctx, id, "align", "end"),
                ..Default::default()
            };
            let mut pending: Vec<_> = ctx.tree.node(id)?.child_ids().collect();
            while let Some(child) = pending.pop() {
                if !data.is_mounted(ctx, child) {
                    continue;
                }
                facts.footer |= data.matches(ctx, child, "slot", "message-footer");
                facts.ghost |= data.matches(ctx, child, "variant", "ghost");
                pending.extend(ctx.tree.node(child)?.child_ids());
            }
            roots.insert(id, facts);
        }
        let mut result = HashMap::with_capacity(live.len());
        for (&id, entry) in live {
            let mut facts = Facts::default();
            if entry.kind == Kind::Message {
                facts.end = roots[&id].end;
            } else {
                for ancestor in ctx.tree.node(id)?.ancestors().skip(1) {
                    if let Some(group) = roots.get(&ancestor.id()) {
                        facts.end |= group.end;
                        facts.footer |= group.footer;
                        facts.ghost |= group.ghost;
                    }
                }
            }
            result.insert(id, facts);
        }
        Ok(result)
    }
}
