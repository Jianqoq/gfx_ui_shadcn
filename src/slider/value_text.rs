//! Readable text has its own cache: changing a locale cannot invalidate geometry or raw values.
use crate::number_format::{DefaultDecimalFormatter, NumberLocale};

#[derive(Default)]
pub(super) struct Reading {
    locale: Option<NumberLocale>,
    formatter: Option<DefaultDecimalFormatter>,
    values: Option<[u64; 2]>,
    text: Vec<String>,
    revision: u64,
}

impl Reading {
    pub fn replace(&mut self, mut next: Self) {
        next.revision = self.revision.wrapping_add(1);
        *self = next;
    }

    pub fn prepare(
        &mut self,
        locale: &NumberLocale,
        values: &[f64],
        thumb_count: usize,
    ) -> anyhow::Result<()> {
        // The official default only formats a two-value range. Scalar/other cardinalities
        // must not validate an unused locale or manufacture spoken text.
        let [first, last] = values else {
            self.clear_text();
            return Ok(());
        };
        if thumb_count == 0 {
            self.clear_text();
            return Ok(());
        }
        let bits = [first.to_bits(), last.to_bits()];
        if self.locale.as_ref() == Some(locale) && self.values == Some(bits) {
            return Ok(());
        }
        let next = if self.locale.as_ref() != Some(locale) {
            Some(DefaultDecimalFormatter::new(locale)?)
        } else {
            None
        };
        let formatter = next.as_ref().or(self.formatter.as_ref()).unwrap();
        let text = vec![
            format!("{} start range", formatter.format(*first)?),
            format!("{} end range", formatter.format(*last)?),
        ];
        if let Some(formatter) = next {
            self.formatter = Some(formatter);
            self.locale = Some(locale.clone());
        }
        self.values = Some(bits);
        if self.text != text {
            self.text = text;
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(())
    }

    fn clear_text(&mut self) {
        self.values = None;
        if !self.text.is_empty() {
            self.text.clear();
            self.revision = self.revision.wrapping_add(1);
        }
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn text(&self, index: usize) -> Option<String> {
        self.text.get(index).cloned()
    }
}
