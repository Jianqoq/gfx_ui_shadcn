//! The browser observes elements, while publishing membership by message ID.
use super::controller::Controller;
use gfx_ui::ids::ElementId;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Intersection {
    Outside,
    Contact,
    Partial,
    Half,
    Full,
}

struct Target {
    key: Option<ElementId>,
    previous: Option<Intersection>,
}

#[derive(Default)]
struct SharedId {
    targets: Vec<Target>,
    visible: bool,
}

#[derive(Default)]
pub(super) struct Observer {
    // Only intersecting elements need an entry. Keep registration order and threshold
    // history separately, only for IDs which overlap during this observer's lifetime.
    pub intersections: HashMap<ElementId, Intersection>,
    shared: HashMap<String, SharedId>,
}

impl Observer {
    pub fn register(&mut self, id: &str, previous: Option<ElementId>, key: ElementId) {
        if previous == Some(key) {
            return;
        }
        let group = if let Some(group) = self.shared.get_mut(id) {
            group
        } else if let Some(old) = previous {
            let last = self
                .intersections
                .get(&old)
                .copied()
                .unwrap_or(Intersection::Outside);
            let group = self.shared.entry(id.to_owned()).or_default();
            group.targets.push(Target {
                key: Some(old),
                previous: Some(last),
            });
            group
        } else {
            return;
        };
        // Even an initially offscreen registration delivers its first entry.
        group.targets.push(Target {
            key: Some(key),
            previous: None,
        });
    }

    pub fn unregister(&mut self, id: &str, key: ElementId, current: bool) {
        let Some(group) = self.shared.get_mut(id) else {
            return;
        };
        if current {
            // Explicit unobserve clears the ID immediately and never promotes a predecessor.
            group.visible = false;
            group.targets.retain(|target| target.key != Some(key));
            if group.targets.is_empty() {
                self.shared.remove(id);
            }
        } else if let Some(target) = group
            .targets
            .iter_mut()
            .find(|target| target.key == Some(key))
        {
            // A superseded element is still observed. Deliver its exit at its original
            // place in the batch, then forget it, even if the native key gets reused.
            target.key = None;
        }
    }

    pub fn commit(&mut self) {
        self.shared.retain(|_, group| {
            group.targets.retain_mut(|target| {
                let now = target
                    .key
                    .and_then(|key| self.intersections.get(&key).copied())
                    .unwrap_or(Intersection::Outside);
                if target.previous != Some(now) {
                    group.visible = now != Intersection::Outside;
                    target.previous = Some(now);
                }
                target.key.is_some()
            });
            !group.targets.is_empty()
        });
    }

    pub fn visible(&self, model: &Controller<ElementId>, id: &str) -> bool {
        if let Some(group) = self.shared.get(id) {
            group.visible
        } else {
            model
                .registered_key(id)
                .is_some_and(|key| self.intersections.contains_key(key))
        }
    }
}
