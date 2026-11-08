# Alternate number notation

The shared native formatter supports Standard, Scientific, Engineering and Compact notation.
NumberCompactDisplay selects Short or Long compact forms. The options are re-exported from Progress;
the raw IEEE-754 input, min/max, submitted values and native part owners remain independent of text.

## Numeric and locale contract

Choose the notation scale from the original exact shortest Decimal, then apply the existing precision
policy once at that scale. Rounding that promotes a magnitude recomputes the exponent and rounds the
original number again; it never rounds a previously rounded coefficient. Engineering uses floor
division by three, including negative exponents. Signed rounding modes retain the original sign.

Omitted grouping is represented by NumberGrouping::Default: Compact resolves it to Min2, while the
other notations resolve it to Auto. Explicit Auto remains distinct. Compact without authored precision
uses Intl's combined significant/fraction defaults. Scientific and Engineering use decimal fraction
defaults even for currency; Standard keeps the currency's own fraction defaults. Nonfinite values do
not receive a made-up exponent or compact suffix.

All 657 resolved CLDR locale identities and 78 accepted numeric systems use the same official
locale fallback and symbol provider as standard numbers. The immutable notation table compiles
hash-verified CLDR 49 patterns, including exact-positive-one forms, quoted literals, localized
exponent symbols, explicit negative patterns and alphabetic currency spacing. Symbol/Code/Narrow
currency compact patterns use the short family; currency names can use the requested long family.
An active compact currency pattern owns its sign placement; unscaled fallback retains the ordinary
currency/accounting pattern.

Plural operands use the rounded full numeric value and preserve visible fraction digits. Compact
pattern selection additionally receives the compact exponent. Exact word forms can omit the numeric
slot without introducing an orphan sign. The formatter prepares locale data on configuration and
does not load data, recompute indicators or rebuild native controls during a value update.

## Root cause fixed

Currency-name composition previously prepended a negative sign to the whole localized result.
That was incorrect when the authored unit pattern places the name before the number. The signed
numeric slot now enters the localized pattern before composition. A failed-first Myanmar regression
locks down the actual pattern; no locale-specific output substitution is used.

## Independent verification and remaining gates

The frozen official Base UI helper in Chrome records 2,224 configurations and 93,408 values.
A separate Python Decimal implementation reads the original official CLDR archives and computes
expectations independently of Rust and the generated native table. All 93,408 native values match
that independent matrix. The 9,347 differences from that browser remain explicit open fidelity
differences, including data-version differences; they are not reclassified as browser parity.
The existing 91,908 currency and 84,900 unit matrices also remain required.

The static generator and independent oracle are reproducible offline with --check. The notation
receipt binds the source archives, generator, literal writer and generated data hashes. The Python
plural evaluator is shared by the independent currency, unit and notation oracles; its source identity
is recorded so changing it cannot silently bless an older fixture.

Real native/browser Nova and Vega light/dark windows cover eight notation/style combinations in
four retained input states. Their report checks formatted Value callbacks, exact raw bits, native
owner identity, geometry and solid track samples. It does not claim whole-text raster equality.

Explicit localeMatcher, complete Intl behavior, platform AT and full raster/DPR fidelity remain open.
Progress stays in_progress and the complete registry stays at 64 entries with five fully verified.
The App's newer ColorPicker/renderer integration remains isolated; this candidate does not update
App manifests or dependency locks.

## Validation checkpoint

The unchanged renderer e4463f6d394f98db6dd366fdf0285e6641169287 / Tileink
3691b054d103f4e7f2e57ea114cb92a2a50f7733 pair passes 1,287 Release tests in 124 suites,
with five existing opt-in ignores. The source-install consumer compiles and runs. Formatting,
strict workspace/all-target Release Clippy, documentation tests (zero cases) and 40 evidence-tool
tests pass. Static notation generation and the independent notation oracle reproduce their bytes.

Four actual native/browser profiles retain 384 boxes, 256 text fields and 384 exact solid track
samples with zero geometry delta. The final source/executable and independent-input identities
are recorded in [the native proof](screenshots/progress-notation-native.json). Whole-text raster
and browser-data differences remain open.

![Actual native notation](screenshots/native-progress-notation-nova-light-initial.png)

![Pinned official browser notation](screenshots/browser-progress-notation-nova-light-initial.png)

## Explicit matching follow-up

The later [locale matching checkpoint](number-matching.md) adds both typed matcher options and
fixes negotiation before data fallback. Its BestFit policy matches the pinned Chromium default;
earlier checkpoint counts and limitations above remain historical. Remaining full-port gates
are recorded in the newer report. App dependency adoption remains a separate HOLD decision.
