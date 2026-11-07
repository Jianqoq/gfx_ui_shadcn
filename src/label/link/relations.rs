//! One window-local aggregate and observer pair per control, with weak label contributions.
use super::model::Model;
use crate::data;
use gfx_ui::{
    build::{BuildContext, HandlerScope, Widget},
    ids::ElementId,
    layout::LayoutTreeScope,
    semantics::SemanticTargets,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};
#[derive(Default)]
struct Position {
    root: Option<ElementId>,
    path: Vec<usize>,
    present: bool,
}
impl Position {
    fn prepare(
        &mut self,
        ctx: &BuildContext,
        id: ElementId,
        source: &data::Reading,
    ) -> anyhow::Result<()> {
        self.root = None;
        self.path.clear();
        self.present = source.is_mounted(ctx, id);
        if !self.present {
            return Ok(());
        }
        let mut node = ctx.tree.node(id)?;
        while let Some(parent) = node.parent() {
            self.path.push(
                parent
                    .child_ids()
                    .position(|child| child == node.id())
                    .ok_or_else(|| anyhow::anyhow!("Label parent is missing its authored child"))?,
            );
            node = parent;
        }
        self.root = Some(node.id());
        self.path.reverse();
        Ok(())
    }
}
struct Entry {
    id: ElementId,
    model: Weak<Model>,
    position: RefCell<Position>,
}
struct Connection {
    label: Weak<Entry>,
    text_input: bool,
}
#[derive(Default)]
struct Control {
    root: Option<ElementId>,
    labels: Vec<Connection>,
    focus: HandlerScope,
    blur: HandlerScope,
}
struct Index {
    scope: LayoutTreeScope,
    entries: RefCell<HashMap<ElementId, Weak<Entry>>>,
    controls: RefCell<HashMap<ElementId, Control>>,
    revision: Cell<u64>,
    prepared: Cell<Option<(u64, u64, u64)>>,
    source: data::Reading,
}
impl Index {
    fn changed(&self) {
        self.revision.set(self.revision.get().wrapping_add(1));
    }
    fn prepare(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.scope == *ctx.tree.scope(),
            "Label relationships belong to another window"
        );
        let key = (
            ctx.tree.structure_generation(),
            self.revision.get(),
            self.source.presence_revision(),
        );
        if self.prepared.get() == Some(key) {
            return Ok(());
        }
        for entry in self.entries.borrow().values().filter_map(Weak::upgrade) {
            entry
                .position
                .borrow_mut()
                .prepare(ctx, entry.id, &self.source)?;
        }
        for (&id, control) in self.controls.borrow_mut().iter_mut() {
            control.root = if self.source.is_mounted(ctx, id) {
                ctx.tree.node(id)?.ancestors().last().map(|node| node.id())
            } else {
                None
            };
            control
                .labels
                .retain(|connection| connection.label.strong_count() != 0);
            control.labels.sort_by(|a, b| {
                // No callbacks run while sorting; the just-pruned weak entries are still live.
                let a = a.label.upgrade().unwrap();
                let b = b.label.upgrade().unwrap();
                a.position.borrow().path.cmp(&b.position.borrow().path)
            });
        }
        self.prepared.set(Some(key));
        Ok(())
    }
    fn labels(&self, id: ElementId) -> Vec<ElementId> {
        let controls = self.controls.borrow();
        let Some(control) = controls.get(&id).filter(|control| control.root.is_some()) else {
            return Vec::new();
        };
        control
            .labels
            .iter()
            .filter_map(|connection| {
                let entry = connection.label.upgrade()?;
                let model = entry.model.upgrade()?;
                let position = entry.position.borrow();
                (model.active.get_val()
                    && model.target.get_val() == Some(id)
                    && position.present
                    && position.root == control.root)
                    .then_some(entry.id)
            })
            .collect()
    }
    fn models(&self, id: ElementId) -> Vec<(Rc<Model>, bool)> {
        self.controls
            .borrow()
            .get(&id)
            .map_or_else(Vec::new, |control| {
                control
                    .labels
                    .iter()
                    .filter_map(|connection| {
                        Some((
                            connection.label.upgrade()?.model.upgrade()?,
                            connection.text_input,
                        ))
                    })
                    .collect()
            })
    }
    fn remove_control(&self, id: ElementId) {
        // Release the registry borrow before publishing focus or association state.
        let models = self.models(id);
        self.controls.borrow_mut().remove(&id);
        self.changed();
        for (model, _) in models {
            model.remove_control(id);
        }
    }
    fn retire(&self, entry: &Rc<Entry>) {
        let retired = Rc::downgrade(entry);
        let mut entries = self.entries.borrow_mut();
        if entries
            .get(&entry.id)
            .is_some_and(|current| current.ptr_eq(&retired))
        {
            entries.remove(&entry.id);
        }
        drop(entries);
        for control in self.controls.borrow_mut().values_mut() {
            control
                .labels
                .retain(|connection| !connection.label.ptr_eq(&retired));
        }
        // Keep empty controls until their own retirement: their observer pair still exists.
        // Recreating that slot after each label removal would stack duplicate native callbacks.
        self.changed();
    }
}
pub(super) struct Relation {
    entry: Rc<Entry>,
    index: Weak<Index>,
}
impl Relation {
    pub(super) fn new(ctx: &mut BuildContext, root: &impl Widget, model: &Rc<Model>) -> Self {
        let source = data::Reading::new(ctx, Rc::downgrade(&root.get_base().get_redraw_signal()));
        let scope = ctx.tree.scope().clone();
        let index = ctx.window_shared(|| Index {
            scope,
            entries: RefCell::default(),
            controls: RefCell::default(),
            revision: Cell::new(0),
            prepared: Cell::new(None),
            source,
        });
        let entry = Rc::new(Entry {
            id: root.id(),
            model: Rc::downgrade(model),
            position: RefCell::default(),
        });
        let shared = index
            .upgrade()
            .expect("window owns native label relationships");
        shared
            .entries
            .borrow_mut()
            .insert(root.id(), Rc::downgrade(&entry));
        shared.changed();
        Self { entry, index }
    }
    pub(super) fn connect(
        &self,
        ctx: &mut BuildContext,
        id: ElementId,
        text_input: bool,
    ) -> gfx_ui::errors::Result<SemanticTargets> {
        let index = self
            .index
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Label relationships have retired"))?;
        if !index.controls.borrow().contains_key(&id) {
            let index = self.index.clone();
            ctx.on_unmount(id, move |_| {
                if let Some(index) = index.upgrade() {
                    index.remove_control(id);
                }
                Ok(())
            })?;
        }
        let entry = Rc::downgrade(&self.entry);
        {
            let mut controls = index.controls.borrow_mut();
            let control = controls.entry(id).or_default();
            if let Some(connection) = control
                .labels
                .iter_mut()
                .find(|connection| connection.label.ptr_eq(&entry))
            {
                connection.text_input = text_input;
            } else {
                control.labels.push(Connection {
                    label: entry,
                    text_input,
                });
                index.changed();
            }
            // Observing focus must not make a passive authored root focusable. Scope markers
            // avoid duplicate callbacks and recover when the control retires its own event group.
            if !control.focus.is_alive() {
                let index = self.index.clone();
                control.focus = ctx.observe_focused(id, move |event| {
                    if let Some(index) = index.upgrade() {
                        for (model, text_input) in index.models(id) {
                            model.focused(id, event.event.focus_visible, text_input);
                        }
                    }
                    Ok(())
                })?;
            }
            if !control.blur.is_alive() {
                let index = self.index.clone();
                control.blur = ctx.observe_blurred(id, move |_| {
                    if let Some(index) = index.upgrade() {
                        for (model, _) in index.models(id) {
                            model.blurred(id);
                        }
                    }
                    Ok(())
                })?;
            }
        }
        let index = self.index.clone();
        Ok(SemanticTargets::computed(move || {
            index
                .upgrade()
                .map_or_else(Vec::new, |index| index.labels(id))
        }))
    }
    pub(super) fn prepare(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.index
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Label relationships have retired"))?
            .prepare(ctx)
    }
}
impl Drop for Relation {
    fn drop(&mut self) {
        if let Some(index) = self.index.upgrade() {
            index.retire(&self.entry);
        }
    }
}
