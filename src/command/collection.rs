//! Reproduce cmdk's committed list order with Taffy order values on retained native parts.
use super::model::{Config, Kind, Model, Part, normalized};
use super::score::ScoringQuery;
use gfx_ui::{build::BuildContext, ids::ElementId};
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Stamp {
    topology: u64,
    revision: u64,
    query: u64,
    value: u64,
    filtering: bool,
    pending_mount: bool,
}
impl Stamp {
    fn read(model: &Model, ctx: &BuildContext, c: &Config) -> Self {
        Self {
            topology: ctx.tree.structure_generation(),
            revision: model.0.revision.get(),
            query: c.state.search.revision(),
            value: c.state.value.revision(),
            filtering: c.state.should_filter.get_val(),
            pending_mount: model.0.initializing.get() && ctx.has_pending_widget_mutations(),
        }
    }
    fn same_collection(self, other: Self) -> bool {
        self.topology == other.topology
            && self.revision == other.revision
            && self.query == other.query
            && self.filtering == other.filtering
    }
}

type Rows = HashMap<ElementId, Vec<Rc<Part>>>;

#[derive(Default)]
pub(super) struct Collection {
    query: String,
    pub list: Option<Rc<Part>>,
    pub ordered: Rows,
    pub visible_items: Vec<Rc<Part>>,
    pub positions: HashMap<ElementId, usize>,
    pub values: HashMap<String, Vec<Rc<Part>>>,
    pub shortcuts: HashMap<ElementId, Vec<Rc<Part>>>,
    groups: HashMap<ElementId, ElementId>,
}
impl Collection {
    pub fn group(&self, id: ElementId) -> Option<ElementId> {
        self.groups.get(&id).copied()
    }
    pub fn first_item_heading(&self, id: ElementId) -> Option<ElementId> {
        let group = self.group(id)?;
        let rows = self.ordered.get(&group)?;
        if rows.first()?.id != id {
            return None;
        }
        let list = self.list.as_ref()?;
        self.ordered
            .get(&list.id)?
            .iter()
            .find_map(|p| match p.kind {
                Kind::Group { heading, .. } if p.id == group => heading,
                _ => None,
            })
    }
}

#[derive(Clone, Copy, Default)]
struct Location {
    list: Option<ElementId>,
    group: Option<ElementId>,
    item: Option<ElementId>,
}

#[derive(Default)]
struct Authored {
    input: Option<ElementId>,
    list: Option<Rc<Part>>,
    rows: Rows,
    groups: HashMap<ElementId, ElementId>,
    shortcuts: HashMap<ElementId, Vec<Rc<Part>>>,
    items: Vec<Rc<Part>>,
}
impl Authored {
    fn read(ctx: &BuildContext, m: &Model) -> anyhow::Result<Self> {
        let parts = m.0.parts.borrow();
        let mut found = Self::default();
        let mut stack = vec![(m.0.id, Location::default())];
        while let Some((id, mut location)) = stack.pop() {
            if let Some(p) = parts.get(&id) {
                match &p.kind {
                    Kind::Input if found.input.is_none() => found.input = Some(id),
                    Kind::List { .. } if found.list.is_none() => {
                        found.list = Some(p.clone());
                        location.list = Some(id);
                    }
                    Kind::Shortcut => {
                        if let Some(item) = location.item {
                            found.shortcuts.entry(item).or_default().push(p.clone());
                        }
                    }
                    Kind::List { .. } | Kind::Input => {}
                    kind => {
                        if let Some(list) = location.list
                            && location.item.is_none()
                        {
                            found
                                .rows
                                .entry(location.group.unwrap_or(list))
                                .or_default()
                                .push(p.clone());
                            if let Some(group) = location.group {
                                found.groups.insert(id, group);
                            }
                            if matches!(kind, Kind::Group { .. }) {
                                location.group = Some(id);
                            }
                            if matches!(kind, Kind::Item(_)) {
                                location.item = Some(id);
                                found.items.push(p.clone());
                            }
                        }
                    }
                }
            }
            stack.extend(
                ctx.tree
                    .children(id)?
                    .into_iter()
                    .rev()
                    .map(|child| (child, location)),
            );
        }
        Ok(found)
    }
}

