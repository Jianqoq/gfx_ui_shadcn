//! Opt-in source descendant rules. Explicit-only prose contexts keep their existing behavior.
use super::{Inner, LinkRecipe, ProseContext};
use crate::data::{Reading, SourceElement};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

struct Registry {
    scopes: RefCell<HashMap<ElementId, Weak<Inner>>>,
    revision: Cell<u64>,
    redraw: Weak<Cell<bool>>,
    source: Reading,
}

impl Registry {
    fn changed(&self) {
        self.revision.set(self.revision.get().wrapping_add(1));
        if let Some(redraw) = self.redraw.upgrade() {
            redraw.set(true);
        }
    }
}

#[derive(Default)]
pub(in crate::prose) struct Descendants(Weak<Registry>);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::prose) struct PreparationKey {
    topology: u64,
    scopes: u64,
    presence: u64,
    tags: u64,
    explicit: bool,
}

impl Descendants {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> Self {
        let redraw = Rc::downgrade(&owner.get_base().get_redraw_signal());
        let source = Reading::new(ctx, redraw.clone());
        Self(ctx.window_shared(|| Registry {
            scopes: RefCell::default(),
            revision: Cell::new(0),
            redraw,
            source,
        }))
    }

    pub(super) fn register(&self, scope: &Rc<Inner>) {
        if let Some(index) = self.0.upgrade() {
            index
                .scopes
                .borrow_mut()
                .insert(scope.owner, Rc::downgrade(scope));
            index.changed();
        }
    }

    pub(super) fn retire(&self, scope: &Inner) {
        let Some(index) = self.0.upgrade() else {
            return;
        };
        let mut scopes = index.scopes.borrow_mut();
        // A previous provider's teardown cannot erase its replacement on the same owner.
        if scopes
            .get(&scope.owner)
            .is_some_and(|entry| std::ptr::eq(entry.as_ptr(), scope))
        {
            scopes.remove(&scope.owner);
            drop(scopes);
            index.changed();
        }
    }

    pub fn key(&self, ctx: &BuildContext, explicit: Option<&ProseContext>) -> PreparationKey {
        let index = self.0.upgrade();
        PreparationKey {
            topology: ctx.tree.structure_generation(),
            scopes: index.as_ref().map_or(0, |index| index.revision.get()),
            presence: index
                .as_ref()
                .map_or(0, |index| index.source.presence_revision()),
            tags: index
                .as_ref()
                .map_or(0, |index| index.source.element_revision()),
            explicit: explicit.is_some_and(ProseContext::is_alive),
        }
    }

    pub fn link_recipe(
        &self,
        ctx: &BuildContext,
        id: ElementId,
        explicit: Option<&ProseContext>,
    ) -> anyhow::Result<Option<LinkRecipe>> {
        if let Some(index) = self.0.upgrade() {
            if !index.source.is_mounted(ctx, id)
                || index
                    .source
                    .element(ctx, id)
                    .is_some_and(|tag| tag != SourceElement::Link)
            {
                return Ok(None);
            }
            // A native-only carrier is not a wrapping source element. The shared source
            // ancestry also stops at a physically detached Portal and preserves outer fallback.
            let parent = index.source.source_parent(ctx, id)?;
            if let Some(recipe) = Self::find(&index, ctx, id, |scope| {
                scope
                    .links
                    .accepts(parent == Some(scope.owner))
                    .then_some(scope.links)
            })? {
                return Ok(Some(recipe));
            }
        }
        explicit.map_or(Ok(None), |scope| scope.link_recipe(ctx, id))
    }

    pub fn inline_link_recipe(
        &self,
        ctx: &BuildContext,
        formatter: ElementId,
        explicit: Option<&ProseContext>,
    ) -> anyhow::Result<Option<LinkRecipe>> {
        // When InlineText is itself the styled source part, its direct projected anchors
        // belong to that part. Real standalone links still search only their ancestors.
        if let Some(index) = self.0.upgrade()
            && index.source.is_mounted(ctx, formatter)
            && let Some(scope) = index
                .scopes
                .borrow()
                .get(&formatter)
                .and_then(Weak::upgrade)
            && scope.alive.get()
        {
            return Ok(Some(scope.links));
        }
        self.link_recipe(ctx, formatter, explicit)
    }

    pub fn paragraph_spacing(
        &self,
        ctx: &BuildContext,
        id: ElementId,
        explicit: Option<&ProseContext>,
    ) -> anyhow::Result<f32> {
        if let Some(index) = self.0.upgrade()
            && let Some(spacing) = Self::find(&index, ctx, id, |scope| scope.paragraph_spacing)?
        {
            return Ok(spacing);
        }
        explicit.map_or(Ok(0.0), |scope| scope.paragraph_spacing(ctx, id))
    }

    fn find<T>(
        index: &Registry,
        ctx: &BuildContext,
        id: ElementId,
        select: impl Fn(&Inner) -> Option<T>,
    ) -> anyhow::Result<Option<T>> {
        let scopes = index.scopes.borrow();
        if scopes.is_empty() {
            return Ok(None);
        }
        Ok(index
            .source
            .source_ancestors(ctx, id)?
            .skip(1)
            .find_map(|ancestor| {
                let scope = scopes.get(&ancestor)?.upgrade()?;
                if scope.alive.get() {
                    select(&scope)
                } else {
                    None
                }
            }))
    }
}
