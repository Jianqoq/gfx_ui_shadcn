mod inherited;
pub(super) use inherited::{Descendants, PreparationKey};

use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{ElementGeometry, GeometryHandle},
    ids::ElementId,
    layout::{LayoutTreeScope, StyleExt},
};
use std::{
    cell::Cell,
    rc::{Rc, Weak},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LinkRecipe {
    direct: bool,
    offset: u8,
    primary_hover: bool,
}
impl Default for LinkRecipe {
    fn default() -> Self {
        Self {
            direct: false,
            offset: 3,
            primary_hover: false,
        }
    }
}
impl LinkRecipe {
    pub const fn direct(offset: u8, primary_hover: bool) -> Self {
        Self {
            direct: true,
            offset,
            primary_hover,
        }
    }
    pub fn offset(self) -> f32 {
        f32::from(self.offset)
    }
    pub fn accepts(self, direct: bool) -> bool {
        !self.direct || direct
    }
    pub fn is_direct(self) -> bool {
        self.direct
    }
    pub fn primary_hover(self) -> bool {
        self.primary_hover
    }
}
struct Inner {
    alive: Cell<bool>,
    window: LayoutTreeScope,
    owner: ElementId,
    paragraph_spacing: Option<f32>,
    links: LinkRecipe,
    viewport: Option<GeometryHandle>,
    inherited: Descendants,
}

impl Inner {
    fn retire(&self) {
        if self.alive.replace(false) {
            self.inherited.retire(self);
        }
    }
}
/// Weak, window-local descendant recipe from a content container. It does not retain that
/// container or its application body, and applies only within the actual native ancestry.
#[derive(Clone)]
pub struct ProseContext(Weak<Inner>);
pub(crate) struct ProseScope(Rc<Inner>);
impl Drop for ProseScope {
    fn drop(&mut self) {
        // The native node lease may outlive its Rust provider. Either ownership boundary retires
        // the weak recipe; a node cleanup lease must not resurrect a dropped provider.
        self.0.retire();
    }
}
struct Retirement(Rc<Inner>);
impl Drop for Retirement {
    fn drop(&mut self) {
        self.0.retire();
    }
}
impl ProseScope {
    /// Explicit-only scopes exercise fallback semantics independently of the automatic registry.
    #[cfg(test)]
    pub fn new(
        ctx: &mut BuildContext,
        owner: ElementId,
        paragraph_spacing: f32,
    ) -> anyhow::Result<Self> {
        Self::with_links(
            ctx,
            owner,
            Some(paragraph_spacing),
            LinkRecipe::default(),
            None,
            Descendants::default(),
        )
    }

    pub fn descendants(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        paragraph_spacing: Option<f32>,
    ) -> anyhow::Result<Self> {
        let inherited = Descendants::new(ctx, owner);
        Self::with_links(
            ctx,
            owner.id(),
            paragraph_spacing,
            LinkRecipe::default(),
            None,
            inherited,
        )
    }
    /// Source direct-child anchor rules, discovered automatically through native ancestry.
    /// This container does not establish a clipping viewport or paragraph spacing.
    pub fn direct_link_descendants(
        ctx: &mut BuildContext,
        owner: &impl Widget,
    ) -> anyhow::Result<Self> {
        Self::direct_link_descendants_with_style(ctx, owner, 4, true)
    }

    pub fn direct_link_descendants_with_style(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        offset: u8,
        primary_hover: bool,
    ) -> anyhow::Result<Self> {
        let inherited = Descendants::new(ctx, owner);
        Self::with_links(
            ctx,
            owner.id(),
            None,
            LinkRecipe::direct(offset, primary_hover),
            None,
            inherited,
        )
    }

    pub fn direct_links(ctx: &mut BuildContext, owner: &mut impl StyleExt) -> anyhow::Result<Self> {
        Self::direct_links_with_style(ctx, owner, 4, true)
    }
    pub fn direct_links_with_style(
        ctx: &mut BuildContext,
        owner: &mut impl StyleExt,
        offset: u8,
        primary_hover: bool,
    ) -> anyhow::Result<Self> {
        let viewport = owner.geometry_handle(ctx)?;
        // The viewport serves explicit inline contexts too, but direct anchors follow source ancestry.
        let inherited = Descendants::new(ctx, owner);
        Self::with_links(
            ctx,
            owner.id(),
            None,
            LinkRecipe::direct(offset, primary_hover),
            Some(viewport),
            inherited,
        )
    }
    fn with_links(
        ctx: &mut BuildContext,
        owner: ElementId,
        paragraph_spacing: Option<f32>,
        links: LinkRecipe,
        viewport: Option<GeometryHandle>,
        inherited: Descendants,
    ) -> anyhow::Result<Self> {
        anyhow::ensure!(
            paragraph_spacing.is_none_or(f32::is_finite),
            "paragraph spacing must be finite"
        );
        let scope = Self(Rc::new(Inner {
            alive: Cell::new(true),
            window: ctx.tree.scope().clone(),
            owner,
            paragraph_spacing,
            links,
            viewport,
            inherited,
        }));
        let retirement = Retirement(scope.0.clone());
        // The cleanup lease also retires on window/context destruction, even if a retained
        // component keeps the scope object alive and no explicit node-removal callback runs.
        ctx.on_unmount(owner, move |_| {
            drop(retirement);
            Ok(())
        })?;
        scope.0.inherited.register(&scope.0);
        Ok(scope)
    }
    pub fn context(&self) -> ProseContext {
        ProseContext(Rc::downgrade(&self.0))
    }
}
pub(crate) struct ProseViewport {
    pub geometry: ElementGeometry,
    pub padding_bottom: f64,
}
impl ProseContext {
    pub(crate) fn viewport(
        &self,
        ctx: &BuildContext,
        id: ElementId,
    ) -> anyhow::Result<Option<ProseViewport>> {
        let Some(scope) = self.descendant_scope(ctx, id)? else {
            return Ok(None);
        };
        let Some(reader) = &scope.viewport else {
            return Ok(None);
        };
        let Some(geometry) = reader.snapshot(ctx.tree)?.filter(|g| g.clips_children) else {
            return Ok(None);
        };
        Ok(Some(ProseViewport {
            geometry,
            padding_bottom: ctx.tree.layout(scope.owner)?.padding.bottom.into(),
        }))
    }

    pub fn is_alive(&self) -> bool {
        self.0.upgrade().is_some_and(|scope| scope.alive.get())
    }
    pub(super) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        let scope = self
            .0
            .upgrade()
            .filter(|scope| scope.alive.get())
            .ok_or_else(|| anyhow::anyhow!("Prose context has retired"))?;
        anyhow::ensure!(
            scope.window == *ctx.tree.scope(),
            "Prose context belongs to another window"
        );
        Ok(())
    }
    pub(super) fn link_recipe(
        &self,
        ctx: &BuildContext,
        id: ElementId,
    ) -> anyhow::Result<Option<LinkRecipe>> {
        let Some(scope) = self.descendant_scope(ctx, id)? else {
            return Ok(None);
        };
        if scope.links.is_direct() && ctx.tree.parent(id)? != Some(scope.owner) {
            return Ok(None);
        }
        Ok(Some(scope.links))
    }
    fn descendant_scope(
        &self,
        ctx: &BuildContext,
        id: ElementId,
    ) -> anyhow::Result<Option<Rc<Inner>>> {
        let Some(scope) = self.0.upgrade().filter(|scope| scope.alive.get()) else {
            return Ok(None);
        };
        anyhow::ensure!(
            scope.window == *ctx.tree.scope(),
            "Prose context belongs to another window"
        );
        let descendant = ctx
            .tree
            .node(id)?
            .ancestors()
            .skip(1)
            .any(|node| node.id() == scope.owner);
        Ok(descendant.then_some(scope))
    }
    pub(super) fn paragraph_spacing(
        &self,
        ctx: &BuildContext,
        id: ElementId,
    ) -> anyhow::Result<f32> {
        Ok(self
            .descendant_scope(ctx, id)?
            .and_then(|scope| scope.paragraph_spacing)
            .unwrap_or_default())
    }
}
