//! Root owns lazy native content. Focusing a trigger can mount an inert collection for typeahead.
use super::{
    SelectContext, SelectEvents, SelectPopupSurface, SelectScrollButtonSurface, SelectState,
    model::Model,
};
use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynMutationOutcome, DynMutationTicket, DynSlot, DynSlotHandle, Rect},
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
fn queue_content(
    factory: &Factory,
    slot: &DynSlotHandle,
    mount: Rc<Cell<Mount>>,
    generation: Rc<Cell<u64>>,
) -> anyhow::Result<()> {
    let ticket = factory(slot)?;
    mount.set(Mount::Queued);
    let expected = generation.get();
    ticket.on_complete(move |result| {
        if generation.get() == expected {
            mount.set(if matches!(result, DynMutationOutcome::Rejected { .. }) {
                Mount::Failed
            } else {
                Mount::Ready
            });
        }
    });
    Ok(())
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
        if model.take_content_release()
            && let Some(factory) = self.factory.borrow().clone()
        {
            let slot = self.root.handle();
            let ticket = slot.clear().map_err(anyhow::Error::from)?;
            let mount = self.mount.clone();
            let generation = self.generation.clone();
            let expected = generation.get().wrapping_add(1);
            generation.set(expected);
            mount.set(Mount::Queued);
            let owner = model.context();
            let reporter = ctx.error_reporter();
            ticket.on_complete(move |outcome| {
                if generation.get() == expected {
                    if matches!(outcome, DynMutationOutcome::Committed { .. }) {
                        mount.set(Mount::Empty);
                        if let Ok(model) = owner.model() {
                            model.retire_content_members();
                            // Focus can warm the trigger while removal is already queued.
                            // Reconcile that demand at commit, when the slot accepts a new child.
                            if model.wants_content()
                                && let Err(error) =
                                    queue_content(&factory, &slot, mount, generation)
                            {
                                reporter.report(error);
                            }
                        }
                    } else {
                        mount.set(Mount::Ready);
                    }
                }
            });
            return Ok(());
        }
        if model.wants_content()
            && self.mount.get() == Mount::Empty
            && let Some(factory) = self.factory.borrow().clone()
        {
            queue_content(
                &factory,
                &self.root.handle(),
                self.mount.clone(),
                self.generation.clone(),
            )?;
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
        self.set_content_with_arrows::<W, Rect, Rect, F>(ctx, theme, props, factory)
    }

    /// Declare the content factory with caller-owned roots for the two scroll overlays.
    pub fn set_content_with_arrows<W, U, D, F>(
        &mut self,
        ctx: &BuildContext,
        theme: &crate::theme::Theme,
        props: super::SelectContentProps,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        W: Widget + StyleExt + WidgetTraceNode + 'static,
        U: SelectScrollButtonSurface,
        D: SelectScrollButtonSurface,
        F: for<'a> Fn(
                &mut Box<super::SelectContent<T, W, U, D>>,
                &mut BuildContext<'a>,
                &SelectContext<T>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.set_content_with_parts::<W, U, D, Rect, F>(ctx, theme, props, factory)
    }

    /// Declare the content factory with an authored Popup root and stock scroll overlays.
    pub fn set_content_with_popup<W, P, F>(
        &mut self,
        ctx: &BuildContext,
        theme: &crate::theme::Theme,
        props: super::SelectContentProps,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        W: Widget + StyleExt + WidgetTraceNode + 'static,
        P: SelectPopupSurface,
        F: for<'a> Fn(
                &mut Box<super::SelectContent<T, W, Rect, Rect, P>>,
                &mut BuildContext<'a>,
                &SelectContext<T>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.set_content_with_parts::<W, Rect, Rect, P, F>(ctx, theme, props, factory)
    }

    /// Declare a content factory with custom Popup and scroll overlay roots.
    pub fn set_content_with_parts<W, U, D, P, F>(
        &mut self,
        ctx: &BuildContext,
        theme: &crate::theme::Theme,
        props: super::SelectContentProps,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        W: Widget + StyleExt + WidgetTraceNode + 'static,
        U: SelectScrollButtonSurface,
        D: SelectScrollButtonSurface,
        P: SelectPopupSurface,
        F: for<'a> Fn(
                &mut Box<super::SelectContent<T, W, U, D, P>>,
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
                slot.set_with::<super::SelectContent<T, W, U, D, P>, _>(move |widget, ctx| {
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
