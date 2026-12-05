use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Cycle {
    #[default]
    Mixed,
    On,
    Off,
}

impl Cycle {
    // Base retains child selection separately from the live controlled value. Toggling the
    // parent leaves it intact, including disabled values and the caller's original order.
    pub fn parent(
        self,
        all: &[String],
        current: &[String],
        remembered: &[String],
        disabled: impl Fn(&str) -> bool,
    ) -> (Vec<String>, Self) {
        let remembered_keys: HashSet<_> = remembered.iter().map(String::as_str).collect();
        let mut on = Vec::new();
        let mut off = Vec::new();
        for key in all {
            if !disabled(key) {
                on.push(key.clone());
            } else if remembered_keys.contains(key.as_str()) {
                on.push(key.clone());
                off.push(key.clone());
            }
        }
        if remembered.is_empty() || remembered.len() == on.len() {
            return (if current.len() == on.len() { off } else { on }, self);
        }
        match self {
            Self::Mixed => (on, Self::On),
            Self::On => (off, Self::Off),
            Self::Off => (remembered.to_vec(), Self::Mixed),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum ChildEdit {
    WithParent,
    Plain,
}

impl ChildEdit {
    pub fn apply(self, current: &[String], key: &str, next: bool) -> Vec<String> {
        let mut values = current.to_vec();
        if next {
            values.push(key.to_owned());
        } else {
            match self {
                Self::WithParent => {
                    // The parent-aware source uses splice(indexOf(key), 1). A reset or
                    // authored array can leave no matching item; an index of -1 means the last.
                    if let Some(index) = values.iter().position(|value| value == key) {
                        values.remove(index);
                    } else {
                        values.pop();
                    }
                }
                Self::Plain => values.retain(|value| value != key),
            }
        }
        values
    }
}
