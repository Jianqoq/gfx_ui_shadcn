//! Pinned Floating UI text-session matcher shared by menus, Select and Combobox.
use gfx_ui::input::{Key, ModifiersState, NamedKey};
use std::time::{Duration, Instant};

pub(crate) fn character(key: &Key, modifiers: ModifiersState, typing: bool) -> Option<char> {
    if modifiers.intersects(ModifiersState::CONTROL | ModifiersState::ALT | ModifiersState::SUPER) {
        return None;
    }
    match key {
        Key::Character(text) if text.encode_utf16().count() == 1 => {
            let c = text.chars().next()?;
            (c != ' ' || typing).then_some(c)
        }
        Key::Named(NamedKey::Space) if typing => Some(' '),
        _ => None,
    }
}

#[derive(Default)]
pub(crate) struct Typeahead {
    buffer: String,
    deadline: Option<Instant>,
    previous: Option<usize>,
    matched: Option<usize>,
    snapshot: Option<(bool, Option<usize>)>,
}
impl Typeahead {
    pub fn active_at(&self, now: Instant) -> bool {
        !self.buffer.is_empty() && self.deadline.is_some_and(|end| now < end)
    }

    pub fn sync(&mut self, open: bool, selected: Option<usize>) {
        let snapshot = (open, selected);
        if self.snapshot != Some(snapshot) {
            self.snapshot = Some(snapshot);
            // The pinned hook resets on opening and on open-list selection changes. Closed
            // single-value typeahead must retain its buffer across its own value commits.
            if open || selected.is_none() {
                self.buffer.clear();
                self.deadline = None;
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
        self.find_in(
            labels,
            key,
            selected,
            now,
            Duration::from_millis(750),
            |(text, disabled)| (!disabled).then_some(text.as_str()),
        )
    }

    // Keep source indices stable when a consumer excludes an item. Menus can read
    // live layout visibility without allocating a second, filtered list of labels.
    pub fn find_in<T>(
        &mut self,
        labels: &[T],
        key: char,
        selected: Option<usize>,
        now: Instant,
        timeout: Duration,
        label: impl Fn(&T) -> Option<&str>,
    ) -> Option<usize> {
        if !self.active_at(now) {
            self.buffer.clear();
            self.previous = selected;
        } else if self.buffer.len() == key.len_utf8()
            && self.buffer.starts_with(key)
            && labels.iter().filter_map(&label).all(|text| {
                let mut chars = text.chars().flat_map(char::to_lowercase);
                chars.next().is_none_or(|first| Some(first) != chars.next())
            })
        {
            self.buffer.clear();
            self.previous = self.matched;
        }
        self.buffer.push(key);
        self.deadline = Some(now + timeout);
        let start = self.previous.map_or(0, |n| n + 1);
        let needle = self.buffer.to_lowercase();
        let found = (0..labels.len())
            .map(|i| (start + i) % labels.len())
            .find(|i| {
                label(&labels[*i]).is_some_and(|text| {
                    if text.is_ascii() {
                        text.get(..needle.len())
                            .is_some_and(|s| s.eq_ignore_ascii_case(&needle))
                    } else {
                        text.to_lowercase().starts_with(&needle)
                    }
                })
            });
        if let Some(index) = found {
            self.matched = Some(index)
        } else if key != ' ' {
            self.buffer.clear()
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching_keeps_source_positions_and_ignores_unavailable_double_letters() {
        let now = Instant::now();
        let labels = [("Été", true), ("Aaron", false), ("École", true)];
        let mut session = Typeahead::default();
        let mut search = |key, from| {
            session.find_in(
                &labels,
                key,
                from,
                now,
                Duration::from_millis(500),
                |(s, visible)| visible.then_some(*s),
            )
        };
        assert_eq!(search('é', None), Some(0));
        assert_eq!(search('é', Some(0)), Some(2));
        assert_eq!(search('C', Some(2)), Some(2));
    }

    #[test]
    fn only_an_unexpired_session_takes_space_from_the_control() {
        let start = Instant::now();
        let mut session = Typeahead::default();
        let labels = [("Show grid".to_string(), false)];
        assert!(!session.active_at(start));
        assert_eq!(session.find(&labels, 's', None, start), Some(0));
        assert!(session.active_at(start + Duration::from_millis(749)));
        assert!(!session.active_at(start + Duration::from_millis(750)));
        assert_eq!(
            session.find(&labels, 'x', None, start + Duration::from_secs(1)),
            None
        );
        assert!(!session.active_at(start + Duration::from_secs(1)));
    }
}
