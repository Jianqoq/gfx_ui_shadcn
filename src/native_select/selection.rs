//! HTML option selectedness belongs to identity, not the serialized value.
#[cfg(test)]
mod tests;
#[derive(Clone, Debug)]
pub(super) struct OptionData<K> {
    pub key: K,
    pub value: String,
    pub text: String,
    pub label: Option<String>,
    pub grouped: bool,
    pub group_disabled: bool,
    pub disabled: bool,
    pub hidden: bool,
    pub selected: bool,
    pub default_selected: bool,
    pub dirty: bool,
}
impl<K> OptionData<K> {
    pub fn disabled(&self) -> bool {
        self.disabled || self.group_disabled
    }
    pub fn display(&self) -> String {
        let label = normalize(self.label.as_deref().unwrap_or_default());
        if label.is_empty() {
            self.text.clone()
        } else {
            label
        }
    }
}
#[derive(Clone, Debug)]
pub(super) struct Selection<K> {
    pub options: Vec<OptionData<K>>,
    pub multiple: bool,
}
impl<K: Clone + PartialEq> Selection<K> {
    pub fn new(multiple: bool) -> Self {
        Self {
            options: Vec::new(),
            multiple,
        }
    }
    pub fn index(&self) -> Option<usize> {
        self.options.iter().position(|o| o.selected)
    }
    pub fn value(&self) -> &str {
        self.index().map_or("", |i| self.options[i].value.as_str())
    }
    pub fn values(&self) -> Vec<String> {
        self.options
            .iter()
            .filter(|o| o.selected)
            .map(|o| o.value.clone())
            .collect()
    }
    fn select_only(&mut self, index: Option<usize>, dirty: bool) {
        for (i, o) in self.options.iter_mut().enumerate() {
            o.selected = Some(i) == index;
            if dirty && o.selected {
                o.dirty = true;
            }
        }
    }
    pub fn reset_if_unselected(&mut self) {
        if !self.multiple && self.index().is_none() {
            let next = self.options.iter().position(|o| !o.disabled());
            self.select_only(next, false);
        }
    }
    pub fn insert(&mut self, index: usize, option: OptionData<K>) {
        let selected = option.selected;
        self.options.insert(index, option);
        if selected && !self.multiple {
            self.select_only(Some(index), false);
        }
        self.reset_if_unselected();
    }
    pub fn remove(&mut self, index: usize) {
        self.options.remove(index);
        self.reset_if_unselected();
    }
    pub fn set_index(&mut self, index: Option<usize>) {
        self.select_only(index.filter(|&i| i < self.options.len()), true);
    }
    /// The DOM value setter selects only the first matching option, including multiple mode.
    pub fn set_value(&mut self, value: &str) {
        let index = self.options.iter().position(|o| o.value == value);
        self.set_index(index);
    }
    pub fn set_selected(&mut self, index: usize, selected: bool) {
        let o = &mut self.options[index];
        // Blink treats an equal selected-property assignment as a no-op, including dirtiness.
        if o.selected == selected {
            return;
        }
        let before = o.selected;
        o.selected = selected;
        if selected && !self.multiple {
            self.select_only(Some(index), false);
        }
        self.reset_if_unselected();
        // Native fallback can immediately select this same option again. Dirtiness follows
        // final selectedness, not that temporary intermediate state (Blink binding setter).
        if self.options[index].selected != before {
            self.options[index].dirty = true;
        }
    }
    pub fn set_default(&mut self, index: usize, selected: bool) {
        let o = &mut self.options[index];
        // An unchanged selected attribute does not rerun its selectedness side effect.
        if o.default_selected == selected {
            return;
        }
        o.default_selected = selected;
        if !o.dirty {
            o.selected = selected;
            if selected && !self.multiple {
                self.select_only(Some(index), false);
            }
            self.reset_if_unselected();
        }
    }
    /// React applies its property after native children connect. Its unknown-value fallback
    /// checks the option's own disabled flag; native reset correctly checks the whole group.
    pub fn apply_property(&mut self, values: &[String], set_defaults: bool) {
        if self.multiple {
            for o in &mut self.options {
                o.selected = values.contains(&o.value);
                if set_defaults && o.selected {
                    o.default_selected = true;
                }
            }
        } else {
            let found = values
                .first()
                .and_then(|value| self.options.iter().position(|o| &o.value == value));
            let index = found.or_else(|| self.options.iter().position(|o| !o.disabled));
            self.select_only(index, false);
            if set_defaults && let Some(index) = found {
                self.options[index].default_selected = true;
            }
        }
    }
    /// Apply the initial connected option collection as one HTML construction. Temporary
    /// auto-selection from an earlier asynchronous child batch is not a selected property.
    pub fn initialize(&mut self) {
        for o in &mut self.options {
            if !o.dirty {
                o.selected = o.default_selected;
            }
        }
        if !self.multiple {
            let last = self.options.iter().rposition(|o| o.selected);
            self.select_only(last, false);
            self.reset_if_unselected();
        }
    }
    pub fn reset(&mut self) {
        for o in &mut self.options {
            o.selected = o.default_selected;
            o.dirty = false;
        }
        if !self.multiple {
            let last = self.options.iter().rposition(|o| o.selected);
            self.select_only(last, false);
            self.reset_if_unselected();
        }
    }
    pub fn set_multiple(&mut self, multiple: bool) {
        if self.multiple == multiple {
            return;
        }
        self.multiple = multiple;
        if !multiple {
            self.select_only(self.index(), false);
            self.reset_if_unselected();
        }
    }
    pub fn value_missing(&self, required: bool) -> bool {
        required
            && self.index().is_none_or(|i| {
                !self.multiple
                    && i == 0
                    && !self.options[i].grouped
                    && self.options[i].value.is_empty()
            })
    }
    pub fn entries(&self, name: Option<&str>, disabled: bool) -> Vec<(String, String)> {
        name.filter(|name| !disabled && !name.is_empty())
            .map_or_else(Vec::new, |name| {
                self.options
                    .iter()
                    .filter(|o| o.selected && !o.disabled())
                    .map(|o| (name.to_owned(), o.value.clone()))
                    .collect()
            })
    }
}
/// HTML's ASCII whitespace excludes vertical tab; Rust's is_ascii_whitespace includes it.
pub(super) fn normalize(text: &str) -> String {
    text.split(['\t', '\n', '\r', '\u{000c}', ' '])
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
