//! One window-owned dynamic body and weak context; factory work only occurs at a real mount.
use super::{
    AccordionContentProps, AccordionContentStatus, lifecycle::Lifecycle, view::ContentBody,
};
use crate::{
    accordion::{AccordionItemContext, item_model::ItemReading},
    bindings::Bindings,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynMutationOutcome, DynMutationTicket, DynSlot, DynSlotHandle, Rect},
    ids::ElementId,
    layout::{LayoutTreeScope, StyleExt},
    semantics::SemanticRole,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

type Factory = Rc<dyn Fn(&DynSlotHandle, Model, u64) -> anyhow::Result<DynMutationTicket>>;
#[derive(Default)]
pub(super) struct Config {
    pub item: Option<AccordionItemContext>,
    pub keep: Option<StateCell<bool>>,
    pub found: Option<StateCell<bool>>,
}
pub(super) struct Inner {
    pub alive: Cell<bool>,
    pub scope: LayoutTreeScope,
    pub owner: ElementId,
    pub slot: DynSlotHandle,
    pub redraw: Rc<Cell<bool>>,
    pub config: RefCell<Config>,
    pub bindings: Bindings,
    metadata: Bindings,
    pub theme: Theme,
    pub factory: RefCell<Option<Factory>>,
    pub lifecycle: Lifecycle,
    pub reading: StateCell<ItemReading>,
    prose: crate::prose::ProseScope,
}
#[derive(Clone)]
pub(super) struct Model(pub Rc<Inner>);

