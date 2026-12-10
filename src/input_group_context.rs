//! Live group selectors shared by Input, Button, Kbd and composed Input Group parts.
//! This support module must not import the public composition wrappers: installing Input alone
//! must retain one editor without pulling in Input Group and the unrelated Textarea wrapper.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputGroupAlign {
    #[default]
    InlineStart,
    InlineEnd,
    BlockStart,
    BlockEnd,
}
impl InputGroupAlign {
    pub(crate) fn wire(self) -> &'static str {
        match self {
            Self::InlineStart => "inline-start",
            Self::InlineEnd => "inline-end",
            Self::BlockStart => "block-start",
            Self::BlockEnd => "block-end",
        }
    }
}

use crate::{
    data::{SourceElement, source::SourceTag},
    part_index::{Entries, Family as PartFamily},
};
use gfx_ui::{build::BuildContext, ids::ElementId};
use std::collections::HashMap;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Group,
    Addon,
    Control,
    Button,
    Kbd,
}
#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) struct Scope {
    pub disabled: bool,
    pub invalid: bool,
    pub focused: bool,
    pub multiline: bool,
    pub addon_key_radius: Option<f32>,
}
#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) struct Structure {
    pub disabled: bool,
    pub invalid: bool,
    pub focused: bool,
    pub combobox: bool,
    pub combobox_direct: bool,
    pub focus_within: bool,
    pub group_disabled: bool,
    pub textarea: bool,
    pub block_start: bool,
    pub block_end: bool,
    pub inline_start: bool,
    pub inline_end: bool,
    pub direct_button: bool,
    pub direct_kbd: bool,
    pub key_radius: Option<f32>,
}
pub(crate) struct Family;
pub(crate) type Part = crate::part_index::Part<Family>;
impl PartFamily for Family {
    const NAME: &'static str = "Input Group";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = Kind;
    type Scope = Scope;
    type Facts = Structure;
    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &crate::data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Structure>> {
        let mut facts: HashMap<_, Structure> =
            live.keys().map(|&id| (id, Structure::default())).collect();
        for (&id, entry) in live {
            if entry.kind == Kind::Kbd {
                if data.source_tag(ctx, id) == Some(SourceTag::Kbd)
                    && let Some(parent) = data.source_parent(ctx, id)?
                    && let Some(addon) = live.get(&parent).filter(|part| part.kind == Kind::Addon)
                {
                    facts.get_mut(&id).unwrap().key_radius =
                        addon.scope.get().and_then(|scope| scope.addon_key_radius);
                }
                continue;
            }
            let scope = entry.scope.get().unwrap_or_default();
            for ancestor in ctx.tree.node(id)?.ancestors().skip(1) {
                if live
                    .get(&ancestor.id())
                    .is_some_and(|e| e.kind == Kind::Group)
                {
                    let group = facts.get_mut(&ancestor.id()).unwrap();
                    group.disabled |= scope.disabled;
                    group.focus_within |= scope.focused;
                    group.invalid |= scope.invalid && data.contains(ctx, id, "slot");
                    group.focused |=
                        scope.focused && data.matches(ctx, id, "slot", "input-group-control");
                }
            }
            if entry.kind == Kind::Group {
                let f = facts.get_mut(&id).unwrap();
                f.combobox_direct = data.matches(ctx, id, "slot", "input-group")
                    && data.source_parent(ctx, id)?.is_some_and(|parent| {
                        data.matches(ctx, parent, "slot", "combobox-content")
                    });
                for ancestor in ctx.tree.node(id)?.ancestors().skip(1) {
                    f.combobox |= data.matches(ctx, ancestor.id(), "slot", "combobox-content");
                }
                for child in ctx.tree.node(id)?.child_ids() {
                    f.textarea |= live.get(&child).is_some_and(|e| {
                        e.kind == Kind::Control && e.scope.get().is_some_and(|s| s.multiline)
                    });
                    f.block_start |=
                        data.matches(ctx, child, "align", InputGroupAlign::BlockStart.wire());
                    f.block_end |=
                        data.matches(ctx, child, "align", InputGroupAlign::BlockEnd.wire());
                    f.inline_start |=
                        data.matches(ctx, child, "align", InputGroupAlign::InlineStart.wire());
                    f.inline_end |=
                        data.matches(ctx, child, "align", InputGroupAlign::InlineEnd.wire());
                }
            }
            if entry.kind == Kind::Addon {
                let f = facts.get_mut(&id).unwrap();
                for ancestor in ctx.tree.node(id)?.ancestors().skip(1) {
                    if live
                        .get(&ancestor.id())
                        .is_some_and(|e| e.kind == Kind::Group)
                    {
                        // Named CSS group variants match any ancestor with that name.
                        f.group_disabled |= data.matches(ctx, ancestor.id(), "disabled", "true");
                    }
                }
                data.visit_source_children(ctx, id, |child| match data.source_tag(ctx, child) {
                    Some(SourceTag::Element(SourceElement::Button)) => f.direct_button = true,
                    Some(SourceTag::Kbd) => f.direct_kbd = true,
                    _ => {}
                })?;
            }
        }
        // The source's >input selectors affect only immediate children, including plain Input.
        for (&id, entry) in live {
            if entry.kind == Kind::Control
                && !entry.scope.get().is_some_and(|s| s.multiline)
                && let Some(parent) = ctx.tree.node(id)?.parent()
                && live
                    .get(&parent.id())
                    .is_some_and(|e| e.kind == Kind::Group)
            {
                let parent = facts[&parent.id()];
                let f = facts.get_mut(&id).unwrap();
                f.block_start = parent.block_start;
                f.block_end = parent.block_end;
                f.inline_start = parent.inline_start;
                f.inline_end = parent.inline_end;
            }
        }
        Ok(facts)
    }
}

#[cfg(test)]
mod tests;
