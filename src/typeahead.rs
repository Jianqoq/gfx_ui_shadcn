//! Pinned Floating UI text-session matcher shared by Select and Combobox.
use std::time::{Duration, Instant};
#[derive(Default)]
pub(crate) struct Typeahead {
    pub buffer: String,
    pub last: Option<Instant>,
    previous: Option<usize>,
    matched: Option<usize>,
    snapshot: Option<(bool, Option<usize>)>,
}
impl Typeahead {
    pub fn sync(&mut self, open: bool, selected: Option<usize>) {
        let snapshot = (open, selected);
        if self.snapshot != Some(snapshot) {
            self.snapshot = Some(snapshot);
            // The pinned hook resets on opening and on open-list selection changes. Closed
            // single-value typeahead must retain its buffer across its own value commits.
            if open || selected.is_none() {
                self.buffer.clear();
                self.last = None;
                self.matched = None;
            }
        }
    }
    pub fn find(
        &mut self,
        labels: &[(String, bool)],
        key: char,
        selected: Option<usize>,
        now: Instant,
    ) -> Option<usize> {
        if self
            .last
            .is_some_and(|last| now.duration_since(last) >= Duration::from_millis(750))
        {
            self.buffer.clear()
        }
        let new = self.buffer.is_empty();
        if new {
            self.previous = selected;
        }
        let rapid = labels
            .iter()
            .filter(|(label, disabled)| !*disabled && !label.is_empty())
            .all(|(text, _)| {
                let lower = text.to_lowercase();
                let mut chars = lower.chars();
                chars.next() != chars.next()
            });
        if rapid && self.buffer == key.to_string() {
            self.buffer.clear();
            self.previous = self.matched;
        }
        self.buffer.push(key);
        self.last = Some(now);
        let start = if new { selected } else { self.previous }.map_or(0, |n| n + 1);
        let needle = self.buffer.to_lowercase();
        let found = (0..labels.len())
            .map(|i| (start + i) % labels.len())
            .find(|i| !labels[*i].1 && labels[*i].0.to_lowercase().starts_with(&needle));
        if let Some(index) = found {
            self.matched = Some(index)
        } else if key != ' ' {
            self.buffer.clear()
        }
        found
    }
}
