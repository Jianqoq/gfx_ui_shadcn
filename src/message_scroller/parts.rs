//! Caller-owned Source parts. The generated tail slot is layout-last without reordering
//! caller children, changing native ownership, or supplying invented message contents.
use super::provider::{Inner, MessageScrollerProvider};
use crate::{bindings::Bindings, data, owner::Owner};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, GeometryHandle, Rect},
    ids::ElementId,
    layout::{LayoutSlot, StyleExt},
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    var::State,
};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

struct GeometryLifetime {
    seen: Rc<RefCell<Vec<Weak<Inner>>>>,
    id: ElementId,
}
impl Drop for GeometryLifetime {
    fn drop(&mut self) {
        for inner in self.seen.borrow().iter().filter_map(Weak::upgrade) {
            inner.geometries.borrow_mut().remove(&self.id);
            inner.targets.borrow_mut().remove(&self.id);
        }
    }
}
struct Part {
    id: ElementId,
    geometry: GeometryHandle,
    seen: Rc<RefCell<Vec<Weak<Inner>>>>,
    owner: Owner,
    provider: Option<MessageScrollerProvider>,
    attributes: State<data::Attributes>,
    _data: data::Provider,
    bindings: Bindings,
}
impl Part {
    fn new(
        ctx: &mut BuildContext,
        root: &mut impl StyleExt,
        slot: &'static str,
    ) -> gfx_ui::errors::Result<Self> {
        let geometry = root.geometry_handle(ctx)?;
        let seen = Rc::new(RefCell::new(Vec::new()));
        let lifetime = GeometryLifetime {
            seen: seen.clone(),
            id: root.id(),
        };
        ctx.on_unmount(root.id(), move |_| {
            drop(lifetime);
            Ok(())
        })?;
        let attributes = State::new(data::Attributes::default().with("slot", slot));
        let data = data::Provider::new(ctx, root)?;
        data.bind(ctx, &attributes)?;
        let bindings = Bindings::default();
        bindings.attach(ctx, root.id())?;
        Ok(Self {
            id: root.id(),
            geometry,
            seen,
            owner: Owner::new(ctx, root, "Message Scroller part")?,
            provider: None,
            attributes,
            _data: data,
            bindings,
        })
    }
    fn bind(
        &mut self,
        ctx: &BuildContext,
        provider: &MessageScrollerProvider,
    ) -> anyhow::Result<bool> {
        ctx.validate_owner(self.id)?;
        self.owner.validate(ctx)?;
        provider.validate(ctx)?;
        if self
            .provider
            .as_ref()
            .is_some_and(|current| Rc::ptr_eq(&current.0, &provider.0))
        {
            return Ok(false);
        }
        self.bindings.clear();
        provider
            .0
            .geometries
            .borrow_mut()
            .insert(self.id, self.geometry.clone());
        let weak = provider.downgrade();
        if !self.seen.borrow().iter().any(|old| old.ptr_eq(&weak)) {
            self.seen.borrow_mut().push(weak);
        }
        self.provider = Some(provider.clone());
        Ok(true)
    }
    fn prepare(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.owner.validate(ctx)?;
        self.provider
            .as_ref()
            .ok_or_else(|| {
                anyhow::anyhow!("Message Scroller parts require a MessageScrollerProvider")
            })?
            .validate(ctx)
    }
    fn finish(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        // Framework after_prepare sees adopted children, while validation of an isolated
        // candidate remains read-only toward its existing provider.
        self.provider
            .as_ref()
            .expect("prepare validated the provider")
            .commit_registrations(ctx)
    }
}
#[component(hierarchy:root, initialize:initialize, prepare:prepare, after_prepare:finish)]
pub struct MessageScroller {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    part: Option<Part>,
}
impl MessageScroller {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root
            .display(flex())
            .flex_direction(flex_column())
            .position(relative())
            .width(pct(100.))
            .height(pct(100.))
            .min_height(px(0.));
        self.root
            .clip_children(true)
            .surface_mut()
            .color(Color::TRANSPARENT);
        self.part = Some(Part::new(ctx, self.root.as_mut(), "message-scroller")?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)?;
        Ok(())
    }
    fn finish(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().finish(ctx)?;
        Ok(())
    }
    pub fn apply(
        &mut self,
        ctx: &BuildContext,
        provider: &MessageScrollerProvider,
    ) -> anyhow::Result<()> {
        let part = self.part.as_mut().unwrap();
        if !part.bind(ctx, provider)? {
            return Ok(());
        }
        let attributes = part.attributes.clone();
        let edges = provider.0.edges.clone();
        let scrolling = provider.0.autoscrolling.clone();
        let pending = provider.0.pending_default.clone();
        // Root and Viewport expose the same source pending-scroll lifetime; omitting the
        // Root flag made caller selectors disagree before the opening effect was installed.
        let state = part.bindings.cell(
            [
                edges.dependency(),
                scrolling.dependency(),
                pending.dependency(),
            ],
            move || (edges.get_val(), scrolling.get_val(), pending.get_val()),
        );
        part.bindings
            .watch(state.as_state(), move |(edges, autoscrolling, pending)| {
                let mut attrs = data::Attributes::default().with("slot", "message-scroller");
                let value = match (edges.start, edges.end) {
                    (true, true) => Some("start end"),
                    (true, false) => Some("start"),
                    (false, true) => Some("end"),
                    (false, false) => None,
                };
                if let Some(value) = value {
                    attrs = attrs.with("scrollable", value);
                }
                if autoscrolling {
                    attrs = attrs.with("autoscrolling", "");
                }
                if pending {
                    attrs = attrs.with("pending-scroll", "");
                }
                attributes.set_if_changed(attrs);
            });
        Ok(())
    }
}
type ContentBinding = Rc<RefCell<Option<Weak<Inner>>>>;
struct ContentLifetime {
    binding: ContentBinding,
    id: ElementId,
}
impl Drop for ContentLifetime {
    fn drop(&mut self) {
        if let Some(inner) = self
            .binding
            .borrow_mut()
            .take()
            .and_then(|weak| weak.upgrade())
        {
            MessageScrollerProvider(inner).detach_content(self.id);
        }
    }
}
#[component(hierarchy:root {spacer}, initialize:initialize, prepare:prepare, after_prepare:finish)]
pub struct MessageScrollerContent {
    #[default(None)]
    content_binding: Option<ContentBinding>,
    #[child]
    pub root: DynChildren,
    #[child]
    pub spacer: Rect,
    #[default(None)]
    part: Option<Part>,
}
impl MessageScrollerContent {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        // Intrinsic block height in a block viewport resolves the source h-max content;
        // a 100% minimum keeps an empty transcript as tall as the viewport.
        self.root
            .display(flex())
            .flex_direction(flex_column())
            .height(gfx_ui::lib::taffy::Dimension::auto())
            .min_height(pct(100.))
            .semantic_role(SemanticRole::Log);
        self.root.surface_mut().color(Color::TRANSPARENT);
        self.spacer
            .layout_slot(LayoutSlot::After)
            .display(gfx_ui::lib::taffy::Display::None)
            .flex_shrink(0.)
            .color(Color::TRANSPARENT);
        self.part = Some(Part::new(
            ctx,
            self.root.as_mut(),
            "message-scroller-content",
        )?);
        let binding = Rc::new(RefCell::new(None));
        let lifetime = ContentLifetime {
            binding: binding.clone(),
            id: self.id(),
        };
        ctx.on_unmount(self.id(), move |_| {
            drop(lifetime);
            Ok(())
        })?;
        self.content_binding = Some(binding);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)?;
        Ok(())
    }
    fn finish(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().finish(ctx)?;
        Ok(())
    }
    pub fn apply(
        &mut self,
        ctx: &BuildContext,
        provider: &MessageScrollerProvider,
    ) -> anyhow::Result<()> {
        if !self.part.as_mut().unwrap().bind(ctx, provider)? {
            return Ok(());
        }
        let binding = self.content_binding.as_ref().unwrap();
        if let Some(old) = binding.borrow_mut().take().and_then(|weak| weak.upgrade()) {
            MessageScrollerProvider(old).detach_content(self.id());
        }
        provider.bind_content(ctx, self.id(), self.spacer.id())?;
        let part = self.part.as_ref().unwrap();
        let tail = provider.0.tail.clone();
        self.spacer
            .height(&part.bindings.cell([tail.dependency()], move || {
                gfx_ui::lib::taffy::Dimension::length(tail.get_val().0)
            }));
        let tail = provider.0.tail.clone();
        self.spacer
            .display(&part.bindings.cell([tail.dependency()], move || {
                if tail.get_val().0 > 0. {
                    gfx_ui::lib::taffy::Display::Flex
                } else {
                    gfx_ui::lib::taffy::Display::None
                }
            }));
        let tail = provider.0.tail.clone();
        self.spacer
            .margin_top(&part.bindings.cell([tail.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentageAuto::length(if tail.get_val().0 > 0. {
                    -tail.get_val().1
                } else {
                    0.
                })
            }));
        *binding.borrow_mut() = Some(provider.downgrade());
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MessageScrollerItemProps {
    pub message_id: Option<String>,
    pub scroll_anchor: bool,
}
struct Registration {
    key: ElementId,
    alive: bool,
    provider: Option<Weak<Inner>>,
    id: Option<String>,
    providers_seen: Vec<Weak<Inner>>,
}
impl Registration {
    fn detach(&mut self) {
        if let Some(inner) = self.provider.as_ref().and_then(Weak::upgrade)
            && let Some(id) = self.id.as_ref()
        {
            MessageScrollerProvider(inner).unregister(id, self.key);
        }
        self.provider = None;
        self.id = None;
    }
    fn bind(
        &mut self,
        ctx: &BuildContext,
        provider: &MessageScrollerProvider,
        id: Option<String>,
    ) -> anyhow::Result<()> {
        let weak = provider.downgrade();
        if self.id == id
            && self
                .provider
                .as_ref()
                .is_some_and(|current| current.ptr_eq(&weak))
        {
            return Ok(());
        }
        // Same-id reconfiguration is not a fresh ref callback. Preserve the newer winner.
        self.detach();
        if let Some(id) = id.as_ref() {
            provider.register(ctx, id, self.key)?;
        }
        if !self
            .providers_seen
            .iter()
            .any(|previous| previous.ptr_eq(&weak))
        {
            self.providers_seen.push(weak.clone());
        }
        self.provider = Some(weak);
        self.id = id;
        Ok(())
    }
}
struct ItemLifetime(Rc<RefCell<Registration>>);
impl Drop for ItemLifetime {
    fn drop(&mut self) {
        let mut item = self.0.borrow_mut();
        // Detach while the observer can still distinguish the current target from an
        // earlier registration. Retiring the key first would erase that distinction.
        item.detach();
        for inner in item.providers_seen.iter().filter_map(Weak::upgrade) {
            inner.model.borrow_mut().retire(&item.key);
            inner.targets.borrow_mut().remove(&item.key);
        }
        item.alive = false;
    }
}
#[component(hierarchy:root, initialize:initialize, prepare:prepare, after_prepare:finish)]
pub struct MessageScrollerItem {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    registration: Option<Rc<RefCell<Registration>>>,
}
impl MessageScrollerItem {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root.min_width(px(0.)).flex_shrink(0.);
        self.root.surface_mut().color(Color::TRANSPARENT);
        self.part = Some(Part::new(ctx, self.root.as_mut(), "message-scroller-item")?);
        let registration = Rc::new(RefCell::new(Registration {
            key: self.id(),
            alive: true,
            provider: None,
            id: None,
            providers_seen: Vec::new(),
        }));
        let lifetime = ItemLifetime(registration.clone());
        ctx.on_unmount(self.id(), move |_| {
            drop(lifetime);
            Ok(())
        })?;
        self.registration = Some(registration);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)?;
        Ok(())
    }
    fn finish(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().finish(ctx)?;
        Ok(())
    }
    pub fn apply(
        &mut self,
        ctx: &BuildContext,
        provider: &MessageScrollerProvider,
        props: MessageScrollerItemProps,
    ) -> anyhow::Result<()> {
        let part = self.part.as_mut().unwrap();
        part.bind(ctx, provider)?;
        let mut item = self.registration.as_ref().unwrap().borrow_mut();
        anyhow::ensure!(item.alive, "Message Scroller item has retired");
        item.bind(ctx, provider, props.message_id.clone())?;
        let mut attributes = data::Attributes::default()
            .with("slot", "message-scroller-item")
            .with(
                "scroll-anchor",
                if props.scroll_anchor { "true" } else { "false" },
            );
        if let Some(id) = props.message_id {
            attributes = attributes.with("message-id", id);
        }
        part.attributes.set_if_changed(attributes);
        Ok(())
    }
}
