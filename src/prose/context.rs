use gfx_ui::{
    build::BuildContext,
    elements::{ElementGeometry, GeometryHandle},
    ids::ElementId,
    layout::{LayoutTreeScope, StyleExt},
};
use std::{
    cell::Cell,
    rc::{Rc, Weak},
};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum LinkRecipe {
    #[default]
    Descendants,
    Direct,
}
impl LinkRecipe {
    pub fn offset(self) -> f32 {
        match self {
            Self::Descendants => 3.,
            Self::Direct => 4.,
        }
    }
    pub fn accepts(self, direct: bool) -> bool {
        self == Self::Descendants || direct
    }
}
struct Inner {
    alive: Cell<bool>,
    window: LayoutTreeScope,
    owner: ElementId,
    paragraph_spacing: f32,
    links: LinkRecipe,
    viewport: Option<GeometryHandle>,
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
        self.0.alive.set(false);
    }
}
struct Retirement(Rc<Inner>);
impl Drop for Retirement {
    fn drop(&mut self) {
        self.0.alive.set(false);
    }
}
impl ProseScope {
    pub fn new(
        ctx: &mut BuildContext,
        owner: ElementId,
        paragraph_spacing: f32,
    ) -> anyhow::Result<Self> {
        Self::with_links(ctx, owner, paragraph_spacing, LinkRecipe::Descendants, None)
    }
    pub fn direct_links(ctx: &mut BuildContext, owner: &mut impl StyleExt) -> anyhow::Result<Self> {
        let viewport = owner.geometry_handle(ctx)?;
        Self::with_links(ctx, owner.id(), 0., LinkRecipe::Direct, Some(viewport))
    }
    fn with_links(
        ctx: &mut BuildContext,
        owner: ElementId,
        paragraph_spacing: f32,
        links: LinkRecipe,
        viewport: Option<GeometryHandle>,
    ) -> anyhow::Result<Self> {
        anyhow::ensure!(
            paragraph_spacing.is_finite(),
            "paragraph spacing must be finite"
        );
        let scope = Self(Rc::new(Inner {
            alive: Cell::new(true),
            window: ctx.tree.scope().clone(),
            owner,
            paragraph_spacing,
            links,
            viewport,
        }));
        let retirement = Retirement(scope.0.clone());
        // The cleanup lease also retires on window/context destruction, even if a retained
        // component keeps the scope object alive and no explicit node-removal callback runs.
        ctx.on_unmount(owner, move |_| {
            drop(retirement);
            Ok(())
        })?;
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
        if scope.links == LinkRecipe::Direct && ctx.tree.parent(id)? != Some(scope.owner) {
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
            .map_or(0.0, |scope| scope.paragraph_spacing))
    }
}
