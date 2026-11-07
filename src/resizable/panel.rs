use super::{
    PanelLength, PanelSize, ResizablePanelEvents, ResizablePanelProps,
    model::{
        Model,
        parts::{AttributesPart, PanelPart, Registry},
    },
};
use crate::{data::Attributes, owner::Owner};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    errors::Result,
    layout::StyleExt,
    lib::taffy::Display,
    macros::component,
    prelude::*,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

/// The outer panel retains its flex weight and clip. Style and populate the inner content host.
#[component(hierarchy:root {content},initialize:initialize)]
pub struct ResizablePanel {
    #[child]
    root: Rect,
    #[child]
    pub content: DynChildren,
    #[default(None)]
    registration: Option<Registration>,
}
struct Registration {
    owner: Owner,
    part: Rc<PanelPart>,
    registry: Rc<Registry>,
    attributes: AttributesPart,
}
impl ResizablePanel {
    fn initialize(&mut self, ctx: &mut BuildContext) -> Result<()> {
        let id = self.id();
        let part = Rc::new(PanelPart {
            id,
            alive: Rc::new(Cell::new(true)),
            props: RefCell::default(),
            group: RefCell::default(),
            weight: StateCell::new(1.),
            pixels: Cell::default(),
            expand_to: Cell::default(),
            events: RefCell::default(),
            last_reading: Cell::default(),
        });
        self.root
            .display(flex())
            .flex_basis(px(0.))
            .flex_shrink(1.)
            .flex_grow(&part.weight)
            .min_width(px(0.))
            .min_height(px(0.))
            .max_width(pct(100.))
            .max_height(pct(100.))
            .clip_children(true);
        self.content
            .display(Display::Block)
            .flex_grow(1.)
            .max_width(pct(100.))
            .max_height(pct(100.));
        let owner = Owner::new(ctx, self.root.as_ref(), "ResizablePanel")?;
        let registry = Registry::get(ctx);
        registry.panel(ctx, &part)?;
        let attributes =
            AttributesPart::new(ctx, self.root.as_ref(), panel_attributes(&part.key()))?;
        self.registration = Some(Registration {
            owner,
            part,
            registry,
            attributes,
        });
        Ok(())
    }

    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        props: ResizablePanelProps,
        events: ResizablePanelEvents,
    ) -> Result<()> {
        let registration = self.registration.as_ref().expect("initialized panel");
        registration.owner.validate(ctx)?;
        props.validate()?;
        if *registration.part.props.borrow() != props {
            registration.part.props.replace(props);
            registration.part.expand_to.set(None);
            registration.part.last_reading.set(None);
            registration
                .attributes
                .source
                .set_if_changed(panel_attributes(&registration.part.key()));
            registration.registry.changed();
            self.get_base().request_redraw();
        }
        registration.part.events.replace(events);
        Ok(())
    }

    pub fn panel_ref(&self) -> ResizablePanelRef {
        ResizablePanelRef(Rc::downgrade(
            &self.registration.as_ref().expect("initialized panel").part,
        ))
    }
}

fn panel_attributes(id: &str) -> Attributes {
    Attributes::default()
        .with("slot", "resizable-panel")
        .with("panel", "")
        .with("id", id)
}

/// Imperative access to a mounted panel, independent of its retained Rust widget or content.
#[derive(Clone)]
pub struct ResizablePanelRef(Weak<PanelPart>);
impl ResizablePanelRef {
    fn model(&self) -> anyhow::Result<(Rc<Model>, gfx_ui::ids::ElementId)> {
        let part = self
            .0
            .upgrade()
            .filter(|part| part.alive.get())
            .ok_or_else(|| anyhow::anyhow!("ResizablePanel has retired"))?;
        let model = part
            .group
            .borrow()
            .upgrade()
            .filter(|model| model.contains(part.id))
            .ok_or_else(|| {
                anyhow::anyhow!("ResizablePanel must be a direct child of a mounted group")
            })?;
        Ok((model, part.id))
    }

    pub fn get_size(&self) -> anyhow::Result<PanelSize> {
        let (model, id) = self.model()?;
        model.get_size(id)
    }

    pub fn is_collapsed(&self) -> anyhow::Result<bool> {
        let (model, id) = self.model()?;
        model.is_collapsed(id)
    }

    pub fn resize(&self, size: PanelLength) -> anyhow::Result<()> {
        let (model, id) = self.model()?;
        model.resize_panel(id, size)
    }

    pub fn collapse(&self) -> anyhow::Result<()> {
        let (model, id) = self.model()?;
        model.collapse_panel(id, true)
    }

    pub fn expand(&self) -> anyhow::Result<()> {
        let (model, id) = self.model()?;
        model.collapse_panel(id, false)
    }
}
