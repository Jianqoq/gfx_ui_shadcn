//! A logical native owner retains the caller's popup tree across query, value and appearance edits.
use super::{
    ComboboxContext, ComboboxEvents, ComboboxState,
    model::{Model, autofill::Rows},
};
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
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mount {
    Empty,
    Queued,
    Ready,
    Removing,
    Failed,
}
type Factory = Rc<dyn Fn(&DynSlotHandle) -> anyhow::Result<DynMutationTicket>>;
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct Combobox<T: Clone + PartialEq + 'static = String> {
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
}
impl<T: Clone + PartialEq + 'static> Combobox<T> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let model = Model::new(ctx, self.root.as_ref())?;
        let context = model.context();
        let mount = self.mount.clone();
        let factory = self.factory.clone();
        ctx.on_layout_inputs_prepared(self.id(), move |ctx| {
            let rows = match mount.get() {
                Mount::Empty if factory.borrow().is_some() => Rows::Unrequested,
                Mount::Queued | Mount::Removing => Rows::Pending,
                _ if ctx.has_pending_widget_mutations() => Rows::Pending,
                _ => Rows::Settled,
            };
            context
                .model()
                .map_or(Ok(false), |model| model.flush_autofill(ctx, rows))
        })?;
        self.model = Some(model);
        self.root
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .width(px(0.))
            .height(px(0.));
        let factory = self.factory.clone();
        ctx.on_unmount(self.id(), move |_| {
            factory.borrow_mut().take();
            Ok(())
        })?;
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let m = self.model.as_ref().unwrap();
        m.prepare_keyboard_targets(ctx)?;
        let keep = m.0.view.open.get_val() || m.0.materialize.get() || m.0.popup_present.get();
        if !keep && self.mount.get() == Mount::Ready {
            let ticket = self.root.handle().clear().map_err(anyhow::Error::from)?;
            self.mount.set(Mount::Removing);
            let mount = self.mount.clone();
            let generation = self.generation.clone();
            let expected = generation.get();
            ticket.on_complete(move |result| {
                if generation.get() == expected {
                    mount.set(if matches!(result, DynMutationOutcome::Rejected { .. }) {
                        Mount::Ready
                    } else {
                        Mount::Empty
                    });
                }
            });
        } else if keep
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
    pub fn context(&self) -> ComboboxContext<T> {
        self.model.as_ref().unwrap().context()
    }
    pub fn configure(
        &self,
        ctx: &BuildContext,
        state: &ComboboxState<T>,
        events: ComboboxEvents<T>,
        items: Option<&gfx_ui::var::State<Vec<T>>>,
        locale: Option<&str>,
    ) -> gfx_ui::errors::Result<()> {
        self.model
            .as_ref()
            .unwrap()
            .configure(ctx, state, events, items, locale)?;
        Ok(())
    }
    pub fn set_content<W, F>(
        &mut self,
        ctx: &BuildContext,
        theme: &crate::theme::Theme,
        props: super::ComboboxContentProps,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        W: Widget + StyleExt + WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<super::ComboboxContent<T, W>>,
                &mut BuildContext<'a>,
                &ComboboxContext<T>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.model.as_ref().unwrap().validate(ctx)?;
        let context = self.context();
        let theme = theme.clone();
        let body = Rc::new(factory);
        self.generation.set(self.generation.get().wrapping_add(1));
        self.factory.replace(Some(Rc::new(move |slot| {
            let context = context.clone();
            let theme = theme.clone();
            let props = props.clone();
            let body = body.clone();
            let (_, ticket) =
                slot.set_with::<super::ComboboxContent<T, W>, _>(move |widget, ctx| {
                    widget.configure(ctx, &theme, &context, props)?;
                    body(widget, ctx, &context)
                })?;
            Ok(ticket)
        })));
        self.mount.set(Mount::Empty);
        self.model.as_ref().unwrap().invalidate();
        Ok(())
    }
}
