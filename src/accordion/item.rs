use super::{AccordionContext, AccordionItemContext, AccordionItemEvents, item_model::ItemModel};
use crate::{bindings::Bindings, theme::Theme};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, DynSlot, Rect},
    layout::StyleExt,
    lib::taffy::Display,
    macros::component,
    props::BorderWidths,
    var::StateCell,
};

#[derive(Clone, Copy, Default)]
pub struct AccordionItemProps<'a> {
    pub value: Option<&'a str>,
    pub disabled: Option<&'a StateCell<bool>>,
}
/// A decorated Item with retained, caller-owned native content.
#[component(hierarchy:root {content},initialize:initialize,prepare:prepare)]
pub struct AccordionItem<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: Rect,
    #[child]
    pub content: W,
    #[default(None)]
    model: Option<ItemModel>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(StateCell::new(true))]
    last: StateCell<bool>,
    #[default(None)]
    structure: Option<u64>,
}
impl<W: Widget + StyleExt + 'static> AccordionItem<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        let model = ItemModel::new(ctx, self.id());
        model.init_state_clock(ctx)?;
        let owner = model.clone();
        ctx.on_unmount(self.id(), move |_| {
            owner.retire();
            Ok(())
        })?;
        self.model = Some(model);
        self.root.display(Display::Block).color(Color::TRANSPARENT);
        // Only the intrinsic content hosts need ordinary block flow. A typed child owns its
        // layout recipe; overriding it here changed composed buttons from flex to block.
        if std::any::TypeId::of::<W>() == std::any::TypeId::of::<DynChildren>()
            || std::any::TypeId::of::<W>() == std::any::TypeId::of::<DynSlot>()
        {
            self.content.display(Display::Block);
        }
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.model
            .as_ref()
            .expect("initialized Item")
            .refresh_index(ctx)?;
        let generation = ctx.tree.structure_generation();
        if self.structure == Some(generation) {
            return Ok(());
        }
        // not-last is a CSS sibling selector. Non-Item siblings count too; membership order
        // cannot determine this border. Resolve once per structural change before layout.
        let last = match ctx.tree.parent(self.id())? {
            Some(parent) => ctx.tree.node(parent)?.child_ids().last() == Some(self.id()),
            None => true,
        };
        self.last.set_if_changed(last);
        self.structure = Some(generation);
        Ok(())
    }
    pub fn context(&self) -> AccordionItemContext {
        self.model
            .as_ref()
            .expect("initialized AccordionItem")
            .context()
    }
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        root: &AccordionContext,
        props: AccordionItemProps<'_>,
        events: AccordionItemEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.model
            .as_ref()
            .expect("initialized AccordionItem")
            .configure(ctx, root, props.value, props.disabled, events)?;
        self.bindings.clear();
        let tokens = theme.tokens.clone();
        self.root
            .border_color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().border)
            }));
        let last = self.last.clone();
        self.root.border_widths(
            &self
                .bindings
                .cell([last.dependency()], move || BorderWidths {
                    bottom: if last.get_val() { 0.0 } else { 1.0 },
                    ..BorderWidths::all(0.0)
                }),
        );
        Ok(())
    }
}
