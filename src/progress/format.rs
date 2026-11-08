//! Root-owned format preparation. Null never validates unused locale/options.
use super::{NumberFormatOptions, NumberLocale, NumberStyle, ProgressFormatter, ProgressReading};
use crate::number_format::NumberFormatter;
use std::cell::RefCell;
pub(super) enum Formatter {
    Native {
        locale: NumberLocale,
        options: NumberFormatOptions,
        default_percent: bool,
        prepared: RefCell<Option<Box<NumberFormatter>>>,
    },
    Custom(ProgressFormatter),
}
impl Formatter {
    pub fn new(
        locale: NumberLocale,
        options: Option<NumberFormatOptions>,
        custom: Option<ProgressFormatter>,
    ) -> Self {
        custom.map_or_else(
            || Self::Native {
                locale,
                default_percent: options.is_none(),
                options: options.unwrap_or_else(|| NumberFormatOptions {
                    style: NumberStyle::Percent,
                    ..Default::default()
                }),
                prepared: RefCell::new(None),
            },
            Self::Custom,
        )
    }
    pub fn prepare(&self, value: Option<f64>) -> anyhow::Result<()> {
        if value.is_some()
            && let Self::Native {
                locale,
                options,
                prepared,
                ..
            } = self
            && prepared.borrow().is_none()
        {
            *prepared.borrow_mut() = Some(Box::new(NumberFormatter::new(locale, options)?));
        }
        Ok(())
    }
    pub fn format(&self, reading: ProgressReading) -> anyhow::Result<String> {
        let Some(value) = reading.value else {
            return Ok(String::new());
        };
        self.prepare(Some(value))?;
        Ok(match self {
            Self::Native {
                prepared,
                default_percent,
                ..
            } => prepared
                .borrow()
                .as_ref()
                .expect("non-null format was prepared")
                .format(if *default_percent {
                    value / 100.
                } else {
                    value
                }),
            Self::Custom(formatter) => formatter(reading),
        })
    }
}
