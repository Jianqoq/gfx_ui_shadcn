//! Named groups match every qualifying physical ancestor, including nested Message roots.
use crate::{
    data,
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    part_index::{Entries, Family as PartFamily},
};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
};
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
pub(super) struct Part {
    pub indexed: crate::part_index::Part<Family>,
    pub direction: LayoutDirectionReading,
}

impl Part {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        kind: Kind,
    ) -> gfx_ui::errors::Result<Self> {
        Ok(Self {
            indexed: crate::part_index::Part::new(ctx, root, kind)?,
            direction: use_layout_direction(ctx, root)?,
        })
    }

    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.indexed.prepare(ctx)?;
        self.direction.prepare(ctx)
    }
}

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
        let mut roots: HashMap<_, _> = live
            .values()
            .filter(|entry| entry.kind == Kind::Message)
            .map(|entry| {
                (
                    entry.id,
                    Facts {
                        end: data.matches(ctx, entry.id, "align", "end"),
                        ..Default::default()
                    },
                )
            })
            .collect();
        // Both :has() and group selectors stop at the physical portal surface.
        // Walking retained ownership here let a dialog footer lift the host avatar.
        let footers = data.matching_values(ctx, "slot", &["message-footer"]);
        let ghosts = data.matching_values(ctx, "variant", &["ghost"]);
        for (id, value) in footers.into_iter().chain(ghosts) {
            for ancestor in data.source_ancestors(ctx, id)?.skip(1) {
                if let Some(group) = roots.get_mut(&ancestor) {
                    group.footer |= value == "message-footer";
                    group.ghost |= value == "ghost";
                }
            }
        }
        let mut result = HashMap::with_capacity(live.len());
        for (&id, entry) in live {
            let mut facts = Facts::default();
            if entry.kind == Kind::Message {
                facts.end = roots[&id].end;
            } else {
                for ancestor in data.source_ancestors(ctx, id)?.skip(1) {
                    if let Some(group) = roots.get(&ancestor) {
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
