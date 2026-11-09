//! Readable text is cached independently from numeric values, geometry and form submission.
use crate::number_format::{NumberFormatOptions, NumberFormatter, NumberLocale};
struct Formatted {
    locale: NumberLocale,
    options: NumberFormatOptions,
    formatter: NumberFormatter,
}
struct Values {
    bits: Vec<u64>,
    thumb_count: usize,
    explicit: bool,
}
#[derive(Default)]
pub(super) struct Reading {
    formatted: Option<Formatted>,
    values: Option<Values>,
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
        format: Option<&NumberFormatOptions>,
        values: &[f64],
        thumb_count: usize,
    ) -> anyhow::Result<()> {
        let explicit = format.is_some();
        // Base formats a two-value range by default. Other cardinalities need explicit options.
        // No rendered input/value means formatNumber returns before validating unused options.
        if thumb_count == 0 || !explicit && values.len() != 2 {
            self.values = None;
            self.publish(Vec::new());
            return Ok(());
        }
        if values.is_empty() {
            self.values = None;
            self.publish(vec![String::new(); thumb_count]);
            return Ok(());
        }
        let default = NumberFormatOptions::default();
        let options = format.unwrap_or(&default);
        let format_changed = self
            .formatted
            .as_ref()
            .is_none_or(|f| f.locale != *locale || f.options != *options);
        let values_changed = self.values.as_ref().is_none_or(|old| {
            old.thumb_count != thumb_count
                || old.explicit != explicit
                || old.bits.len() != values.len()
                || !old
                    .bits
                    .iter()
                    .zip(values)
                    .all(|(old, next)| *old == next.to_bits())
        });
        if !format_changed && !values_changed {
            return Ok(());
        }
        // Prepare before publishing: rejected locale/options preserve the last valid reading.
        let next = if format_changed {
            Some(Formatted {
                locale: locale.clone(),
                options: options.clone(),
                formatter: NumberFormatter::new(locale, options)?,
            })
        } else {
            None
        };
        let formatter = &next.as_ref().or(self.formatted.as_ref()).unwrap().formatter;
        let range = values.len() == 2;
        let text = (0..thumb_count)
            .map(|ordinal| {
                let index = if values.len() > 1 { ordinal } else { 0 };
                let number = values
                    .get(index)
                    .map_or_else(String::new, |v| formatter.format(*v));
                if range {
                    format!(
                        "{number} {} range",
                        if index == 0 { "start" } else { "end" }
                    )
                } else {
                    number
                }
            })
            .collect();
        if let Some(next) = next {
            self.formatted = Some(next);
        }
        self.values = Some(Values {
            bits: values.iter().map(|v| v.to_bits()).collect(),
            thumb_count,
            explicit,
        });
        self.publish(text);
        Ok(())
    }
    fn publish(&mut self, text: Vec<String>) {
        if self.text != text {
            self.text = text;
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
#[cfg(test)]
mod tests;