struct Filtered {
    ranks: HashMap<ElementId, f64>,
    shown: HashSet<ElementId>,
    sorted: bool,
}
impl Filtered {
    fn read(c: &Config, tree: &Authored, query: &str, sorted: bool) -> Self {
        let mut ranks = HashMap::new();
        let mut shown = HashSet::new();
        let mut group_forced = HashMap::new();
        let mut group_matches = HashSet::new();
        let mut tracked = 0;
        let scoring = ScoringQuery::new(query);
        for part in tree.rows.values().flatten() {
            if let Kind::Group { force_mount, .. } = &part.kind {
                group_forced.insert(part.id, force_mount.get_val());
            }
        }
        for part in &tree.items {
            if let Kind::Item(item) = &part.kind {
                let group = tree.groups.get(&part.id);
                let force = item
                    .force_mount
                    .as_ref()
                    .map(|s| s.get_val())
                    .unwrap_or_else(|| {
                        group.is_some_and(|group| group_forced.get(group) == Some(&true))
                    });
                let rank = if !sorted {
                    1.
                } else if item.value.is_empty() {
                    0.
                } else if let Some(filter) = &c.filter {
                    filter(&item.value, query, &item.keywords)
                } else {
                    scoring.score(&item.value, &item.keywords)
                };
                let rank = if rank.is_nan() { 0. } else { rank };
                ranks.insert(part.id, rank);
                if rank > 0. || force {
                    shown.insert(part.id);
                }
                if rank > 0. && !force {
                    tracked += 1;
                    if let Some(&group) = group {
                        group_matches.insert(group);
                    }
                }
            }
        }
        for part in tree.rows.values().flatten() {
            let visible = match &part.kind {
                Kind::Empty => tracked == 0,
                Kind::Separator(always) => query.is_empty() || always.get_val(),
                Kind::Group { force_mount, .. } => {
                    !sorted || force_mount.get_val() || group_matches.contains(&part.id)
                }
                _ => continue,
            };
            if visible {
                shown.insert(part.id);
            }
        }
        Self {
            ranks,
            shown,
            sorted,
        }
    }
    fn enabled(part: &Part) -> bool {
        part.item().is_some_and(|i| !i.disabled.get_val())
    }
    fn order(&self, authored: &[Rc<Part>], previous: Option<&Vec<Rc<Part>>>) -> Vec<Rc<Part>> {
        let mounted = |p: &Part| self.shown.contains(&p.id) || matches!(p.kind, Kind::Group { .. });
        let authored_by_id: HashMap<_, _> = authored.iter().map(|p| (p.id, p)).collect();
        let mut order: Vec<_> = previous
            .into_iter()
            .flatten()
            .filter_map(|p| authored_by_id.get(&p.id).map(|p| (*p).clone()))
            .collect();
        if self.sorted && !order.is_empty() {
            self.sort_items(&mut order);
        }
        order.retain(|p| mounted(p));
        let retained: HashSet<_> = order.iter().map(|p| p.id).collect();
        let mut runs = HashMap::<_, Vec<_>>::new();
        let mut anchor = None;
        // A newly visible item inserts before its next retained authored sibling.
        // Queue runs by that anchor so a large initial result set inserts in linear time.
        for p in authored.iter().rev() {
            if retained.contains(&p.id) {
                anchor = Some(p.id);
            } else if mounted(p) {
                runs.entry(anchor).or_default().push(p.clone());
            }
        }
        let mut merged = Vec::with_capacity(authored.len());
        for p in order {
            if let Some(run) = runs.remove(&Some(p.id)) {
                merged.extend(run.into_iter().rev());
            }
            merged.push(p);
        }
        if let Some(tail) = runs.remove(&None) {
            merged.extend(tail.into_iter().rev());
        }
        if self.sorted && previous.is_none() {
            self.sort_items(&mut merged);
        }
        merged
    }
    fn sort_items(&self, order: &mut Vec<Rc<Part>>) {
        let mut items = Vec::new();
        order.retain(|p| {
            if Self::enabled(p) {
                items.push(p.clone());
                false
            } else {
                true
            }
        });
        items.sort_by(|a, b| {
            let rank = |id| self.ranks.get(&id).copied().unwrap_or_default();
            rank(b.id)
                .partial_cmp(&rank(a.id))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        order.extend(items);
    }
    fn commit(&self, tree: Authored, previous: &Collection, query: String) -> Collection {
        let mut next = Collection {
            query,
            list: tree.list,
            groups: tree.groups,
            ..Default::default()
        };
        for (id, authored) in &tree.rows {
            let sorted = self.order(authored, previous.ordered.get(id));
            for p in authored {
                let visible = self.shown.contains(&p.id);
                if !visible {
                    p.selected.set_if_changed(false);
                }
                p.visible.set_if_changed(visible);
                p.has_shortcut
                    .set_if_changed(tree.shortcuts.contains_key(&p.id));
            }
            for (rank, p) in sorted.iter().enumerate() {
                p.order
                    .set_if_changed(i32::try_from(rank).unwrap_or(i32::MAX));
            }
            next.ordered.insert(*id, sorted);
        }
        next.shortcuts = tree.shortcuts;
        if let Some(list) = &next.list {
            let mut stack: Vec<_> = next
                .ordered
                .get(&list.id)
                .into_iter()
                .flatten()
                .rev()
                .cloned()
                .collect();
            while let Some(p) = stack.pop() {
                if !p.visible.get_val() {
                    continue;
                }
                if let Some(item) = p.item() {
                    next.values
                        .entry(item.value.clone())
                        .or_default()
                        .push(p.clone());
                    next.positions.insert(p.id, next.visible_items.len());
                    next.visible_items.push(p);
                } else if let Some(group) = next.ordered.get(&p.id) {
                    stack.extend(group.iter().rev().cloned());
                }
            }
        }
        next
    }
}

impl Model {
    pub(super) fn reconcile(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        // An application filter or selection callback can synchronously change the inputs.
        // Commit only the result for the current stamp and settle again before another key.
        for _ in 0..64 {
            let c = self.config()?;
            let previous = self.0.prepared.get();
            let stamp = Stamp::read(self, ctx, &c);
            if previous == Some(stamp) {
                return Ok(());
            }
            let mut search_changed = false;
            let previously_active = self.active_id();
            if previous.is_none_or(|previous| !previous.same_collection(stamp)) {
                let query = c.state.search.get_ref().clone();
                search_changed = query != self.0.collection.borrow().query;
                let authored = Authored::read(ctx, self)?;
                let input = authored.input;
                let view =
                    Filtered::read(&c, &authored, &query, stamp.filtering && !query.is_empty());
                if Stamp::read(self, ctx, &c) != stamp {
                    continue;
                }
                let next = view.commit(authored, &self.0.collection.borrow(), query);
                self.0.list.set_if_changed(next.list.as_ref().map(|p| p.id));
                self.0.input.set(input);
                self.0.collection.replace(next);
            }
            self.0.prepared.set(Some(stamp));
            let external = previous.is_none_or(|previous| previous.value != stamp.value);
            let value = if external {
                normalized(&c.state.value)
            } else {
                self.0.value.get_ref().clone()
            };
            if external && *self.0.value.get_ref() != value {
                self.0.initializing.set(false);
            }
            self.publish_value(value);
            let removed = previously_active.is_some() && self.active_id().is_none() && !external;
            // Nested factories can commit after their ungrouped siblings. Wait for the safe
            // mutation queue to drain before publishing the first automatic highlight.
            if stamp.pending_mount && self.0.initializing.get() {
                return Ok(());
            }
            if search_changed || removed || self.0.value.get_ref().is_none() {
                let first = self
                    .0
                    .collection
                    .borrow()
                    .visible_items
                    .iter()
                    .find_map(|p| {
                        p.item()
                            .filter(|i| !i.disabled.get_val())
                            .map(|i| i.value.clone())
                    });
                if first.is_some() {
                    self.0.initializing.set(false);
                }
                self.request_value(first, true)?;
            }
        }
        anyhow::bail!("Command callbacks did not settle the collection")
    }
}