/// Weak, window-local lifecycle access. `reveal` is the native search/before-match integration.
#[derive(Clone)]
pub struct AccordionContentContext(Weak<Inner>);
impl Model {
    pub fn new(ctx: &mut BuildContext, root: &mut DynSlot) -> gfx_ui::errors::Result<Self> {
        // Source descendant selectors style arbitrary late-mounted content. Requiring callers
        // to pass an explicit context silently lost paragraph/link recipes in typed bodies.
        let prose = crate::prose::ProseScope::descendants(ctx, root, Some(16.0))?;
        let model = Self(Rc::new(Inner {
            alive: Cell::new(true),
            scope: ctx.tree.scope().clone(),
            owner: root.id(),
            slot: root.handle(),
            redraw: root.get_base().get_redraw_signal(),
            config: RefCell::default(),
            bindings: Bindings::default(),
            metadata: Bindings::default(),
            theme: Theme::default(),
            factory: RefCell::default(),
            lifecycle: Lifecycle::default(),
            reading: StateCell::default(),
            prose,
        }));
        // Element metadata outlives configuration subscriptions. Sharing their scope froze the
        // region label at its initial empty value when configure retired the old subscriptions.
        let reading = model.0.reading.clone();
        root.semantic_role(SemanticRole::Region)
            .visible(&model.0.lifecycle.visible)
            .height(&model.0.lifecycle.height)
            .semantic_labelled_by(&model.0.metadata.value([reading.dependency()], move || {
                reading.get_val().trigger.into_iter().collect::<Vec<_>>()
            }));
        // The source Panel declares text-sm; inner native content inherits it while its own
        // explicit Text/Input recipes remain authoritative. Foreground/family inherit the theme
        // scope, as browser body styles do, rather than forcing a color on this Panel.
        ctx.provide_default_text_style(
            root.id(),
            gfx_ui::text::TextStyle {
                font_size: Some(14.0),
                line_height: Some(20.0.into()),
                ..Default::default()
            },
        )?;
        model.init_timeline(ctx);
        // A callback body is not invoked when the whole native context is dropped. Own the
        // cleanup as a Drop lease too, or a retained widget keeps its application factory alive.
        let retired = model.clone();
        crate::owner::on_native_retire(ctx, root, move || retired.retire())?;
        Ok(model)
    }
    pub fn context(&self) -> AccordionContentContext {
        AccordionContentContext(Rc::downgrade(&self.0))
    }
    pub fn invalidate(&self) {
        self.0.redraw.set(true);
    }
    pub fn reading(&self) -> anyhow::Result<ItemReading> {
        self.0
            .config
            .borrow()
            .item
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("AccordionContent requires its Item context"))?
            .reading()
    }
    pub fn retention(&self, reading: ItemReading) -> bool {
        let config = self.0.config.borrow();
        config
            .keep
            .as_ref()
            .map_or(reading.keep_mounted, StateCell::get_val)
            || config
                .found
                .as_ref()
                .map_or(reading.hidden_until_found, StateCell::get_val)
    }
    pub fn configure<C, F>(
        &self,
        ctx: &mut BuildContext,
        theme: &Theme,
        item: &AccordionItemContext,
        props: AccordionContentProps<'_>,
        factory: F,
    ) -> anyhow::Result<()>
    where
        C: Widget + StyleExt + gfx_ui::build::WidgetTraceNode + 'static,
        F: Fn(&mut Rect, &mut Box<C>, &mut BuildContext) -> gfx_ui::errors::Result<()> + 'static,
    {
        anyhow::ensure!(
            self.0.alive.get() && ctx.tree.has_node(self.0.owner),
            "AccordionContent has retired"
        );
        anyhow::ensure!(
            self.0.scope == *ctx.tree.scope(),
            "AccordionContent belongs to another window"
        );
        item.validate(ctx)?;
        // Bindings are replaced before dropping caller resources; destructors may read the context.
        self.0.bindings.clear();
        // A queued body belongs to its factory configuration. Invalidate that reservation before
        // replacing the factory; its closure may still be in the next mutation snapshot.
        if self.0.lifecycle.phase.get() == AccordionContentStatus::Mounting {
            let l = &self.0.lifecycle;
            l.serial.set(l.serial.get().wrapping_add(1));
            l.phase.set(AccordionContentStatus::Unmounted);
            l.body.set(None);
            l.candidate.set(None);
            l.mounted.set(false);
            l.natural.set(None);
        }
        let previous = self.0.config.replace(Config {
            item: Some(item.clone()),
            keep: props.keep_mounted.cloned(),
            found: props.hidden_until_found.cloned(),
        });
        drop(previous);
        let tokens = self.0.theme.tokens.clone();
        self.0
            .bindings
            .watch(&theme.tokens, move |v| tokens.set_if_changed(v));
        let style = self.0.theme.style.clone();
        self.0
            .bindings
            .watch(&theme.style, move |v| style.set_if_changed(v));
        let motion = self.0.theme.motion.clone();
        self.0
            .bindings
            .watch(&theme.motion, move |v| motion.set_if_changed(v));
        let factory = Rc::new(factory);
        let next: Factory = Rc::new(move |slot, model, serial| {
            let setup = factory.clone();
            let current = model.context();
            let (_, ticket) = slot.set_with::<ContentBody<C>, _>(move |body, ctx| {
                // A close/rebind accepted before this queued factory commits cannot show old content.
                let Ok(current) = current.model() else {
                    body.root.visible(false);
                    return Ok(());
                };
                let required = current
                    .reading()
                    .is_ok_and(|r| r.open || current.retention(r));
                if !current.0.alive.get() || current.0.lifecycle.serial.get() != serial || !required
                {
                    body.root.visible(false);
                    return Ok(());
                }
                body.configure(&current.0.theme);
                current.0.lifecycle.candidate.set(Some(body.id()));
                setup(&mut body.root, &mut body.content, ctx)?;
                Ok(())
            })?;
            let weak = model.context();
            ticket.on_complete(move |outcome| {
                if let Ok(model) = weak.model()
                    && model.0.lifecycle.serial.get() == serial
                {
                    match outcome {
                        DynMutationOutcome::Rejected { .. } => {
                            model.0.lifecycle.phase.set(AccordionContentStatus::Failed);
                            model.0.lifecycle.visible.set(false);
                            model.0.lifecycle.candidate.set(None);
                        }
                        DynMutationOutcome::Committed { .. } => {
                            model
                                .0
                                .lifecycle
                                .body
                                .set(model.0.lifecycle.candidate.take());
                            model.0.lifecycle.mounted.set(true);
                        }
                        DynMutationOutcome::Pending => {}
                    }
                    model.invalidate();
                }
            });
            Ok(ticket)
        });
        // Native factories run once per logical mount; state/theme changes keep that live body.
        let previous = self.0.factory.replace(Some(next));
        drop(previous);
        item.register_part(false, self.0.owner, &self.0.bindings)?;
        let weak = self.context();
        self.0.bindings.watch(&item.changes()?, move |_| {
            if let Ok(model) = weak.model() {
                model.invalidate();
            }
        });
        for source in [props.keep_mounted, props.hidden_until_found]
            .into_iter()
            .flatten()
        {
            let weak = self.context();
            self.0.bindings.watch(source, move |_| {
                if let Ok(model) = weak.model() {
                    model.invalidate();
                }
            });
        }
        let weak = self.context();
        self.0.bindings.watch(&self.0.theme.motion, move |_| {
            if let Ok(model) = weak.model() {
                model.invalidate();
            }
        });
        self.invalidate();
        Ok(())
    }
    pub fn retire(&self) {
        if !self.0.alive.replace(false) {
            return;
        }
        self.0.bindings.clear();
        self.0.metadata.clear();
        if let Some(track) = self.0.lifecycle.animation.borrow().as_ref() {
            track.cancel();
        }
        self.0.factory.replace(None);
        self.0.config.replace(Config::default());
        self.0.lifecycle.body.set(None);
        self.0
            .lifecycle
            .phase
            .set(AccordionContentStatus::Unmounted);
    }
}
impl AccordionContentContext {
    /// Source descendant rules for native Paragraph content. The handle stays weak and only
    /// styles actual descendants of this Panel, including later dynamic content.
    pub fn prose(&self) -> anyhow::Result<crate::prose::ProseContext> {
        Ok(self.model()?.0.prose.context())
    }
    pub(super) fn model(&self) -> anyhow::Result<Model> {
        self.0
            .upgrade()
            .filter(|inner| inner.alive.get())
            .map(Model)
            .ok_or_else(|| anyhow::anyhow!("AccordionContent context has retired"))
    }
    pub fn status(&self) -> AccordionContentStatus {
        self.model().map_or(AccordionContentStatus::Unmounted, |m| {
            m.0.lifecycle.phase.get()
        })
    }
    /// Reveal retained searchable content without waiting for the author animation. Cancellation
    /// and controlled publication still pass through the same Item -> Root transaction.
    pub fn reveal(&self) -> anyhow::Result<bool> {
        let model = self.model()?;
        let reading = model.reading()?;
        let (item, enabled) = {
            let config = model.0.config.borrow();
            (
                config.item.clone().expect("configured Content"),
                config
                    .found
                    .as_ref()
                    .map_or(reading.hidden_until_found, StateCell::get_val),
            )
        };
        if !enabled || reading.open {
            return Ok(false);
        }
        let accepted = item.request_open(true)?;
        if accepted {
            model.0.lifecycle.skip_open.set(true);
            model.invalidate();
        }
        Ok(accepted)
    }
}
