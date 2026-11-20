//! CSS direct-child variants and group alignment follow actual native ancestry.
use super::{BubbleAlign, BubbleVariant};
use crate::{
    data::{self, SourceElement, source::NamedGroup},
    layout_direction::{LayoutDirection, LayoutDirectionReading, use_layout_direction},
    part_index::{Entries, Family as PartFamily},
};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    layout::StyleExt,
    var::StateCell,
};
use std::collections::HashMap;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Group,
    Bubble,
    Content,
    Reactions,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Scope {
    pub variant: BubbleVariant,
    pub align: BubbleAlign,
}
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Facts {
    pub variant: Option<BubbleVariant>,
    pub content_element: Option<SourceElement>,
    pub end: bool,
    pub full_width: bool,
    pub button_descendant: bool,
}
pub(super) struct Family;
pub(super) struct Part {
    pub indexed: crate::part_index::Part<Family>,
    direction: LayoutDirectionReading,
}

impl Part {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        kind: Kind,
    ) -> gfx_ui::errors::Result<Self> {
        let mut indexed = crate::part_index::Part::new(ctx, root, kind)?;
        if matches!(kind, Kind::Content | Kind::Reactions) {
            indexed.verify_layout_inputs(ctx)?;
        }
        let direction = use_layout_direction(ctx, root)?;
        Ok(Self { indexed, direction })
    }

    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.indexed.prepare(ctx)?;
        self.direction.prepare(ctx)
    }

    pub fn facts(&self) -> StateCell<Facts> {
        self.indexed.facts()
    }

    pub fn direction(&self) -> StateCell<Option<LayoutDirection>> {
        self.direction.source()
    }

    pub fn bind_direction(&self, root: &mut impl StyleExt) {
        let direction = self.direction();
        // The layout direction is set per native node. Inherit the authored scope so
        // logical flex alignment follows it while the reaction insets stay physical.
        root.layout_direction(
            &self
                .indexed
                .bindings
                .cell([direction.dependency()], move || {
                    direction.get_val().unwrap_or_default()
                }),
        );
    }
}
impl PartFamily for Family {
    const NAME: &'static str = "Bubble";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = Kind;
    type Scope = Scope;
    type Facts = Facts;
    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Facts>> {
        let mut facts = HashMap::with_capacity(live.len());
        for (&id, entry) in live {
            let mut f = Facts::default();
            if entry.kind == Kind::Bubble {
                f.full_width = data.matches(ctx, id, "variant", "ghost");
                f.end = data.matches(ctx, id, "align", "end")
                    || data.source_ancestors(ctx, id)?.skip(1).any(|ancestor| {
                        data.has_named_group(ctx, ancestor, NamedGroup::Message)
                            && data.matches(ctx, ancestor, "align", "end")
                    });
            }
            if entry.kind == Kind::Content {
                f.content_element = data.element(ctx, id);
                if data.matches(ctx, id, "slot", "bubble-content")
                    && let Some(parent) = data.source_parent(ctx, id)?.and_then(|p| live.get(&p))
                    && parent.kind == Kind::Bubble
                {
                    f.variant = parent.scope.get().map(|s| s.variant);
                }
                f.end = data.source_ancestors(ctx, id)?.skip(1).any(|ancestor| {
                    live.get(&ancestor).is_some_and(|entry| {
                        entry.kind == Kind::Bubble && data.matches(ctx, ancestor, "align", "end")
                    })
                });
            }
            facts.insert(id, f);
        }
        if live.values().any(|entry| entry.kind == Kind::Reactions) {
            for button in data.elements(ctx, SourceElement::Button) {
                for ancestor in data.source_ancestors(ctx, button)?.skip(1) {
                    if live
                        .get(&ancestor)
                        .is_some_and(|entry| entry.kind == Kind::Reactions)
                    {
                        facts.get_mut(&ancestor).unwrap().button_descendant = true;
                    }
                }
            }
        }
        Ok(facts)
    }
}

#[cfg(test)]
mod tests {
    use crate::{bubble::*, theme::Theme};
    use gfx_ui::{
        build::Widget,
        elements::Rect,
        macros::component,
        testing::{settled_semantic_snapshot, with_build_context},
        var::StateCell,
    };
    #[component(hierarchy:root {direct wrapper {wrapped} inner {inside}})]
    struct Host {
        #[child]
        root: Bubble,
        #[child]
        direct: BubbleContent,
        #[child]
        wrapper: Rect,
        #[child]
        wrapped: BubbleContent,
        #[child]
        inner: Bubble,
        #[child]
        inside: BubbleContent,
    }
    #[test]
    fn variants_are_direct_child_rules_while_group_alignment_matches_all_bubble_ancestors() {
        with_build_context(|ctx| {
            let mut host = Host::build(ctx).unwrap();
            let theme = Theme::default();
            let align = StateCell::new(BubbleAlign::End);
            host.root
                .configure(
                    ctx,
                    BubbleProps {
                        variant: BubbleVariant::Destructive,
                        align_source: Some(&align),
                        ..Default::default()
                    },
                )
                .unwrap();
            host.inner
                .configure(
                    ctx,
                    BubbleProps {
                        variant: BubbleVariant::Muted,
                        ..Default::default()
                    },
                )
                .unwrap();
            for part in [&mut host.direct, &mut host.wrapped, &mut host.inside] {
                part.configure(ctx, &theme).unwrap();
            }
            settled_semantic_snapshot(host.as_mut(), ctx, (400.0, 300.0)).unwrap();
            assert_eq!(
                host.direct.part.as_ref().unwrap().facts().get_val().variant,
                Some(BubbleVariant::Destructive)
            );
            assert_eq!(
                host.wrapped
                    .part
                    .as_ref()
                    .unwrap()
                    .facts()
                    .get_val()
                    .variant,
                None
            );
            assert_eq!(
                host.inside.part.as_ref().unwrap().facts().get_val().variant,
                Some(BubbleVariant::Muted)
            );
            for part in [&host.direct, &host.wrapped, &host.inside] {
                assert!(part.part.as_ref().unwrap().facts().get_val().end);
            }
            align.set(BubbleAlign::Start);
            settled_semantic_snapshot(host.as_mut(), ctx, (400.0, 300.0)).unwrap();
            for part in [&host.direct, &host.wrapped, &host.inside] {
                assert!(!part.part.as_ref().unwrap().facts().get_val().end);
            }
        });
    }
}
