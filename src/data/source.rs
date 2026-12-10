//! Physical source ancestry is distinct from retained component/context ownership.
use super::{Entry, Provider, Reading};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    semantics::SemanticRole,
    var::StateCell,
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Boundary {
    #[default]
    None,
    Detached,
    Root,
}

/// Source element identity used by tag selectors independently of data attributes and ARIA roles.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SourceElement {
    /// A generic element. Overrides any wrapped root's source tag.
    Other,
    Button,
    /// An anchor, including an anchor placeholder without a destination.
    Link,
    /// An authored image element, independent of its accessible role or brush.
    Image,
}

/// Exact tags used by recipe selectors. Public alias declarations expose the existing
/// element categories; an internal keyboard hint is a generic, non-labelable element.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SourceTag {
    Element(SourceElement),
    Kbd,
}

impl SourceTag {
    fn element(self) -> SourceElement {
        match self {
            Self::Element(element) => element,
            Self::Kbd => SourceElement::Other,
        }
    }
}

/// A source styling group keeps its identity when a caller changes data-slot.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum NamedGroup {
    Message,
    Field,
}

/// The source Portal has no element at its logical owner; its surface starts a
/// separate physical tree. Keep both leases alive through placement rebindings.
pub(crate) struct Portal {
    _owner: Provider,
    _surface: Provider,
}
impl Portal {
    pub fn new(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        surface: &impl Widget,
    ) -> anyhow::Result<Self> {
        ctx.validate_widget_owner(owner)?;
        ctx.validate_widget_owner(surface)?;
        anyhow::ensure!(
            owner.id() != surface.id(),
            "A source Portal needs a distinct surface"
        );
        let owner = Provider::boundary(ctx, owner, Boundary::Detached)?;
        let surface = Provider::boundary(ctx, surface, Boundary::Root)?;
        Ok(Self {
            _owner: owner,
            _surface: surface,
        })
    }
}
impl Provider {
    pub(crate) fn set_source_role(&self, role: Option<SemanticRole>) {
        if self.0.source_role.replace(role) != role
            && let Some(index) = self.0.index.upgrade()
        {
            index.aria_changed();
        }
    }

    pub(crate) fn bind_source_expanded(&self, expanded: Option<&StateCell<bool>>) {
        let Some(expanded) = expanded else {
            self.set_source_expanded(None);
            return;
        };
        let bindings = crate::bindings::Bindings::default();
        if let Some(previous) = self.0.expanded_bindings.replace(Some(bindings.clone())) {
            previous.clear();
        }
        let weak = std::rc::Rc::downgrade(&self.0);
        bindings.watch(expanded, move |value| {
            if let Some(entry) = weak.upgrade() {
                set_expanded(&entry, Some(value));
            }
        });
    }

    pub(crate) fn set_source_expanded(&self, expanded: Option<bool>) {
        if let Some(bindings) = self.0.expanded_bindings.take() {
            bindings.clear();
        }
        set_expanded(&self.0, expanded);
    }

    pub(crate) fn button(ctx: &mut BuildContext, root: &impl Widget) -> anyhow::Result<Self> {
        let provider = Self::new(ctx, root)?;
        provider.set_source_element(Some(SourceElement::Button));
        Ok(provider)
    }

    pub(crate) fn link(ctx: &mut BuildContext, root: &impl Widget) -> anyhow::Result<Self> {
        let provider = Self::new(ctx, root)?;
        provider.set_source_element(Some(SourceElement::Link));
        Ok(provider)
    }

    pub(crate) fn set_source_element(&self, element: Option<SourceElement>) {
        self.set_source_tag(element.map(SourceTag::Element));
    }

    pub(crate) fn set_source_tag(&self, tag: Option<SourceTag>) {
        if self.0.source_tag.replace(tag) != tag
            && let Some(index) = self.0.index.upgrade()
        {
            index.element_changed();
            index.changed();
        }
    }

    pub(crate) fn set_named_group(&self, group: NamedGroup) {
        let previous = self.0.named_group.replace(Some(group));
        if previous != Some(group)
            && let Some(index) = self.0.index.upgrade()
        {
            if group == NamedGroup::Field || previous == Some(NamedGroup::Field) {
                index.disabled_fields.invalidate();
            }
            index.changed();
        }
    }

    fn boundary(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        boundary: Boundary,
    ) -> anyhow::Result<Self> {
        let provider = Self::new(ctx, owner)?;
        provider.0.boundary.set(boundary);
        if let Some(index) = provider.0.index.upgrade() {
            index.presence_changed();
        }
        Ok(provider)
    }
}

