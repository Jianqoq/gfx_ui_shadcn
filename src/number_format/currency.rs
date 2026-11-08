//! Official currency data decorates the already-rounded number: it never owns precision.
//! ICU's CurrencyFormatter rounds again to currency defaults, which would discard explicit digits.
use super::{
    NumberCurrencyDisplay as Display, NumberCurrencySign, NumberFormatOptions, NumberStyle,
};
use fixed_decimal::Sign;
use icu_experimental::dimension::{
    currency::CurrencyType,
    provider::currency::{
        essentials::CurrencyEssentialsV1,
        extended::CurrencyExtendedDataV1,
        fractions::CurrencyFractionsV1,
        no_currency::CurrencyPatternsNoCurrencyV1,
        patterns::CurrencyPatternsDataV1,
        symbols::{CurrencySymbol, CurrencySymbolsV1},
    },
};
use icu_locale_core::DataLocale;
use icu_plurals::{PluralOperands, PluralRules};
use icu_provider::prelude::*;
use writeable::Writeable;

mod data;
mod locale_data;
use data::{provider, uses_code};
#[derive(Clone, Copy)]
pub(super) struct Spec {
    code: CurrencyType,
    display: Display,
    accounting: bool,
}
impl Spec {
    pub fn resolve(options: &NumberFormatOptions) -> anyhow::Result<Option<Self>> {
        let code = options
            .currency
            .as_deref()
            .map(|code| {
                anyhow::ensure!(
                    code.len() == 3 && code.bytes().all(|c| c.is_ascii_alphabetic()),
                    "Invalid currency"
                );
                Ok(CurrencyType::try_from_str(&code.to_ascii_uppercase())?)
            })
            .transpose()?;
        if options.style != NumberStyle::Currency {
            return Ok(None);
        }
        Ok(Some(Self {
            code: code.ok_or_else(|| anyhow::anyhow!("Currency style requires currency"))?,
            display: options.currency_display,
            accounting: options.currency_sign == NumberCurrencySign::Accounting,
        }))
    }
    pub fn grouping(&self, locale: &DataLocale, system: &str) -> Option<(u8, u8)> {
        data::grouping(self, locale, system)
    }
    pub fn separators(
        &self,
        locale: &DataLocale,
    ) -> Option<(Option<&'static str>, Option<&'static str>)> {
        data::separators(self, locale)
    }
}
#[derive(Debug)]
enum Presentation {
    Symbol {
        patterns: DataPayload<CurrencyEssentialsV1>,
        symbol: CurrencySymbol<'static>,
    },
    Hidden(DataPayload<CurrencyPatternsNoCurrencyV1>),
    Name {
        names: Option<DataPayload<CurrencyExtendedDataV1>>,
        patterns: DataPayload<CurrencyPatternsDataV1>,
        rules: PluralRules,
        code: String,
    },
}
#[derive(Debug)]
pub(super) struct Currency {
    presentation: Presentation,
    accounting: bool,
    pub digits: u8,
}
impl Currency {
    pub fn new(spec: Spec, locale: &DataLocale, system: &str) -> Result<Self, DataError> {
        let data = provider();
        let provider = data.as_ref().as_deserializing();
        let fractions: DataResponse<CurrencyFractionsV1> = provider.load(Default::default())?;
        let digits = fractions.payload.get().resolve(spec.code).digits;
        let system_request = DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                DataMarkerAttributes::from_str_or_panic(system),
                locale,
            ),
            ..Default::default()
        };
        let default_request = DataRequest {
            id: DataIdentifierBorrowed::for_locale(locale),
            ..Default::default()
        };
        let presentation = if spec.display == Display::Name {
            let names: Option<DataResponse<CurrencyExtendedDataV1>> =
                if uses_code(locale, spec.code, spec.display) {
                    None
                } else {
                    provider
                        .load(DataRequest {
                            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                                DataMarkerAttributes::from_str_or_panic(
                                    spec.code.iso_code().as_str(),
                                ),
                                locale,
                            ),
                            ..Default::default()
                        })
                        .allow_identifier_not_found()?
                };
            let patterns: DataResponse<CurrencyPatternsDataV1> = provider.load(default_request)?;
            Presentation::Name {
                names: names.map(|response| response.payload),
                patterns: patterns.payload,
                rules: super::plurals::cardinal(locale)?,
                code: spec.code.iso_code().as_str().to_owned(),
            }
        } else {
            let symbol =
                if spec.display == Display::Code || uses_code(locale, spec.code, spec.display) {
                    CurrencySymbol::new(spec.code.iso_code().as_str(), true, true)
                } else {
                    let width = if spec.display == Display::NarrowSymbol {
                        CurrencySymbolsV1::NARROW
                    } else {
                        CurrencySymbolsV1::SHORT
                    };
                    let response: Option<DataResponse<CurrencySymbolsV1>> = provider
                        .load(DataRequest {
                            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                                CurrencySymbolsV1::make_attributes(
                                    spec.code,
                                    width,
                                    &mut Default::default(),
                                ),
                                locale,
                            ),
                            ..Default::default()
                        })
                        .allow_identifier_not_found()?;
                    response.map_or_else(
                        || CurrencySymbol::new(spec.code.iso_code().as_str(), true, true),
                        |response| {
                            let symbol = response.payload.get();
                            CurrencySymbol::new(
                                symbol.as_str(),
                                symbol.starts_with_letter(),
                                symbol.ends_with_letter(),
                            )
                        },
                    )
                };
            if symbol.as_str().is_empty() {
                let response: DataResponse<CurrencyPatternsNoCurrencyV1> =
                    provider.load(system_request).or_else(|error| {
                        if error.kind == DataErrorKind::IdentifierNotFound {
                            provider.load(default_request)
                        } else {
                            Err(error)
                        }
                    })?;
                Presentation::Hidden(response.payload)
            } else {
                let response: DataResponse<CurrencyEssentialsV1> =
                    provider.load(system_request).or_else(|error| {
                        if error.kind == DataErrorKind::IdentifierNotFound {
                            provider.load(default_request)
                        } else {
                            Err(error)
                        }
                    })?;
                Presentation::Symbol {
                    patterns: response.payload,
                    symbol,
                }
            }
        };
        Ok(Self {
            presentation,
            accounting: spec.accounting,
            digits,
        })
    }
    pub fn needs_operands(&self) -> bool {
        matches!(self.presentation, Presentation::Name { .. })
    }
    pub fn symbol(&self) -> Option<&CurrencySymbol<'static>> {
        match &self.presentation {
            Presentation::Symbol { symbol, .. } => Some(symbol),
            _ => None,
        }
    }
    pub fn format(
        &self,
        number: &str,
        operands: Option<PluralOperands>,
        sign: Sign,
        signs: &super::percent::Prepared,
    ) -> String {
        let (pattern, currency, outer_sign) = match &self.presentation {
            Presentation::Symbol { patterns, symbol } => {
                let patterns = patterns.get();
                let (start, end) = (symbol.starts_with_letter(), symbol.ends_with_letter());
                let negative = if sign == Sign::Negative {
                    if self.accounting {
                        patterns.get_negative_accounting(start, end)
                    } else {
                        patterns.get_negative(start, end)
                    }
                } else {
                    None
                };
                let positive = if self.accounting {
                    patterns.get_positive_accounting(start, end)
                } else {
                    patterns.get_positive(start, end)
                };
                (
                    negative.unwrap_or(positive),
                    symbol.as_str(),
                    if negative.is_some() { Sign::None } else { sign },
                )
            }
            Presentation::Hidden(patterns) => {
                let patterns = patterns.get();
                let negative = if sign == Sign::Negative {
                    if self.accounting {
                        patterns.get_negative_accounting()
                    } else {
                        patterns.get_negative()
                    }
                } else {
                    None
                };
                let positive = if self.accounting {
                    patterns.get_positive_accounting()
                } else {
                    patterns.get_positive()
                };
                (
                    negative.unwrap_or(positive),
                    "",
                    if negative.is_some() { Sign::None } else { sign },
                )
            }
            Presentation::Name {
                names,
                patterns,
                rules,
                code,
            } => {
                // The visible rounded decimal retains trailing zeros for CLDR plural operands.
                // NaN and infinities select "other", not the plural category of a fake zero.
                // The sign belongs to the numeric slot even when the localized name precedes it.
                let pattern = operands.map_or_else(
                    || patterns.get().elements.get_default().1,
                    |operands| patterns.get().get(operands, rules),
                );
                let name = names.as_ref().map_or(code.as_str(), |names| {
                    operands.map_or_else(
                        || names.get().elements.get_default().1,
                        |operands| names.get().get(operands, rules),
                    )
                });
                return pattern
                    .interpolate((signs.decorate(number, sign), name))
                    .write_to_string()
                    .into_owned();
            }
        };
        signs.decorate(
            &pattern.interpolate((number, currency)).write_to_string(),
            outer_sign,
        )
    }
}
