//! Real panel mounting and keepMounted semantics. Hidden bodies preserve caller visibility.
use super::{
    TabsContext,
    model::{Kind, Node},
};
use crate::{bindings::Bindings, native_alias::native_alias, owner::Owner};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynMutationOutcome, DynMutationTicket, DynSlot, DynSlotHandle},
    layout::StyleExt,
    macros::{WidgetTrace, component},
    semantics::SemanticRole,
    text::TextStyle,
    var::StateCell,
};
use std::{
    any::TypeId,
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};
pub struct TabsContentProps<'a, T: Clone + PartialEq + 'static = usize> {
    pub value: T,
    pub keep_mounted: bool,
    pub keep_mounted_source: Option<&'a StateCell<bool>>,
}
impl<T: Clone + PartialEq + 'static> TabsContentProps<'_, T> {
    pub fn new(value: T) -> Self {
        Self {
            value,
            keep_mounted: false,
            keep_mounted_source: None,
        }
    }
}
type Factory = Rc<dyn Fn(&DynSlotHandle, u64) -> anyhow::Result<DynMutationTicket>>;
struct Mount<T: Clone + PartialEq + 'static> {
    owner: Owner,
    alive: Cell<bool>,
    serial: Cell<u64>,
    pending: Cell<bool>,
    mounted: Cell<bool>,
    failed: Cell<bool>,
    body_type: Cell<Option<TypeId>>,
    node: RefCell<Option<Node<T>>>,
    factory: RefCell<Option<Factory>>,
    keep: RefCell<StateCell<bool>>,
    shown: StateCell<bool>,
    bindings: Bindings,
    redraw: Rc<Cell<bool>>,
}
struct Retirement<T: Clone + PartialEq + 'static>(Rc<Mount<T>>);
impl<T: Clone + PartialEq + 'static> Drop for Retirement<T> {
    fn drop(&mut self) {
        self.0.retire();
    }
}
impl<T: Clone + PartialEq + 'static> Mount<T> {
    fn needed(&self) -> bool {
        self.alive.get() && (self.shown.get_val() || self.keep.borrow().get_val())
    }
    fn update(&self) {
        self.shown.set_if_changed(
            self.alive.get()
                && !self.failed.get()
                && self
                    .node
                    .borrow()
                    .as_ref()
                    .is_some_and(|n| n.alive() && n.selected().get_val()),
        );
        self.redraw.set(true);
    }
    fn retire(&self) {
        if !self.alive.replace(false) {
            return;
        }
        self.serial.set(self.serial.get().wrapping_add(1));
        self.bindings.clear();
        self.shown.set(false);
        self.pending.set(false);
        self.mounted.set(false);
        let factory = self.factory.take();
        let node = self.node.take();
        if let Some(node) = node {
            node.retire();
        }
        drop(factory);
    }
}
#[derive(WidgetTrace)]
struct Body<C: Widget + StyleExt + 'static, T: Clone + PartialEq + 'static> {
    #[widget_trace]
    inner: Box<C>,
    owner: Weak<Mount<T>>,
    shown: StateCell<bool>,
}
impl<C: Widget + StyleExt + WidgetTraceNode + 'static, T: Clone + PartialEq + 'static> Body<C, T> {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        Ok(Box::new(Self {
            inner: C::build(ctx)?,
            owner: Weak::new(),
            shown: StateCell::new(false),
        }))
    }
    fn before_scope(&mut self, ctx: &mut BuildContext, v: bool) -> gfx_ui::errors::Result<bool> {
        if let Some(owner) = self.owner.upgrade() {
            let node = owner.node.borrow().clone();
            if let Some(node) = node
                && let Ok(model) = node.model()
            {
                model.prepare(ctx)?;
            }
        }
        self.inner
            .before_compute_layout(ctx, v && self.shown.get_val())
    }
    fn hit_scope(
        &self,
        r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        p: (f32, f32),
        c: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        if self.shown.get_val() {
            self.inner.hit_test(r, p, c)
        } else {
            Ok(false)
        }
    }
}
native_alias!([<C:Widget+StyleExt+WidgetTraceNode+'static,T:Clone+PartialEq+'static>] Body<C,T> =>C,build:Self::construct,before:Self::before_scope,hit:Self::hit_scope);
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct TabsContent<T: Clone + PartialEq + 'static = usize> {
    #[child]
    root: DynSlot,
    #[default(None)]
    mount: Option<Rc<Mount<T>>>,
}
impl<T: Clone + PartialEq + 'static> TabsContent<T> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let mount = Rc::new(Mount {
            owner: Owner::new(ctx, self.root.as_ref(), "Tabs Content")?,
            alive: Cell::new(true),
            serial: Cell::new(0),
            pending: Cell::new(false),
            mounted: Cell::new(false),
            failed: Cell::new(false),
            body_type: Cell::new(None),
            node: RefCell::new(None),
            factory: RefCell::new(None),
            keep: RefCell::new(StateCell::new(false)),
            shown: StateCell::new(false),
            bindings: Bindings::default(),
            redraw: self.root.get_base().get_redraw_signal(),
        });
        self.root
            .visible(&mount.shown)
            .display(gfx_ui::lib::taffy::Display::Block);
        let lease = Retirement(mount.clone());
        ctx.on_unmount(self.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        self.mount = Some(mount);
        Ok(())
    }
    fn clear(&self) -> anyhow::Result<()> {
        let m = self.mount.as_ref().unwrap();
        m.serial.set(m.serial.get().wrapping_add(1));
        m.pending.set(false);
        m.mounted.set(false);
        self.root.handle().clear()?;
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let m = self.mount.as_ref().unwrap().clone();
        m.owner.validate(ctx)?;
        let node = m.node.borrow().clone();
        if let Some(node) = node
            && let Ok(model) = node.model()
        {
            model.prepare(ctx)?;
        }
        let selected = m.alive.get()
            && !m.failed.get()
            && m.node
                .borrow()
                .as_ref()
                .is_some_and(|n| n.alive() && n.selected().get_val());
        m.shown.set_if_changed(selected);
        if !m.needed() {
            if m.pending.get() || m.mounted.get() {
                self.clear()?;
            }
            return Ok(());
        }
        if !m.mounted.get() && !m.pending.get() && !m.failed.get() {
            let factory = m.factory.borrow().clone();
            if let Some(factory) = factory {
                m.serial.set(m.serial.get().wrapping_add(1));
                m.pending.set(true);
                if let Err(e) = factory(&self.root.handle(), m.serial.get()) {
                    m.pending.set(false);
                    m.failed.set(true);
                    m.shown.set(false);
                    return Err(e.into());
                }
            }
        }
        Ok(())
    }
    pub fn surface(&self) -> &gfx_ui::elements::Rect {
        self.root.surface()
    }
    pub fn surface_mut(&mut self) -> &mut gfx_ui::elements::Rect {
        self.root.surface_mut()
    }
    pub fn is_mounted(&self) -> bool {
        self.mount.as_ref().is_some_and(|m| m.mounted.get())
    }
    pub fn configure<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        root: &TabsContext<T>,
        props: TabsContentProps<'_, T>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: Fn(&mut Box<C>, &mut BuildContext) -> gfx_ui::errors::Result<()> + 'static,
    {
        self.mount.as_ref().unwrap().owner.validate(ctx)?;
        let model = root.model()?;
        model.validate(ctx)?;
        let m = self.mount.as_ref().unwrap().clone();
        if !m.alive.get() || !ctx.tree.has_node(self.id()) {
            return Err(anyhow::anyhow!("Tabs Content has retired").into());
        }
        let replace = m.body_type.get().is_some_and(|t| t != TypeId::of::<C>());
        m.bindings.clear();
        if m.pending.get() || replace {
            self.clear()?;
        }
        let old = m.node.take();
        if let Some(old) = old {
            old.retire();
        }
        let node = Node::new(
            ctx,
            self.root.as_mut(),
            &model,
            Kind::Panel,
            None,
            props.value,
            StateCell::new(false),
        )?;
        m.node.replace(Some(node.clone()));
        // The logical Tabs root can retire while a caller retains the physical panel object.
        // End its factory lease immediately, not only when that object is later dropped.
        let weak = Rc::downgrade(&m);
        node.on_retire(move || {
            if let Some(m) = weak.upgrade() {
                let retired = m.node.borrow().as_ref().is_some_and(|n| !n.alive());
                if retired {
                    m.retire();
                }
            }
        });
        m.body_type.set(Some(TypeId::of::<C>()));
        m.keep.replace(
            props
                .keep_mounted_source
                .cloned()
                .unwrap_or_else(|| StateCell::new(props.keep_mounted)),
        );
        m.failed.set(false);
        self.root.surface_mut().drop_events(ctx)?;
        self.root
            .semantic_role(SemanticRole::TabPanel)
            .flex_grow(1.0);
        self.root.on_focused(ctx, |_| Ok(()));
        self.root.interaction_handle().set_activation_target(false);
        ctx.provide_default_text_style(
            self.id(),
            TextStyle {
                font_size: Some(14.0),
                line_height: Some(20.0.into()),
                ..Default::default()
            },
        )?;
        let weak = Rc::downgrade(&m);
        m.bindings.watch(&node.selected(), move |_| {
            if let Some(m) = weak.upgrade() {
                m.update();
            }
        });
        let weak = Rc::downgrade(&m);
        let keep = m.keep.borrow().clone();
        m.bindings.watch(&keep, move |_| {
            if let Some(m) = weak.upgrade() {
                m.update();
            }
        });
        let factory = Rc::new(factory);
        let owner = Rc::downgrade(&m);
        let mount_factory: Factory = Rc::new(move |slot, serial| {
            let weak = owner.clone();
            // Queued setup must not retain application captures after owner cancellation.
            let configure = Rc::downgrade(&factory);
            let (_, ticket) = slot.set_with::<Body<C, T>, _>(move |body, ctx| {
                let Some(m) = weak.upgrade() else {
                    return Ok(());
                };
                if !m.alive.get() || m.serial.get() != serial || !m.needed() {
                    return Ok(());
                }
                body.owner = weak.clone();
                body.shown = m.shown.clone();
                let Some(configure) = configure.upgrade() else {
                    return Ok(());
                };
                configure(&mut body.inner, ctx)?;
                // A user factory may change selection while queued. Settle it before this candidate can paint.
                let node = m.node.borrow().clone();
                if let Some(node) = node
                    && let Ok(model) = node.model()
                {
                    model.prepare(ctx)?;
                }
                Ok(())
            })?;
            let weak = owner.clone();
            ticket.on_complete(move |outcome| {
                if let Some(m) = weak.upgrade()
                    && m.alive.get()
                    && m.serial.get() == serial
                {
                    m.pending.set(false);
                    match outcome {
                        DynMutationOutcome::Committed { .. } => m.mounted.set(true),
                        DynMutationOutcome::Rejected { .. } => {
                            m.failed.set(true);
                            m.shown.set(false)
                        }
                        DynMutationOutcome::Pending => {}
                    }
                    m.update();
                }
            });
            Ok(ticket)
        });
        let previous = m.factory.replace(Some(mount_factory));
        drop(previous);
        m.update();
        Ok(())
    }
}
