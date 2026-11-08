//! Root-owned format preparation. Null never constructs Intl or validates an unused locale.
use super::{NumberLocale, ProgressFormatter, ProgressReading};
use crate::number_format::DefaultPercentFormatter;
use std::cell::RefCell;

pub(super) enum Formatter {
    Native {
        locale: NumberLocale,
        prepared: RefCell<Option<Box<DefaultPercentFormatter>>>,
    },
    Custom(ProgressFormatter),
}
impl Formatter {
    pub fn new(locale: NumberLocale, custom: Option<ProgressFormatter>) -> Self {
        custom.map_or_else(
            || Self::Native {
                locale,
                prepared: RefCell::new(None),
            },
            Self::Custom,
        )
    }
    pub fn prepare(&self, value: Option<f64>) -> anyhow::Result<()> {
        if value.is_some()
            && let Self::Native { locale, prepared } = self
            && prepared.borrow().is_none()
        {
            *prepared.borrow_mut() = Some(Box::new(DefaultPercentFormatter::new(locale)?));
        }
        Ok(())
    }
    pub fn format(&self, reading: ProgressReading) -> anyhow::Result<String> {
        let Some(value) = reading.value else {
            return Ok(String::new());
        };
        self.prepare(Some(value))?;
        Ok(match self {
            Self::Native { prepared, .. } => prepared
                .borrow()
                .as_ref()
                .expect("non-null format was prepared")
                .format(value / 100.),
            Self::Custom(formatter) => formatter(reading),
        })
    }
}
