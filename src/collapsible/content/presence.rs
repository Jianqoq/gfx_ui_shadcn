//! The keyed parent owns each authored Panel's complete native lifetime.
use super::{
    CollapsibleContentContext, CollapsibleContentProps, CollapsibleContentRender,
    CollapsibleContentRenderProps, CollapsibleContext, CollapsiblePanelSurface, model::Panel,
};
use crate::{bindings::Bindings, native_alias::native_alias};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::Rect,
    hit_test::result::BoxHitTestResult,
    ids::ElementId,
    interaction::spatial_index::ClipRegion,
    layout::StyleExt,
    macros::WidgetTrace,
    motion::{AnimatePresence, PresenceChild, PresenceRegistration},
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

struct Mounted {
    id: ElementId,
    panel: Panel,
    exit: PresenceRegistration,
}

#[derive(Default)]
struct Mount {
    retired: Cell<bool>,
    current: RefCell<Option<Mounted>>,
}

impl Mount {
    fn panel(&self, id: ElementId) -> Option<Panel> {
        self.current
            .borrow()
            .as_ref()
            .filter(|mounted| mounted.id == id)
            .map(|mounted| mounted.panel.clone())
    }

    fn end_exit(&self) {
        let token = self.current.borrow().as_ref().and_then(|mounted| {
            if mounted.panel.present() {
                None
            } else {
                mounted.exit.exit_token()
            }
        });
        if let Some(token) = token {
            token.complete();
        }
    }

    fn retire(&self) {
        self.retired.set(true);
        if let Some(mounted) = self.current.take() {
            mounted.panel.retire();
        }
    }
}

struct Recipe {
    key: u64,
    root: CollapsibleContext,
    keep: StateCell<bool>,
    found: StateCell<bool>,
    has_been_closed: Cell<bool>,
    mount: Rc<Mount>,
    factory: Box<dyn Fn() -> PresenceChild>,
    bindings: Bindings,
}

impl Recipe {
    fn wanted(&self) -> bool {
        self.root.snapshot().is_ok_and(|state| {
            if !state.open {
                self.has_been_closed.set(true);
            }
            state.open || self.keep.get_val() || self.found.get_val()
        })
    }
}

impl Drop for Recipe {
    fn drop(&mut self) {
        self.bindings.clear();
        self.mount.retire();
    }
}

#[derive(Default)]
struct Recipes {
    active: Option<Rc<Recipe>>,
    pending: Option<Rc<Recipe>>,
}

/// A real layout parent for a conditionally mounted authored Panel.
///
/// Use this as the Collapsible Root's surface, or as the Panel's intended layout parent.
/// Its keyed child is the actual authored surface. Closing eventually destroys that child
/// and its state. Retention policies keep the same child and suppress its content as needed.
#[derive(WidgetTrace)]
pub struct CollapsibleContentPresence {
    #[widget_trace]
    inner: Box<AnimatePresence<u64>>,
    recipes: Rc<RefCell<Recipes>>,
    requested: Option<u64>,
    next_key: u64,
}

