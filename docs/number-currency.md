# Standard currency formatting

This checkpoint adds NumberStyle::Currency and the typed currency display/sign options to the
shared formatter used by Progress. Progress remains in_progress, the full component registry
remains 5/64 verified, and App dependency adoption stays on HOLD.

## Public semantics

NumberFormatOptions::currency accepts three ASCII letters, case-insensitively. Currency style
requires a code. Well-formed unrecognized codes remain usable and display their code; malformed
codes fail even when another style makes the supplied currency otherwise unused. Null readings
defer preparation and validation, preserving the established owner/error-recovery contract.

NumberCurrencyDisplay selects Symbol, NarrowSymbol, Code or Name. NumberCurrencySign selects
Standard or Accounting. Names follow the displayed rounded decimal's CLDR plural category,
including its visible fractional zeros. NaN/infinity use the other form. Accounting affects
symbol/code patterns; the name form uses the ordinary localized sign.

Currency standard fraction digits supply the precision defaults. Explicit maximum fraction
digits can lower the implicit minimum; explicit minimum digits can raise the implicit maximum.
Significant digits and rounding priorities retain their existing semantics. Cash-rounding
metadata is not an implicit cash-transaction policy. Raw values, Progress fill/status, Value
callbacks and owner lifetimes stay independent of the formatted string.

## Implementation invariants and root causes

The numeric core rounds exactly once. ICU's CurrencyFormatter applies currency precision again
even to an already-rounded Decimal, so using that formatter after an explicit precision policy
would silently discard user-authored digits. The native currency layer instead composes the
public official pattern, symbol, name, fraction and plural data around the existing rounded
Decimal. The initial failed-first regressions cover missing currency decoration and preservation
of significant precision.

Official ICU sparse currency exports omit symbol entries equal to their own code. Applying an
unconditional parent-locale fallback to such an omission can select a different parent symbol.
A failed-first German XXX regression reproduces this. Complete resolved CLDR presence/identity
rules now stop that fallback. The generated bitmaps cover 657 locales and 307 codes, deduplicated
into 342 policies using 41,040 bytes. This is full data coverage, with no sample/currency-name
branches in production.

Currency-specific decimal/group separators override only explicitly supplied fields on the
accepted numeric symbols. They must preserve the selected numbering system and the unmodified
group separator when only a decimal separator is supplied. Converting a default numbering-system
request into an explicit one previously missed sparse default-only ICU currency data. The
Portuguese escudo regression documents that root cause; a Cape Verde/Arabic-digit case checks
that single-field overrides retain the selected group's symbol.

Currency data is prepared per formatter owner; a thread-local shared official blob avoids
repeated decoding during owner preparation. Value updates reuse payloads and plural rules.
The ordinary decimal/percent branch does not load the currency blob.

## Provenance and scope

Official ICU4X datagen 2.4.0 with its unstable feature generates six currency markers plus a
separate shared cardinal plural asset for full locales from CLDR 49.0.0, ICU export release-79.1rc and Unicode 18.0.0.
The exact receipt is upstream/cldr/currency-data.json. Production uses the unmodified pinned
icu_experimental 0.7.0 / ICU 2.4.0 crates; no dependency fork is introduced. Unicode licensing is
already retained with the bundled CLDR data.

tools/check_currency_data.py reproduces the blob with the official tool.
tools/generate_currency_tables.py reproduces the full identity/override rules from the
hash-verified official cldr-numbers-full archive. tools/generate_cldr_currency.py independently
evaluates currency digits, rounding, patterns and plural grammar using Python Decimal plus the
raw CLDR archive. It never reads production Rust tables or native formatter output.

The unchanged official browser helper records 2,484 option/locale combinations and 91,908 input
expectations. Browser output and the independent standard/CLDR expectations are both retained.
The browser's numeric/data differences are not corrected with sample-specific production logic.
Unit formatting is implemented in the successor [unit checkpoint](number-unit.md). Alternate
notation, explicit locale matcher and full browser/data/raster/AT fidelity remain open source gates. This checkpoint is not a complete Intl or Progress claim.

## Pattern-specific grouping and source installation

Symbol/code currency patterns can group differently from decimal/name patterns. A failed-first
Malayalam code-format regression reproduces the mismatch; complete currency grouping tables now
cover every resolved locale/system pair. Currency names keep decimal grouping. Expanding the
independent matrix to Malayalam, Marathi, Gujarati digits and Telugu digits exposed a shared
numeric-layer issue: alternate digit systems inherited the default system's grouping. A second
failed-first Telugu decimal regression led to complete shared decimal grouping data. Both tables
contain 1,435 locale/system rows generated from the unmodified CLDR archive. This fixes the shared
root cause for ordinary decimals and currency names instead of compensating only in currency UI.

tools/generate_number_grouping.py reproduces the decimal grouping data; the currency-table generator
reproduces currency grouping together with identity/separator rules. All 91,908 independent
expectations pass. The corresponding browser matrix retains 8,362 numeric/data differences; the
older standard-options matrix's 899 differences remain separately documented. These counts refer
to different matrices and do not establish a complete browser-fidelity result.

The real source-copy consumer also exposed includes hidden inside thread_local macro tokens.
An AST-only macro visitor missed those resources even though direct includes were handled.
The installer now traverses nested token groups, relocates literal includes according to the
emitted file's depth, collects their assets, preserves string literals and rejects paths outside
the bundled assets before mutation. Focused failed-first macro regressions and a real compiled
consumer cover this root-cause fix; no macro-name or file-specific workaround is used.

## Final candidate validation

The final unchanged renderer e4463f6d394f98db6dd366fdf0285e6641169287 / Tileink
3691b054d103f4e7f2e57ea114cb92a2a50f7733 pair passes 1,266 Release tests in 122
library/integration suites, with five original ignores. The independent source-copy consumer
compiles with strict warnings and runs successfully. Formatting, strict workspace/all-target
Release Clippy, zero doc-test cases and 29 evidence-tool tests pass. All table/oracle checks
reproduce their checked-in bytes, including the official currency blob.

Four final-source native/browser profiles retain 384 boxes, 256 text fields and 384 solid
samples exactly, with no layout offset. The large-value state includes a currency pattern
whose grouping differs from ordinary decimal grouping. Source, capture, executable and
verification-log hashes are retained in screenshots/progress-currency-native.json. This does
not establish complete glyph/raster, style/paint, browser numeric/data or platform-AT parity.
Progress remains in_progress and the full registry remains five of 64 verified.

![Actual native currency formats](screenshots/native-progress-currency-nova-light-large.png)

![Official browser currency formats](screenshots/browser-progress-currency-nova-light-large.png)

## Concurrent TextField repair

The separately reported controlled TextField submit reentrancy defect is owned by the App integration repair branch and is not fixed in this currency candidate.
This branch does not change Editor::submit or its renderer pin. The integration owner will
provide the exact verified repair revision; Progress adoption remains HOLD.

## Alternate notation follow-up

The later [notation checkpoint](number-notation.md) adds scientific, engineering and compact formats
to the same numeric core. Earlier checkpoint limits and counts above remain historical; explicit
localeMatcher and the documented complete-browser, platform-AT and raster/DPR gates remain open.