fn set_expanded(entry: &Entry, expanded: Option<bool>) {
    if entry.alive.get()
        && entry.source_expanded.replace(expanded) != expanded
        && let Some(index) = entry.index.upgrade()
    {
        index.aria_changed();
    }
}

pub(crate) struct AriaMarker {
    pub id: ElementId,
    pub checkbox: bool,
    pub expanded: bool,
}

impl Reading {
    pub(crate) fn aria_revision(&self) -> u64 {
        self.0
            .upgrade()
            .map_or(0, |index| index.aria_revision.get())
    }

    pub(crate) fn aria_markers(&self, ctx: &BuildContext) -> Vec<AriaMarker> {
        let Some(index) = self
            .0
            .upgrade()
            .filter(|index| index.scope == *ctx.tree.scope())
        else {
            return Vec::new();
        };
        if index.aria_revision.get() == 0 {
            return Vec::new();
        }
        index
            .entries
            .borrow()
            .iter()
            .filter_map(|(&id, owners)| {
                let mut role = None;
                let mut expanded = None;
                for entry in owners.values().rev().filter_map(std::rc::Weak::upgrade) {
                    if !entry.alive.get() {
                        continue;
                    }
                    role = role.or(entry.source_role.get());
                    expanded = expanded.or(entry.source_expanded.get());
                    if role.is_some() && expanded.is_some() {
                        break;
                    }
                }
                let checkbox = role == Some(SemanticRole::Checkbox);
                let expanded = expanded == Some(true);
                ((checkbox || expanded) && index.mounted(ctx, id)).then_some(AriaMarker {
                    id,
                    checkbox,
                    expanded,
                })
            })
            .collect()
    }
}
fn effective_tag(
    owners: &std::collections::BTreeMap<u64, std::rc::Weak<super::Entry>>,
) -> Option<SourceTag> {
    owners
        .values()
        .rev()
        .filter_map(std::rc::Weak::upgrade)
        .filter(|entry| entry.alive.get())
        .find_map(|entry| entry.source_tag.get())
}

impl Reading {
    pub(crate) fn element_revision(&self) -> u64 {
        self.0
            .upgrade()
            .map_or(0, |index| index.element_revision.get())
    }
    pub(crate) fn element(&self, ctx: &BuildContext, id: ElementId) -> Option<SourceElement> {
        self.source_tag(ctx, id).map(SourceTag::element)
    }

    pub(crate) fn source_tag(&self, ctx: &BuildContext, id: ElementId) -> Option<SourceTag> {
        let index = self.0.upgrade()?;
        if !index.mounted(ctx, id) {
            return None;
        }
        index.entries.borrow().get(&id).and_then(effective_tag)
    }

    /// Enumerate mounted source tags from their actual providers. Native structural aliases
    /// use the same effective outer-first declaration order as data attributes.
    pub(crate) fn elements(&self, ctx: &BuildContext, element: SourceElement) -> Vec<ElementId> {
        let Some(index) = self
            .0
            .upgrade()
            .filter(|index| index.scope == *ctx.tree.scope())
        else {
            return Vec::new();
        };
        index
            .entries
            .borrow()
            .iter()
            .filter_map(|(&id, owners)| {
                (effective_tag(owners).map(SourceTag::element) == Some(element)
                    && index.mounted(ctx, id))
                .then_some(id)
            })
            .collect()
    }

    pub(crate) fn has_named_group(
        &self,
        ctx: &BuildContext,
        id: ElementId,
        group: NamedGroup,
    ) -> bool {
        self.0
            .upgrade()
            .filter(|index| index.scope == *ctx.tree.scope())
            .is_some_and(|index| {
                index.entries.borrow().get(&id).is_some_and(|providers| {
                    providers
                        .values()
                        .filter_map(std::rc::Weak::upgrade)
                        .any(|entry| entry.alive.get() && entry.named_group.get() == Some(group))
                })
            })
    }

    /// Includes the starting node and the physical root, but never crosses a
    /// Portal. No allocation; callers cache results by topology/source revision.
    pub(crate) fn source_ancestors<'a>(
        &self,
        ctx: &'a BuildContext,
        id: ElementId,
    ) -> gfx_ui::errors::Result<impl Iterator<Item = ElementId> + use<'a>> {
        let index = self
            .0
            .upgrade()
            .filter(|index| index.scope == *ctx.tree.scope());
        let mut ended = index.is_none();
        Ok(ctx.tree.node(id)?.ancestors().map_while(move |node| {
            if ended {
                return None;
            }
            let index = index.as_ref().unwrap();
            let boundary = index.boundary(node.id());
            ended = boundary != Boundary::None;
            (boundary != Boundary::Detached).then_some(node.id())
        }))
    }
}
#[cfg(test)]
mod tests;
