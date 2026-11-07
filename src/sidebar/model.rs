use super::structure::{Kind, Part};
use crate::{bindings::Bindings, owner::Owner, scoped, theme::Theme};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    ids::ElementId,
    input::{ElementState, Key},
    interaction::WindowKeyEvent,
    layout::StyleExt,
    macros::component,
    prelude::*,
    var::{State, StateCell, batch},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

pub(super) const BREAKPOINT: f32 = 768.0;
const DEFAULT_WIDTH: (f32, f32) = (256.0, 48.0);

#[derive(Clone, Copy)]
pub struct SidebarProviderProps<'a> {
    pub default_open: bool,
    pub open: Option<&'a StateCell<bool>>,
    pub width: f32,
    pub icon_width: f32,
}
impl Default for SidebarProviderProps<'_> {
    fn default() -> Self {
        Self {
            default_open: true,
            open: None,
            width: DEFAULT_WIDTH.0,
            icon_width: DEFAULT_WIDTH.1,
        }
    }
}

pub type SidebarOpenHandler = Rc<dyn Fn(bool) -> anyhow::Result<()>>;

#[derive(Clone, Default)]
pub struct SidebarProviderEvents {
    /// Receives desktop proposals. With an external open source, update it to accept a proposal.
    pub on_open_change: Option<SidebarOpenHandler>,
    /// A host's preference store can replace the browser's desktop-only sidebar_state cookie.
    pub on_persist_desktop: Option<SidebarOpenHandler>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct ProviderId(Option<ElementId>);
type Models = RefCell<HashMap<ElementId, Weak<Model>>>;

pub(super) struct Model {
    owner: Owner,
    configured: Cell<bool>,
    controlled: Cell<bool>,
    local_open: Cell<bool>,
    events: RefCell<SidebarProviderEvents>,
    pub desktop_open: StateCell<bool>,
    pub mobile_open: StateCell<bool>,
    pub mobile: StateCell<bool>,
    pub viewport: StateCell<(f32, f32)>,
    pub widths: StateCell<(f32, f32)>,
}

impl Model {
    fn resize(&self, size: (f32, f32)) {
        batch(|| {
            self.viewport.set_if_changed(size);
            self.mobile.set_if_changed(size.0 < BREAKPOINT);
        });
    }

    fn set_open(&self, open: bool) -> anyhow::Result<()> {
        let events = self.events.borrow().clone();
        if let Some(change) = events.on_open_change {
            change(open)?;
        } else {
            self.local_open.set(open);
            if !self.controlled.get() {
                self.desktop_open.set_if_changed(open);
            }
        }
        if let Some(persist) = events.on_persist_desktop {
            persist(open)?;
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct SidebarContext(Weak<Model>);

impl SidebarContext {
    pub(super) fn model(&self) -> anyhow::Result<Rc<Model>> {
        self.0
            .upgrade()
            .filter(|model| model.configured.get())
            .ok_or_else(|| anyhow::anyhow!("SidebarProvider is missing or has retired"))
    }
    pub(super) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<Rc<Model>> {
        let model = self.model()?;
        model.owner.validate(ctx)?;
        Ok(model)
    }
    pub fn open(&self) -> anyhow::Result<bool> {
        Ok(self.model()?.desktop_open.get_val())
    }
    pub fn open_mobile(&self) -> anyhow::Result<bool> {
        Ok(self.model()?.mobile_open.get_val())
    }
    pub fn is_mobile(&self) -> anyhow::Result<bool> {
        Ok(self.model()?.mobile.get_val())
    }
    pub fn set_open(&self, open: bool) -> anyhow::Result<()> {
        self.model()?.set_open(open)
    }
    pub fn set_open_mobile(&self, open: bool) -> anyhow::Result<()> {
        self.model()?.mobile_open.set_if_changed(open);
        Ok(())
    }
    pub fn toggle(&self) -> anyhow::Result<()> {
        let model = self.model()?;
        if model.mobile.get_val() {
            model.mobile_open.set(!model.mobile_open.get_val());
            Ok(())
        } else {
            model.set_open(!model.desktop_open.get_val())
        }
    }
}

/// A logical provider lookup for native authors. Call prepare before reading the nearest context.
pub struct SidebarReading {
    provider: scoped::Reading<ProviderId>,
    models: Weak<Models>,
}
impl SidebarReading {
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.provider.prepare(ctx)
    }
    pub fn context(&self) -> anyhow::Result<SidebarContext> {
        let model = self.provider.value().get_val().0.and_then(|id| {
            self.models
                .upgrade()
                .and_then(|models| models.borrow().get(&id).cloned())
        });
        let context = SidebarContext(model.unwrap_or_default());
        context.model()?;
        Ok(context)
    }
}
pub fn use_sidebar(
    ctx: &mut BuildContext,
    owner: &impl Widget,
) -> gfx_ui::errors::Result<SidebarReading> {
    Ok(SidebarReading {
        provider: scoped::Reading::new(ctx, owner)?,
        models: ctx.window_shared(Models::default),
    })
}

#[component(hierarchy:root {content},initialize:initialize,prepare:prepare)]
pub struct SidebarProvider<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: Rect,
    #[child]
    pub content: W,
    #[default(None)]
    model: Option<Rc<Model>>,
    #[default(None)]
    provider: Option<scoped::Provider<ProviderId>>,
    #[default(None)]
    part: Option<Part>,
    #[default(Bindings::default())]
    bindings: Bindings,
}

impl<W: Widget + StyleExt + 'static> SidebarProvider<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let id = self.id();
        let model = Rc::new(Model {
            owner: Owner::new(ctx, self.root.as_ref(), "SidebarProvider")?,
            configured: Cell::new(false),
            controlled: Cell::new(false),
            local_open: Cell::new(true),
            events: RefCell::default(),
            desktop_open: StateCell::new(true),
            mobile_open: StateCell::new(false),
            mobile: StateCell::new(false),
            viewport: StateCell::new((960.0, 720.0)),
            widths: StateCell::new(DEFAULT_WIDTH),
        });
        let context = SidebarContext(Rc::downgrade(&model));
        let registry = ctx.window_shared(Models::default);
        registry
            .upgrade()
            .expect("window owns Sidebar models")
            .borrow_mut()
            .insert(id, context.0.clone());
        let model_lease = context.0.clone();
        ctx.on_unmount(id, move |_| {
            if let Some(model) = model_lease.upgrade() {
                model.configured.set(false);
                model.events.take();
            }
            if let Some(registry) = registry.upgrade() {
                registry.borrow_mut().remove(&id);
            }
            Ok(())
        })?;

