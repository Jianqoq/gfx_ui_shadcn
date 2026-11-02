//! Root owns lazy native content. Focusing a trigger can mount an inert collection for typeahead.
use super::{SelectContext, SelectEvents, SelectState, model::Model};
use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynMutationOutcome, DynMutationTicket, DynSlot, DynSlotHandle},
    layout::StyleExt,
    macros::component,
    prelude::*,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
type Factory = Rc<dyn Fn(&DynSlotHandle) -> anyhow::Result<DynMutationTicket>>;
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Mount {
    #[default]
    Empty,
    Queued,
    Ready,
    Failed,
}
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct Select<T: Clone + PartialEq + 'static = String> {
    #[child]
    pub root: DynSlot,
    #[default(None)]
    model: Option<Model<T>>,
    #[default(Rc::new(RefCell::new(None)))]
    factory: Rc<RefCell<Option<Factory>>>,
    #[default(Rc::new(Cell::new(Mount::Empty)))]
    mount: Rc<Cell<Mount>>,
    #[default(Rc::new(Cell::new(0)))]
    generation: Rc<Cell<u64>>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<T: Clone + PartialEq + 'static> Select<T> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.model = Some(Model::new(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())?;
        let factory = self.factory.clone();
        self.bindings.on_retire(move || {
            factory.borrow_mut().take();
        });
        self.root
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .width(px(0.))
            .height(px(0.));
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let model = self.model.as_ref().unwrap();
        model.prepare(ctx)?;
        if model.wants_content()
            && self.mount.get() == Mount::Empty
            && let Some(factory) = self.factory.borrow().clone()
        {
            self.mount.set(Mount::Queued);
            let mount = self.mount.clone();
            let generation = self.generation.clone();
            let expected = generation.get();
            factory(&self.root.handle())?.on_complete(move |result| {
                if generation.get() == expected {
                    mount.set(if matches!(result, DynMutationOutcome::Rejected { .. }) {
                        Mount::Failed
                    } else {
                        Mount::Ready
                    });
                }
            });
        }
        Ok(())
    }
    pub fn context(&self) -> SelectContext<T> {
        self.model.as_ref().unwrap().context()
    }
    pub fn configure(
        &self,
        ctx: &BuildContext,
        state: &SelectState<T>,
        events: SelectEvents<T>,
    ) -> gfx_ui::errors::Result<()> {
        self.model.as_ref().unwrap().configure(ctx, state, events)?;
        Ok(())
    }
    /// Declare a content factory once. Logical value, open and appearance changes retain its tree.
    pub fn set_content<W, F>(
        &mut self,
        ctx: &BuildContext,
        theme: &crate::theme::Theme,
        props: super::SelectContentProps,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        W: Widget + StyleExt + WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<super::SelectContent<T, W>>,
                &mut BuildContext<'a>,
                &SelectContext<T>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.model.as_ref().unwrap().validate(ctx)?;
        let context = self.context();
        let body = Rc::new(factory);
        let theme = theme.clone();
        let factory = Rc::new(move |slot: &DynSlotHandle| {
            let body = body.clone();
            let context = context.clone();
            let theme = theme.clone();
            let props = props.clone();
            let (_, ticket) =
                slot.set_with::<super::SelectContent<T, W>, _>(move |widget, ctx| {
                    widget.configure(ctx, &theme, &context, props)?;
                    body(widget, ctx, &context)
                })?;
            Ok(ticket)
        });
        self.factory.replace(Some(factory));
        self.generation.set(self.generation.get().wrapping_add(1));
        self.mount.set(Mount::Empty);
        self.model.as_ref().unwrap().invalidate();
        Ok(())
    }
}
