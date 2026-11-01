//! Window-local CSS-like structural facts. Geometry is always left to the official Taffy engine.
use super::{CardProps, CardSize};
use crate::{bindings::Bindings, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    layout::LayoutTreeScope,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Card,
    Header,
    Title,
    Description,
    Action,
    Content,
    Footer,
    Image,
}
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Structure {
    pub spacing: f32,
    pub small: bool,
    pub footer: bool,
    pub action: bool,
    pub description: bool,
    pub leading_image: bool,
    pub image_first: bool,
    pub image_last: bool,
}
#[derive(Clone, Copy, PartialEq)]
struct Scope {
    spacing: f32,
    small: bool,
}
struct Entry {
    id: ElementId,
    kind: Kind,
    alive: Cell<bool>,
    scope: Cell<Option<Scope>>,
    facts: StateCell<Structure>,
}
struct Registry {
    entries: RefCell<HashMap<ElementId, Weak<Entry>>>,
    revision: Cell<u64>,
    prepared: Cell<Option<(u64, u64)>>,
    redraw: Weak<Cell<bool>>,
}
impl Registry {
    fn new(redraw: Weak<Cell<bool>>) -> Self {
        Self {
            entries: RefCell::default(),
            revision: Cell::new(0),
            prepared: Cell::new(None),
            redraw,
        }
    }
    fn changed(&self) {
        self.revision.set(self.revision.get().wrapping_add(1));
        if let Some(redraw) = self.redraw.upgrade() {
            redraw.set(true);
        }
    }
    fn refresh(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        let key = (ctx.tree.structure_generation(), self.revision.get());
        if self.prepared.get() == Some(key) {
            return Ok(());
        }
        let live: HashMap<_, _> = self
            .entries
            .borrow()
            .iter()
            .filter_map(|(&id, e)| {
                e.upgrade()
                    .filter(|e| e.alive.get() && ctx.tree.has_node(id))
                    .map(|e| (id, e))
            })
            .collect();
        let mut facts: HashMap<_, Structure> =
            live.keys().map(|&id| (id, Structure::default())).collect();
        for (&id, entry) in &live {
            let mut nearest = None;
            let mut small = false;
            for ancestor in ctx.tree.node(id)?.ancestors().skip(1) {
                let Some(parent) = live.get(&ancestor.id()) else {
                    continue;
                };
                if parent.kind == Kind::Card {
                    if let Some(scope) = parent.scope.get() {
                        nearest = nearest.or(Some(scope));
                        small |= scope.small;
                    }
                    if entry.kind == Kind::Footer {
                        facts.get_mut(&parent.id).unwrap().footer = true;
                    }
                }
                if parent.kind == Kind::Header {
                    let f = facts.get_mut(&parent.id).unwrap();
                    f.action |= entry.kind == Kind::Action;
                    f.description |= entry.kind == Kind::Description;
                }
            }
            let f = facts.get_mut(&id).unwrap();
            f.spacing = if entry.kind == Kind::Card {
                entry.scope.get().map_or(0.0, |s| s.spacing)
            } else {
                nearest.map_or(0.0, |s| s.spacing)
            };
            f.small = small;
            if entry.kind == Kind::Image
                && let Some(parent) = ctx.tree.node(id)?.parent()
                && live.get(&parent.id()).is_some_and(|e| e.kind == Kind::Card)
            {
                let mut children = parent.child_ids();
                let first = children.next() == Some(id);
                let last = parent.child_ids().last() == Some(id);
                let image = facts.get_mut(&id).unwrap();
                image.image_first = first;
                image.image_last = last;
                if first {
                    facts.get_mut(&parent.id()).unwrap().leading_image = true;
                }
            }
        }
        self.prepared.set(Some(key));
        // Publish outside the membership borrow. Private layout sources can invalidate the scene,
        // but no component/model callback is retained in this window index.
        for (id, fact) in facts {
            live[&id].facts.set_if_changed(fact);
        }
        Ok(())
    }
}
fn retire(registry: &Weak<Registry>, entry: &Weak<Entry>) {
    if let Some(entry) = entry.upgrade()
        && entry.alive.replace(false)
        && let Some(registry) = registry.upgrade()
    {
        registry.entries.borrow_mut().remove(&entry.id);
        registry.changed();
    }
}
struct Retirement {
    registry: Weak<Registry>,
    entry: Weak<Entry>,
}
impl Drop for Retirement {
    fn drop(&mut self) {
        retire(&self.registry, &self.entry)
    }
}
pub(super) struct Part {
    registry: Weak<Registry>,
    entry: Rc<Entry>,
    window: LayoutTreeScope,
    pub bindings: Bindings,
}
impl Drop for Part {
    fn drop(&mut self) {
        retire(&self.registry, &Rc::downgrade(&self.entry));
    }
}
impl Part {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        kind: Kind,
    ) -> gfx_ui::errors::Result<Self> {
        let id = root.id();
        let redraw = Rc::downgrade(&root.get_base().get_redraw_signal());
        let registry = ctx.window_shared(|| Registry::new(redraw));
        let entry = Rc::new(Entry {
            id,
            kind,
            alive: Cell::new(true),
            scope: Cell::new(None),
            facts: StateCell::new(Structure::default()),
        });
        let shared = registry.upgrade().expect("window owns structural index");
        shared
            .entries
            .borrow_mut()
            .insert(id, Rc::downgrade(&entry));
        shared.changed();
        let part = Self {
            registry,
            entry,
            window: ctx.tree.scope().clone(),
            bindings: Bindings::default(),
        };
        let retirement = Retirement {
            registry: part.registry.clone(),
            entry: Rc::downgrade(&part.entry),
        };
        ctx.on_unmount(id, move |_| {
            drop(retirement);
            Ok(())
        })?;
        part.bindings.attach(ctx, id)?;
        Ok(part)
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.window == *ctx.tree.scope(),
            "Card part belongs to another window"
        );
        anyhow::ensure!(
            self.entry.alive.get() && ctx.tree.has_node(self.entry.id),
            "Card part has retired"
        );
        Ok(())
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.validate(ctx)?;
        self.registry
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Card window has retired"))?
            .refresh(ctx)
    }
    pub fn kind(&self) -> Kind {
        self.entry.kind
    }
    pub fn facts(&self) -> StateCell<Structure> {
        self.entry.facts.clone()
    }
    pub fn bind_scope(&self, theme: &Theme, props: CardProps<'_>) {
        let size = props
            .size_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.size));
        let style = theme.style.clone();
        let spacing = props.spacing;
        let scope = self
            .bindings
            .cell([size.dependency(), style.dependency()], move || {
                let small = size.get_val() == CardSize::Sm;
                Scope {
                    spacing: spacing.unwrap_or_else(|| style.get_val().card_spacing(small)),
                    small,
                }
            });
        let entry = Rc::downgrade(&self.entry);
        let registry = self.registry.clone();
        self.bindings.watch(scope.as_state(), move |scope| {
            if let Some(entry) = entry.upgrade().filter(|e| e.alive.get())
                && entry.scope.replace(Some(scope)) != Some(scope)
                && let Some(registry) = registry.upgrade()
            {
                registry.changed();
            }
        });
    }
}