        let provider = scoped::Provider::new(ctx, self.root.as_ref())?;
        provider.value().set(ProviderId(Some(id)));
        self.provider = Some(provider);
        self.part = Some(Part::new(
            ctx,
            self.root.as_ref(),
            Kind::Provider,
            "sidebar-wrapper",
        )?);
        self.bindings.attach(ctx, id)?;

        ctx.keyboard_observer(id, move |event| {
            if let WindowKeyEvent::Input {
                input, modifiers, ..
            } = event
                && input.state == ElementState::Pressed
                && matches!(&input.logical_key, Key::Character(key) if key.as_str() == "b")
                && (modifiers.control_key() || modifiers.super_key())
                && context.model().is_ok()
            {
                context.toggle()?;
            }
            Ok(())
        })?
        .set_enabled(true);

        self.model = Some(model);
        self.root.width(pct(100.0)).flex_direction(flex_column());
        self.content
            .width(pct(100.0))
            .flex_grow(1.0)
            .min_height(px(0.0))
            .flex_direction(flex_row());
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if let Some(size) = ctx.viewport_size() {
            self.model.as_ref().unwrap().resize(size);
        }
        self.provider.as_ref().unwrap().prepare(ctx)?;
        self.part.as_ref().unwrap().prepare(ctx)
    }

    pub fn context(&self) -> SidebarContext {
        SidebarContext(Rc::downgrade(self.model.as_ref().unwrap()))
    }

    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        props: SidebarProviderProps<'_>,
        events: SidebarProviderEvents,
    ) -> gfx_ui::errors::Result<()> {
        if ![props.width, props.icon_width]
            .into_iter()
            .all(|width| width.is_finite() && width >= 0.0)
        {
            return Err(anyhow::anyhow!("Sidebar widths must be finite and nonnegative").into());
        }
        let model = self.model.as_ref().unwrap();
        model.owner.validate(ctx)?;
        self.bindings.clear();
        if !model.configured.replace(true) {
            model.local_open.set(props.default_open);
        }
        model.events.replace(events);
        model.controlled.set(props.open.is_some());
        model.widths.set_if_changed((props.width, props.icon_width));
        if let Some(source) = props.open {
            let output = model.desktop_open.clone();
            self.bindings
                .watch(source, move |open| output.set_if_changed(open));
        } else {
            model.desktop_open.set_if_changed(model.local_open.get());
        }
        if let Some(size) = ctx.viewport_size() {
            model.resize(size);
        }
        let viewport = model.viewport.clone();
        self.root
            .min_height(&self.bindings.cell([viewport.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentageAuto::length(viewport.get_val().1)
            }));
        let part = self.part.as_ref().unwrap();
        let facts = part.facts();
        let tokens = theme.tokens.clone();
        self.root.color(self.bindings.value(
            [facts.dependency(), tokens.dependency()],
            move || {
                Brush::Solid(if facts.get_val().inset {
                    tokens.get_val().sidebar
                } else {
                    Color::TRANSPARENT
                })
            },
        ));
        part.attributes(
            ctx,
            &State::new(super::structure::attributes("sidebar-wrapper")),
        )?;
        Ok(())
    }
}
