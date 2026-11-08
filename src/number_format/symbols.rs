//! Official ICU formats numbers; complete immutable CLDR data fills the gaps in its
//! intentionally small compiled dataset. Language lookup never infers support from deduplication.
use super::data::{DIGITS, LOCALE_POLICIES, POLICIES, ROOT_SYMBOLS, SYMBOL_OVERRIDES};
use icu_decimal::provider::{
    DecimalDigitsV1, DecimalSymbolStrsBuilder, DecimalSymbols, DecimalSymbolsV1, GroupingSizes,
};
use icu_locale_core::DataLocale;
use icu_locale_fallback::LocaleFallbacker;
use icu_provider::prelude::*;

pub(super) enum RootSymbols {
    Alias(&'static str),
    Explicit(Symbols),
}
#[derive(Clone, Copy)]
pub(super) struct Symbols {
    pub decimal: &'static str,
    pub group: &'static str,
    pub plus: &'static str,
    pub minus: &'static str,
}
#[derive(Clone, Copy)]
pub(super) struct Policy {
    pub system: &'static str,
    pub symbols: Symbols,
    pub grouping: GroupingSizes,
}
pub(super) struct SymbolOverrides {
    pub decimal: Option<&'static str>,
    pub group: Option<&'static str>,
    pub plus: Option<&'static str>,
    pub minus: Option<&'static str>,
}
impl SymbolOverrides {
    fn apply(&self, symbols: &mut Symbols) {
        if let Some(value) = self.decimal {
            symbols.decimal = value;
        }
        if let Some(value) = self.group {
            symbols.group = value;
        }
        if let Some(value) = self.plus {
            symbols.plus = value;
        }
        if let Some(value) = self.minus {
            symbols.minus = value;
        }
    }
}
pub(super) struct SymbolsProvider;

impl DataProvider<DecimalDigitsV1> for SymbolsProvider {
    fn load(&self, request: DataRequest) -> Result<DataResponse<DecimalDigitsV1>, DataError> {
        let index = DIGITS
            .binary_search_by_key(&request.id.marker_attributes.as_str(), |(name, _)| name)
            .map_err(|_| {
                DataErrorKind::IdentifierNotFound.with_req(DecimalDigitsV1::INFO, request)
            })?;
        Ok(DataResponse {
            metadata: Default::default(),
            payload: DataPayload::from_static_ref(&DIGITS[index].1),
        })
    }
}

fn find_locale(locale: &DataLocale) -> Option<(Policy, Policy)> {
    LOCALE_POLICIES
        .binary_search_by_key(&locale.to_string().as_str(), |(name, _, _)| name)
        .ok()
        .map(|index| {
            let (_, default, latin) = LOCALE_POLICIES[index];
            (POLICIES[default], POLICIES[latin])
        })
}
fn locale_policy(request: DataRequest) -> Result<(Policy, Policy), DataError> {
    if let Some(policy) = find_locale(request.id.locale) {
        return Ok(policy);
    }
    let fallbacker = LocaleFallbacker::new().for_config(Default::default());
    let mut fallback = fallbacker.fallback_for(*request.id.locale);
    while !fallback.get().is_unknown() {
        if let Some(policy) = find_locale(fallback.get()) {
            return Ok(policy);
        }
        fallback.step();
    }
    Err(DataErrorKind::IdentifierNotFound.with_req(DecimalSymbolsV1::INFO, request))
}

impl DataProvider<DecimalSymbolsV1> for SymbolsProvider {
    fn load(&self, request: DataRequest) -> Result<DataResponse<DecimalSymbolsV1>, DataError> {
        self.with_separators(request, None)
    }
}
impl SymbolsProvider {
    pub(super) fn with_separators(
        &self,
        request: DataRequest,
        overrides: Option<(Option<&'static str>, Option<&'static str>)>,
    ) -> Result<DataResponse<DecimalSymbolsV1>, DataError> {
        let (default, latin) = locale_policy(request)?;
        let requested = request.id.marker_attributes.as_str();
        let policy = if requested.is_empty() || requested == default.system {
            default
        } else if requested == "latn" {
            latin
        } else {
            let mut system = requested;
            let mut symbols = loop {
                let index = ROOT_SYMBOLS
                    .binary_search_by_key(&system, |(name, _)| name)
                    .map_err(|_| {
                        DataErrorKind::IdentifierNotFound.with_req(DecimalSymbolsV1::INFO, request)
                    })?;
                match &ROOT_SYMBOLS[index].1 {
                    RootSymbols::Alias("latn") => break latin.symbols,
                    RootSymbols::Alias(target) => system = target,
                    RootSymbols::Explicit(symbols) => break *symbols,
                }
            };
            let fallbacker = LocaleFallbacker::new().for_config(Default::default());
            let mut fallback = fallbacker.fallback_for(*request.id.locale);
            let mut overrides = Vec::new();
            while !fallback.get().is_unknown() {
                let key = format!("{}/{requested}", fallback.get());
                if let Ok(index) =
                    SYMBOL_OVERRIDES.binary_search_by_key(&key.as_str(), |(name, _)| name)
                {
                    overrides.push(&SYMBOL_OVERRIDES[index].1);
                }
                fallback.step();
            }
            for overlay in overrides.into_iter().rev() {
                overlay.apply(&mut symbols);
            }
            Policy { symbols, ..default }
        };
        let system = if requested.is_empty() {
            policy.system
        } else {
            requested
        };
        let mut grouping = policy.grouping;
        if let Some((primary, secondary)) = super::grouping::sizes(request.id.locale, system) {
            grouping.primary = primary;
            grouping.secondary = secondary;
        }
        let symbols = policy.symbols;
        let strings = DecimalSymbolStrsBuilder {
            decimal_separator: overrides
                .and_then(|value| value.0)
                .unwrap_or(symbols.decimal)
                .into(),
            grouping_separator: overrides
                .and_then(|value| value.1)
                .unwrap_or(symbols.group)
                .into(),
            plus_sign_prefix: symbols.plus.into(),
            plus_sign_suffix: "".into(),
            minus_sign_prefix: symbols.minus.into(),
            minus_sign_suffix: "".into(),
            numsys: system.into(),
        }
        .build();
        Ok(DataResponse {
            metadata: Default::default(),
            payload: DataPayload::from_owned(DecimalSymbols {
                strings,
                grouping_sizes: grouping,
            }),
        })
    }
}
