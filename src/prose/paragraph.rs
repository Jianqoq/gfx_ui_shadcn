use super::ProseContext;
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, DynSlot, Rect, Text},
    layout::{LayoutTreeScope, StyleExt},
    lib::taffy::{Display, LengthPercentageAuto},
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    var::StateCell,
};
/// A native paragraph block. Its typed content retains its own layout and inline declarations.
/// A supplied content context applies the source's non-last-child spacing; without one, the
/// preflight paragraph has no margin. StyleExt edits the paragraph, not the child control.
#[component(hierarchy:root {content},initialize:initialize,prepare:prepare)]
pub struct Paragraph<W: Widget + StyleExt + 'static = Text> {
    #[child]
    pub root: Rect,
    #[child]
    pub content: W,
    #[default(None)]
    window: Option<LayoutTreeScope>,
    #[default(None)]
    context: Option<ProseContext>,
    #[default(StateCell::new(LengthPercentageAuto::length(0.0)))]
    spacing: StateCell<LengthPercentageAuto>,
    #[default(None)]
    prepared: Option<(u64, bool)>,
}
impl<W: Widget + StyleExt + 'static> Paragraph<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.window = Some(ctx.tree.scope().clone());
        self.root
            .display(Display::Block)
            .width(pct(100.0))
            .color(Color::TRANSPARENT)
            .margin_bottom(&self.spacing)
            .semantic_role(SemanticRole::Paragraph);
        // Intrinsic native hosts need ordinary block flow. Never rewrite the recipe of a typed
        // child such as a button or input merely because it is inside a paragraph container.
        if std::any::TypeId::of::<W>() == std::any::TypeId::of::<DynChildren>()
            || std::any::TypeId::of::<W>() == std::any::TypeId::of::<DynSlot>()
        {
            self.content.display(Display::Block);
        }
        Ok(())
    }
    fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.window.as_ref() == Some(ctx.tree.scope()),
            "Paragraph belongs to another window"
        );
        anyhow::ensure!(ctx.tree.has_node(self.id()), "Paragraph has retired");
        Ok(())
    }
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        context: Option<&ProseContext>,
    ) -> gfx_ui::errors::Result<()> {
        self.validate(ctx)?;
        if let Some(context) = context {
            context.validate(ctx)?;
        }
        self.context = context.cloned();
        self.prepared = None;
        self.root.margin_bottom(&self.spacing);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.validate(ctx)?;
        let active = self.context.as_ref().is_some_and(ProseContext::is_alive);
        let key = (ctx.tree.structure_generation(), active);
        if self.prepared == Some(key) {
            return Ok(());
        }
        let following = match ctx.tree.parent(self.id())? {
            Some(parent) => ctx.tree.node(parent)?.child_ids().last() != Some(self.id()),
            None => false,
        };
        let spacing = match self.context.as_ref().filter(|_| following) {
            Some(context) => context.paragraph_spacing(ctx, self.id())?,
            None => 0.0,
        };
        // Bind once and publish changed values. An application's later margin setter can
        // override this native recipe without being overwritten by another topology pass.
        self.spacing
            .set_if_changed(LengthPercentageAuto::length(spacing));
        self.prepared = Some(key);
        Ok(())
    }
}
