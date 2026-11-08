# Native default decimal formatting

The shared formatter uses official ICU4X 2.4, fixed_decimal and an immutable Unicode CLDR 49
data provider. It has no browser dependency, ICU fork, process-wide cache of user locale strings
or dependency on the retired component implementation.

Raw control values remain IEEE-754 numbers. The readable result is independent semantic metadata;
it must not replace numeric actions, submitted values, min/max constraints or component geometry.
Prepare a formatter when the language changes and format again only when the value's bits change.

## Source rules and root causes

Base UI's default range description formats two values with Intl's default decimal policy and adds
the exact suffixes " start range" / " end range". A scalar, single-element, empty or longer array
does not use this formatter unless explicit format options require it. Do not validate an unused
locale or manufacture descriptions for those cardinalities.

Use ordered BCP-47 preferences and validate the entire authored list before choosing a supported
language. Only platform locale identifiers may normalize POSIX underscores. Canonicalization and
fallback use official ICU locale algorithms. Match against the official CLDR language index:
English symbols are deduplicated into root data, so a resolved-data "und" response cannot be
used to infer that English is unsupported. Retain Unicode extensions after language negotiation.

Convert the f64 using ECMAScript's shortest decimal spelling, then perform exact decimal
halfExpand rounding to zero through three fraction digits. Preserve negative zero from its bits.
A positive scientific exponent is spelled with "+" by ECMAScript but rejected by the decimal
parser; parse the coefficient and apply its base-ten exponent separately, without binary scaling.

ICU's small compiled dataset includes only 23 digit systems and omits non-default locale symbols.
The provider supplies complete official default/Latin policies for 657 locales, 78 numeric digit
sets, root symbol aliases and 84 sparse language overrides. The default language data is also
required: relying on the small baked dataset silently fell back to root for some valid locales.
Apply child overrides field by field over their parents and preserve the locale's grouping pattern.
Root aliases use the locale's direct Latin policy, rather than English punctuation or a recursive
provider request. This also eliminates the failed-first stack-overflow path caused by asking the
small provider for an omitted redundant Latin identifier.

## Reproducible data and evidence

`tools/generate_number_symbols.py --download` reads fixed official source archives directly,
verifies SHA-256/SHA-512, and freezes only the required data. No archive paths are extracted.
`--check` regenerates Rust data offline and checks the subset hashes and Unicode license.
The official formatter and locale crates remain unchanged.

`reference/capture-number-defaults.mjs` loads the untouched installed Base UI formatNumber helper
in Chrome. It records 2,153 cases / 17,192 values: all 657 CLDR locale identifiers, all browser
numeric systems across 19 representative locales, locale lists, invalid tags, signed zero,
fraction rounding and large finite numbers. The native differential test checks the 13,712
values where that Chrome build actually supports the language. All 435 unsupported-browser
records remain in the artifact; native CLDR can support more languages than that browser.
This capability difference is explicit, not a browser-string equivalence claim for fallback records.

The independent `tools/generate_cldr_number_defaults.py` computes 17,112 expectations from the
original CLDR decimal patterns using Python Decimal. It does not import Rust or its formatter.
Every difference from the Chrome helper must equal this independent official-data result; the
test never adds a locale-specific production workaround to imitate a browser's different data.
At this checkpoint 13,598 shared values match Chrome exactly and 114 have independently proved
CLDR data differences; all 17,112 independent CLDR expectations match the native formatter.

Unicode language subtags can have 5..8 letters, although ICU's Language type stores 2..3.
Validate the remaining syntax of unregistered long primary/transform-language subtags with an
unknown-language placeholder. A long primary is then skipped during lookup; an irrelevant
transform language does not change numeric formatting. Authored tags remain unchanged.
See [Unicode locale grammar](https://www.unicode.org/reports/tr35/#Unicode_language_identifier)
and [ECMA-402 locale validation](https://tc39.es/ecma402/#sec-isstructurallyvalidlanguagetag).


Explicit Intl options (currency, percent, unit, notation, digit/sign/rounding policies), custom
aria-valuetext callbacks and all Number Field integration still need their own implementation and
acceptance. This default decimal seam does not complete the Slider component.

## Progress default percent extension

[Progress locale formatting](progress-locale.md) extends the official ICU/CLDR foundation with
source-default percent patterns and localized nonfinite symbols. The shared finite shortest-decimal
conversion retains the existing decimal formatter's behavior. The percent extension does not
implement the full explicit Intl option bag and does not change the native custom formatter hook.

## Shared explicit standard options

[Standard options](number-options.md) now share exact rounding, grouping, signs and raw CLDR
special-symbol data between native defaults and explicit decimal/percent policies. Integer,
fraction/significant bounds, priority, increments and signed zero retain their standard semantics.
Currency and unit styles and alternate notation now have separate verified checkpoints; complete
Intl integration remains open. Browser differences remain separate from independent correctness.

## Standard currency follow-up

[Currency formatting](number-currency.md) adds official patterns, symbols, names and currency
fraction defaults around the same once-rounded Decimal. It retains full resolved identity and
separator semantics without maintaining an ICU fork. Full Intl and browser fidelity remain open.

## Unit and alternate notation follow-ups

[Units](number-unit.md) and [alternate notation](number-notation.md) add shared exact plural operands,
scientific/engineering exponents and short/long compact patterns. Their independent matrices and
remaining browser differences are recorded separately. These checkpoints do not complete Slider.

## Explicit matching follow-up

The later [locale matching checkpoint](number-matching.md) adds both typed matcher options and
fixes negotiation before data fallback. Its BestFit policy matches the pinned Chromium default;
earlier checkpoint counts and limitations above remain historical. Remaining full-port gates
are recorded in the newer report. App dependency adoption remains a separate HOLD decision.
