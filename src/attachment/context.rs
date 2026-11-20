//! CSS descendant facts are cached by the shared native membership/data index.
use crate::{
    data,
    part_index::{Entries, Family as PartFamily},
};
use gfx_ui::{build::BuildContext, ids::ElementId};
use std::collections::HashMap;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Root,
    Media,
    Image,
    Content,
    Title,
    Description,
    Actions,
    Action,
    Trigger,
    Group,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Facts {
    pub font_size: f32,
    pub content: bool,
    pub media: bool,
    pub small: bool,
    pub xs: bool,
    pub vertical: bool,
    pub error: bool,
    pub idle: bool,
    pub opaque: bool,
    pub shimmer: bool,
    pub cover_image: bool,
    pub control: bool,
}
impl Default for Facts {
    fn default() -> Self {
        Self {
            // Source leading-tight is relative to a valid inherited font even before the first index pass.
            font_size: 14.,
            content: false,
            media: false,
            small: false,
            xs: false,
            vertical: false,
            error: false,
            idle: false,
            opaque: false,
            shimmer: false,
            cover_image: false,
            control: false,
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Scope {
    Size(super::AttachmentSize),
    Media(super::AttachmentMediaVariant),
}

pub(super) struct Family;
pub(super) type Part = crate::part_index::Part<Family>;
impl PartFamily for Family {
    const NAME: &'static str = "Attachment";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = Kind;
    type Scope = Scope;
    type Facts = Facts;
    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Facts>> {
        let mut result = HashMap::with_capacity(live.len());
        for (&id, e) in live {
            let mut f = Facts {
                font_size: 14.,
                ..Default::default()
            };
            let mut font_set = false;
            for ancestor in ctx.tree.node(id)?.ancestors().skip(1) {
                let a = ancestor.id();
                if live.get(&a).is_some_and(|p| p.kind == Kind::Root) {
                    if !font_set
                        && let Some(Scope::Size(size)) = live.get(&a).and_then(|p| p.scope.get())
                    {
                        f.font_size = if size == super::AttachmentSize::Default {
                            14.
                        } else {
                            12.
                        };
                        font_set = true;
                    }
                    // Named CSS groups match every ancestor; a nested default does not reset them.
                    f.small |= data.matches(ctx, a, "size", "sm");
                    f.xs |= data.matches(ctx, a, "size", "xs");
                    f.vertical |= data.matches(ctx, a, "orientation", "vertical");
                    f.error |= data.matches(ctx, a, "state", "error");
                    f.opaque |= data.matches(ctx, a, "state", "idle")
                        || data.matches(ctx, a, "state", "done");
                    f.shimmer |= e.kind == Kind::Title
                        && (data.matches(ctx, a, "state", "uploading")
                            || data.matches(ctx, a, "state", "processing"));
                }
            }
            if e.kind == Kind::Image {
                f.cover_image = data.source_parent(ctx, id)?.is_some_and(|id| {
                    live.get(&id).is_some_and(|parent| {
                        parent.kind == Kind::Media
                            && parent.scope.get()
                                == Some(Scope::Media(super::AttachmentMediaVariant::Image))
                    })
                });
            }
            if e.kind == Kind::Root {
                f.error = data.matches(ctx, id, "state", "error");
                f.idle = data.matches(ctx, id, "state", "idle");
                let mut stack: Vec<_> = ctx.tree.node(id)?.child_ids().collect();
                while let Some(child) = stack.pop() {
                    if !data.is_mounted(ctx, child) {
                        continue;
                    }
                    f.content |= data.matches(ctx, child, "slot", "attachment-content");
                    f.media |= data.matches(ctx, child, "slot", "attachment-media");
                    stack.extend(ctx.tree.node(child)?.child_ids());
                }
                f.control = ctx.tree.node(id)?.child_ids().any(|c| {
                    live.get(&c)
                        .is_some_and(|p| matches!(p.kind, Kind::Trigger | Kind::Action))
                });
            }
            result.insert(id, f);
        }
        Ok(result)
    }
}
