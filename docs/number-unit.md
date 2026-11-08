# Unit formatting

Progress accepts NumberStyle::Unit, unit and NumberUnitDisplay (Short, Narrow, Long).
The unit identifier is one of the 45 sanctioned simple identifiers or exactly one pair
joined by -per-. Identifiers are case-sensitive. A supplied invalid identifier is rejected
even when another style would not use it; Unit style requires a unit. Null readings defer
preparation and validation. A rejected reconfiguration retains the accepted owner and source.

The numeric core still rounds once from the original shortest ECMAScript decimal. Unit
formatting uses decimal digit defaults (0–3 fractional digits), applies authored precision,
and selects a plural using the visible rounded digits. A unit named percent does not scale
the value. Units are presentation only: no measurement conversion occurs. Progress and custom
Value renderers retain the original reading and stable part identities.

Every resolved CLDR 49 locale (657) supplies all 45 simple units in three widths. Five sanctioned
precomposed compounds are preferred when present. Other sanctioned pairs combine the numerator's
plural pattern with the denominator's perUnitPattern, or the generic per pattern plus its singular
derived case. German accusative is derived from the official grammatical feature data.
No unit names or locale exceptions are handwritten into the native formatter.

A pattern may deliberately omit the number, including its sign (for example Arabic singular).
NaN and infinity select other. The numeric and unit layers do not parse localized output into
a raw value. Owners prepare six patterns and plural rules once; updates reuse them.

## Shared precision fix

The independent unit matrix exposed a pre-existing limit in ICU's Decimal-to-PluralOperands
conversion: it keeps only the first 18 fractional places. A tiny nonzero number could therefore
select zero, and long visible zeros could change grammar. Failed-first regressions reproduce
both defects. The shared adapter now preserves the complete visible lengths, trailing-zero
semantics and low 18 integer/fraction digits plus a magnitude sentinel. Every comparison and
modulo in the pinned CLDR cardinal rules is preserved. The table generator checks that full
rule-set invariant before accepting regenerated data. This fixes the conversion root cause
for currency names and units; ICU remains an official exact-version dependency, with its
public unstable raw-operands interface enabled.

The cardinal rules now use a separate 4,657-byte official blob, shared by currency names and
units. The currency blob contains six currency markers and no duplicate plural marker.
Decimal and percent formatting load neither blob. tools/check_plural_data.py and
tools/check_currency_data.py reproduce both assets with the unchanged ICU4X datagen.

## Independent sources and open gates

The unit table generator and the test oracle independently read hash-verified raw CLDR.
The test oracle uses Python Decimal and raw plural rules; it never reads native tables or
native output. The unchanged pinned Base UI helper runs inside Chrome for a second comparison.
84900 expected values cover 3396 locale/option combinations, all sanctioned units and widths,
compound forms, signs, precision, special values and validation.

Browser differences remain explicit rather than changing expected strings to fit an
implementation. Alternate notation, explicit locale matching, remaining browser/data differences,
platform accessibility and raster/DPR gates still prevent a full Progress/Intl parity claim.
This feature does not increase the count of fully verified registry components.

Sources: [ECMA-402 sanctioned identifiers](https://tc39.es/ecma402/2026/#sec-issanctionedsingleunitidentifier),
[CLDR units and compound grammar](https://unicode.org/reports/tr35/tr35-general.html#Unit_Elements).

## Validation checkpoint

The workspace passes 1,277 Release tests in 123 suites (five pre-existing opt-in ignores),
including the source-install consumer which actually compiles and runs. Formatting, strict
all-target workspace Release Clippy, document tests and 34 evidence-tool tests pass.
All 84,900 independent unit expectations and 91,908 existing currency expectations pass.
The browser unit matrix still contains 3,224 differences against CLDR 49; those remain open,
and are separate from the older 899 standard and 8,362 currency differences.

Four fresh Nova/Vega light/dark native windows exercise eight unit configurations in four states.
The comparison covers 384 part boxes, 256 Value/aria text fields, raw input bits, retained owners,
and 384 exact solid-color samples; maximum box delta is zero. Native evidence is recorded in
[screenshots/progress-unit-native.json](screenshots/progress-unit-native.json).

Generated Rust spells invisible format controls as explicit Unicode escapes. Failed-first
literal regressions ensure both auditable source and exact CLDR text roundtrips, including
non-Latin names, direction controls, quotes and backslashes. Formatting characters are preserved.

## Alternate notation follow-up

The later [notation checkpoint](number-notation.md) adds scientific, engineering and compact formats
to the same numeric core. Earlier checkpoint limits and counts above remain historical; explicit
localeMatcher and the documented complete-browser, platform-AT and raster/DPR gates remain open.
