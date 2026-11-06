//! Scoring used by the pinned cmdk. JavaScript indexes the original and folded strings by UTF-16.
use std::collections::HashMap;

pub type CommandFilter = std::rc::Rc<dyn Fn(&str, &str, &[String]) -> f64>;

pub(super) fn trim(value: &str) -> &str {
    value.trim_matches(|c: char| u16::try_from(u32::from(c)).is_ok_and(space))
}

fn space(c: u16) -> bool {
    matches!(
        c,
        0x09..=0x0d | 0x20 | 0xa0 | 0x1680 | 0x2000..=0x200a | 0x2028 | 0x2029 |
        0x202f | 0x205f | 0x3000 | 0xfeff
    )
}
fn word_space(c: u16) -> bool {
    space(c) || c == u16::from(b'-')
}
fn gap(c: u16) -> bool {
    u8::try_from(c).is_ok_and(|c| b"\\/_+.#\"@[{(&".contains(&c))
}
fn fold(s: &str) -> Vec<u16> {
    s.to_lowercase()
        .encode_utf16()
        .map(|c| if word_space(c) { u16::from(b' ') } else { c })
        .collect()
}

/// Scores a command value and its aliases using the pinned cmdk fuzzy search.
pub fn default_filter(value: &str, search: &str, keywords: &[String]) -> f64 {
    ScoringQuery::new(search).score(value, keywords)
}
pub(super) struct ScoringQuery {
    raw: Vec<u16>,
    folded: Vec<u16>,
}
impl ScoringQuery {
    pub fn new(search: &str) -> Self {
        Self {
            raw: search.encode_utf16().collect(),
            folded: fold(search),
        }
    }
    pub fn score(&self, value: &str, keywords: &[String]) -> f64 {
        let joined;
        let value = if keywords.is_empty() {
            value
        } else {
            joined = format!("{} {}", value, keywords.join(" "));
            &joined
        };
        let raw: Vec<_> = value.encode_utf16().collect();
        let folded = fold(value);
        // Cache only reachable (text, query) pairs. Most query characters never match
        // most candidates. The explicit stack also handles arbitrary pasted query lengths.
        let mut matches = HashMap::<u16, Vec<usize>>::new();
        for (i, c) in folded.iter().copied().enumerate() {
            matches.entry(c).or_default().push(i);
        }
        let mut scores = HashMap::new();
        let mut stack = vec![(0_usize, 0_usize, false)];
        while let Some((start, q, ready)) = stack.pop() {
            if scores.contains_key(&(start, q)) {
                continue;
            }
            if q >= self.raw.len() {
                scores.insert((start, q), if start == raw.len() { 1. } else { 0.99 });
                continue;
            }
            let Some(positions) = matches.get(&self.folded[q]) else {
                scores.insert((start, q), 0.);
                continue;
            };
            let positions = &positions[positions.partition_point(|i| *i < start)..];
            if !ready {
                stack.push((start, q, true));
                for &i in positions {
                    stack.push((i + 1, q + 1, false));
                    if self.transposition_possible(&folded, i, q) {
                        stack.push((i + 1, q + 2, false));
                    }
                }
                continue;
            }
            let mut best = 0.0_f64;
            for &i in positions {
                let mut score = scores[&(i + 1, q + 1)];
                if score > best {
                    let (weight, count) = if i == start {
                        (1., 0)
                    } else if raw.get(i - 1).copied().is_some_and(gap) {
                        (0.8, raw[start..i - 1].iter().filter(|c| gap(**c)).count())
                    } else if raw.get(i - 1).copied().is_some_and(word_space) {
                        (
                            0.9,
                            raw[start..i - 1].iter().filter(|c| word_space(**c)).count(),
                        )
                    } else {
                        (0.17, i - start)
                    };
                    score *= weight;
                    if start > 0 && count > 0 {
                        score *= 0.999_f64.powf(count as f64);
                    }
                    if raw.get(i) != self.raw.get(q) {
                        score *= 0.9999;
                    }
                }
                if self.transposition_possible(&folded, i, q) {
                    let previous = i.checked_sub(1).and_then(|i| folded.get(i));
                    let next = self.folded.get(q + 1);
                    let repeated = next == self.folded.get(q) && previous != next;
                    if repeated || score < 0.1 {
                        score = score.max(scores[&(i + 1, q + 2)] * 0.1);
                    }
                }
                best = best.max(score);
            }
            scores.insert((start, q), best);
        }
        scores[&(0, 0)]
    }
    fn transposition_possible(&self, folded: &[u16], i: usize, q: usize) -> bool {
        let Some(next) = self.folded.get(q + 1).filter(|_| q + 2 <= self.raw.len()) else {
            return false;
        };
        let previous = i.checked_sub(1).and_then(|i| folded.get(i));
        previous == Some(next) || Some(next) == self.folded.get(q)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upstream_scores_fuzzy_words_case_transposition_and_unicode() {
        assert_eq!(default_filter("foo", "foo", &[]), 1.);
        assert_eq!(default_filter("ouch", "uc", &[]), 0.17 * 0.99);
        assert_eq!(default_filter("ouch", "ou", &[]), 0.99);
        assert!(default_filter("ouch", "uo", &[]) > 0.);
        assert!(default_filter("Calendar", "Cal", &[]) > default_filter("Calendar", "cal", &[]));
        assert!(default_filter("new note", "draft", &["draft".into()]) > 0.8);
        assert_eq!(default_filter("a-b", "a b", &[]), 0.9999);
        assert_eq!(default_filter("ferris 🦀", "🥛", &[]), 0.);
        assert!(default_filter("ferris 🦀", "🦀", &[]) > 0.8);
        assert_eq!(trim("\u{feff}\t name \u{a0}"), "name");
    }
}
