use super::{ProseContext, context::Descendants};
use crate::data;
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
use std::rc::Rc;
/// A native paragraph block. Its typed content retains its own layout and inline declarations.
/// The nearest inherited prose rule or a supplied context can add non-last-child spacing.
/// StyleExt edits the paragraph itself; its typed child keeps its layout and input behavior.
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
    #[default(Descendants::default())]
    descendants: Descendants,
    #[default(None)]
    source: Option<data::Reading>,
    #[default(StateCell::new(LengthPercentageAuto::length(0.0)))]
    spacing: StateCell<LengthPercentageAuto>,
    #[default(None)]
    prepared: Option<(super::context::PreparationKey, u64)>,
}
impl<W: Widget + StyleExt + 'static> Paragraph<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.window = Some(ctx.tree.scope().clone());
        self.descendants = Descendants::new(ctx, self.root.as_ref());
        self.source = Some(data::Reading::new(
            ctx,
            Rc::downgrade(&self.root.get_base().get_redraw_signal()),
        ));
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
        let explicit = self.context.as_ref();
        let data = self.source.as_ref().unwrap();
        let key = (self.descendants.key(ctx, explicit), data.revision());
        if self.prepared == Some(key) {
            return Ok(());
        }
        let id = self.id();
        let mut spacing = self.descendants.paragraph_spacing(ctx, id, explicit)?;
        if spacing != 0.0 {
            let last = match data.source_parent(ctx, id)? {
                Some(parent) => data.source_child_edges(ctx, parent)?.map(|(_, last)| last),
                None => None,
            };
            if last.is_none_or(|last| last == id) || !data.is_mounted(ctx, id) {
                spacing = 0.0;
            }
        }
        // Bind once and publish changed values. An application's later margin setter can
        // override this native recipe without being overwritten by another topology pass.
        self.spacing
            .set_if_changed(LengthPercentageAuto::length(spacing));
        self.prepared = Some(key);
        Ok(())
    }
}