impl CollapsibleContentPresence {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        ctx.construct(|ctx| {
            let inner = AnimatePresence::<u64>::build(ctx)?;
            let recipes = Rc::new(RefCell::new(Recipes::default()));
            let retired = recipes.clone();
            let bindings = Bindings::default();
            bindings.attach(ctx, inner.id())?;
            bindings.on_retire(move || drop(retired.take()));
            Ok(Box::new(Self {
                inner,
                recipes,
                requested: None,
                next_key: 0,
            }))
        })
    }

    pub fn surface_mut(&mut self) -> &mut Rect {
        self.inner.surface_mut()
    }

    /// The actual Panel while committed, including retained panels and active exits.
    pub fn panel_id(&self) -> Option<ElementId> {
        let recipes = self.recipes.borrow();
        self.inner.element(&recipes.active.as_ref()?.key)
    }

    pub fn context(&self) -> Option<CollapsibleContentContext> {
        let recipes = self.recipes.borrow();
        let recipe = recipes.active.as_ref()?;
        let id = self.inner.element(&recipe.key)?;
        Some(recipe.mount.panel(id)?.context())
    }

    /// Configure the retained factory and retention inputs.
    ///
    /// The recipe is reused on every mount. Use reactive sources to update a mounted
    /// Panel's settings. A replacement retires the previous subtree once the native host commits it.
    pub fn configure<W, C>(
        &mut self,
        ctx: &mut BuildContext,
        root: &CollapsibleContext,
        props: CollapsibleContentRenderProps<'_>,
        surface: impl Fn(
            &mut CollapsibleContentRender<W>,
            &mut BuildContext,
        ) -> gfx_ui::errors::Result<()>
        + 'static,
        body: impl Fn(&mut Box<C>, &mut BuildContext) -> gfx_ui::errors::Result<()> + 'static,
    ) -> anyhow::Result<()>
    where
        W: CollapsiblePanelSurface,
        C: Widget + StyleExt + WidgetTraceNode + 'static,
    {
        ctx.validate_widget_owner(self)?;
        root.validate(ctx)?;
        let keep = props
            .panel
            .keep_mounted_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.panel.keep_mounted));
        let found = props
            .panel
            .hidden_until_found_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.panel.hidden_until_found));
        let attributes = props.attributes.cloned();
        let binding = root.clone();
        let retained = keep.clone();
        let searchable = found.clone();
        let mount = Rc::new(Mount::default());
        let slot = mount.clone();
        let surface = Rc::new(surface);
        let body = Rc::new(body);
        let factory = Box::new(move || {
            let slot = slot.clone();
            let binding = binding.clone();
            let retained = retained.clone();
            let searchable = searchable.clone();
            let attributes = attributes.clone();
            let surface = surface.clone();
            let body = body.clone();
            PresenceChild::new::<CollapsibleContentRender<W>>(move |widget, ctx| {
                if slot.retired.get() {
                    return Ok(());
                }
                surface(widget.view.as_mut(), ctx)?;
                widget.view.configure_factory(
                    ctx,
                    &binding,
                    CollapsibleContentRenderProps {
                        panel: CollapsibleContentProps {
                            keep_mounted_source: Some(&retained),
                            hidden_until_found_source: Some(&searchable),
                            ..Default::default()
                        },
                        attributes: attributes.as_ref(),
                    },
                    move |widget, ctx| body(widget, ctx),
                    true,
                )?;
                let id = widget.id();
                let exit = widget
                    .presence()
                    .and_then(|presence| presence.register())
                    .ok_or_else(|| anyhow::anyhow!("Missing native presence registration"))?;
                let retire = Rc::downgrade(&slot);
                ctx.on_unmount(id, move |_| {
                    if let Some(slot) = retire.upgrade() {
                        let current = slot
                            .current
                            .borrow()
                            .as_ref()
                            .is_some_and(|mounted| mounted.id == id);
                        if current {
                            drop(slot.current.take());
                        }
                    }
                    Ok(())
                })?;
                let old = slot.current.replace(Some(Mounted {
                    id,
                    panel: widget.view.panel.clone(),
                    exit,
                }));
                drop(old);
                Ok(())
            })
        });
        let bindings = Bindings::default();
        for source in [&keep, &found] {
            let redraw = self.get_base().get_redraw_signal();
            bindings.watch(source, move |_| redraw.set(true));
        }
        self.next_key = self.next_key.wrapping_add(1);
        let old = self.recipes.borrow_mut().pending.replace(Rc::new(Recipe {
            key: self.next_key,
            root: root.clone(),
            keep,
            found,
            has_been_closed: Cell::new(!root.snapshot()?.open),
            mount,
            factory,
            bindings,
        }));
        drop(old);
        self.get_base().request_redraw();
        Ok(())
    }

    fn before_scope(
        &mut self,
        ctx: &mut BuildContext,
        parent_visible: bool,
    ) -> gfx_ui::errors::Result<bool> {
        let (recipe, pending) = {
            let recipes = self.recipes.borrow();
            (
                recipes
                    .pending
                    .as_ref()
                    .or(recipes.active.as_ref())
                    .cloned(),
                recipes.pending.is_some(),
            )
        };
        let wanted = recipe.as_ref().filter(|recipe| recipe.wanted());
        let requested = wanted.map(|recipe| recipe.key);
        if requested != self.requested {
            self.inner
                .reconcile(wanted.map(|recipe| (recipe.key, (recipe.factory)())))?;
            self.requested = requested;
        }
        if let Some(recipe) = &recipe {
            recipe.mount.end_exit();
        }
        let mut visible = match self.inner.before_compute_layout(ctx, parent_visible) {
            Ok(visible) => visible,
            Err(error) => {
                // A rejected native batch keeps the old child. Keep its recipe and control
                // lease too, and let the next frame reconcile that recipe's current inputs.
                if pending && requested.and_then(|key| self.inner.element(&key)).is_none() {
                    let rejected = self.recipes.borrow_mut().pending.take();
                    drop(rejected);
                    self.get_base().request_redraw();
                }
                return Err(error);
            }
        };
        if let Some(recipe) = &recipe {
            let id = self.inner.element(&recipe.key);
            let previous = if pending && (requested.is_none() || id.is_some()) {
                let mut recipes = self.recipes.borrow_mut();
                let accepted = recipes.pending.take();
                std::mem::replace(&mut recipes.active, accepted)
            } else {
                None
            };
            let published = if recipe.wanted()
                && let Some(id) = id
                && let Some(panel) = recipe.mount.panel(id)
            {
                panel.commit_registration(
                    recipe.has_been_closed.get() && recipe.root.snapshot()?.open,
                )?
            } else {
                false
            };
            // Publish the successor's relation before retiring the existing control target.
            drop(previous);
            if published {
                // Prepare the newly published Panel with the same native mutation epoch.
                // Its deferred factory and accessibility relationship are ready together.
                visible = self.inner.before_compute_layout(ctx, parent_visible)?;
            }
            recipe.mount.end_exit();
            if self.inner.element(&recipe.key).is_none() {
                recipe.root.finish_close_without_panel();
            }
        }
        Ok(visible)
    }

    fn hit_scope(
        &self,
        result: &mut BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.hit_test(result, point, clip)
    }
}

native_alias!([] CollapsibleContentPresence => AnimatePresence<u64>,
    build:Self::construct,before:Self::before_scope,hit:Self::hit_scope);
