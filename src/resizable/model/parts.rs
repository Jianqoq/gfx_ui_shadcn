use super::Model;
use crate::data::{Attributes, Provider};
use crate::resizable::{
    PanelSize, ResizableOrientation, ResizablePanelEvents, ResizablePanelProps, geometry::Kind,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    semantics::SemanticsHandle,
    var::{State, StateCell},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

#[derive(Clone)]
pub(super) enum Child {
    Panel(Rc<PanelPart>),
    Handle(Rc<HandlePart>),
    Static(ElementId),
}
impl Child {
    pub fn id(&self) -> ElementId {
        match self {
            Self::Panel(part) => part.id,
            Self::Handle(part) => part.id,
            Self::Static(id) => *id,
        }
    }

    pub fn kind(&self) -> Kind {
        match self {
            Self::Panel(_) => Kind::Panel,
            Self::Handle(_) => Kind::Handle,
            Self::Static(_) => Kind::Static,
        }
    }
}

pub(crate) struct PanelPart {
    pub id: ElementId,
    pub alive: Rc<Cell<bool>>,
    pub props: RefCell<ResizablePanelProps>,
    pub group: RefCell<Weak<Model>>,
    pub weight: StateCell<f32>,
    pub pixels: Cell<f64>,
    pub expand_to: Cell<Option<f64>>,
    pub events: RefCell<ResizablePanelEvents>,
    pub last_reading: Cell<Option<((f32, f32), PanelSize)>>,
}
impl PanelPart {
    pub fn key(&self) -> String {
        self.props
            .borrow()
            .id
            .clone()
            .unwrap_or_else(|| format!("{:?}", self.id))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum HandlePhase {
    #[default]
    Inactive,
    Hover,
    Active,
}
impl HandlePhase {
    pub fn name(self) -> &'static str {
        match self {
            Self::Inactive => "inactive",
            Self::Hover => "hover",
            Self::Active => "active",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(in crate::resizable) struct HandleReading {
    pub panel: ElementId,
    pub value: f64,
    pub range: Option<(f64, f64)>,
    pub enabled: bool,
}
pub(crate) struct HandlePart {
    pub id: ElementId,
    pub alive: Rc<Cell<bool>>,
    pub key: RefCell<String>,
    pub group: RefCell<Weak<Model>>,
    pub orientation: StateCell<ResizableOrientation>,
    pub phase: StateCell<HandlePhase>,
    pub focused: StateCell<bool>,
    pub semantics: SemanticsHandle,
    pub(in crate::resizable) reading: Cell<Option<HandleReading>>,
}

#[derive(Default)]
pub(crate) struct Registry {
    pub revision: Cell<u64>,
    entries: RefCell<HashMap<ElementId, Entry>>,
}
enum Entry {
    Panel(Weak<PanelPart>),
    Handle(Weak<HandlePart>),
}
impl Registry {
    pub fn get(ctx: &mut BuildContext) -> Rc<Self> {
        ctx.window_shared(Self::default)
            .upgrade()
            .expect("window owns Resizable registry")
    }
    pub fn changed(&self) {
        self.revision.set(self.revision.get().wrapping_add(1));
    }
    pub(super) fn child(&self, id: ElementId) -> Child {
        match self.entries.borrow().get(&id) {
            Some(Entry::Panel(part)) => part.upgrade().filter(|p| p.alive.get()).map(Child::Panel),
            Some(Entry::Handle(part)) => {
                part.upgrade().filter(|p| p.alive.get()).map(Child::Handle)
            }
            None => None,
        }
        .unwrap_or(Child::Static(id))
    }
    pub fn panel(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        part: &Rc<PanelPart>,
    ) -> anyhow::Result<()> {
        self.register(
            ctx,
            part.id,
            part.alive.clone(),
            Entry::Panel(Rc::downgrade(part)),
        )
    }
    pub fn handle(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        part: &Rc<HandlePart>,
    ) -> anyhow::Result<()> {
        self.register(
            ctx,
            part.id,
            part.alive.clone(),
            Entry::Handle(Rc::downgrade(part)),
        )
    }
    fn register(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        id: ElementId,
        alive: Rc<Cell<bool>>,
        entry: Entry,
    ) -> anyhow::Result<()> {
        let lease = Registration {
            registry: Rc::downgrade(self),
            id,
            alive,
        };
        ctx.on_unmount(id, move |_| {
            drop(lease);
            Ok(())
        })?;
        self.entries.borrow_mut().insert(id, entry);
        self.changed();
        Ok(())
    }
}
struct Registration {
    registry: Weak<Registry>,
    id: ElementId,
    alive: Rc<Cell<bool>>,
}
impl Drop for Registration {
    fn drop(&mut self) {
        self.alive.set(false);
        if let Some(registry) = self.registry.upgrade() {
            registry.entries.borrow_mut().remove(&self.id);
            registry.changed();
        }
    }
}

pub(crate) struct AttributesPart {
    _provider: Provider,
    pub source: State<Attributes>,
}
impl AttributesPart {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        source: Attributes,
    ) -> anyhow::Result<Self> {
        let provider = Provider::new(ctx, root)?;
        let source = State::new(source);
        provider.bind(ctx, &source)?;
        Ok(Self {
            _provider: provider,
            source,
        })
    }
}
