# Progress standard numeric format options

Progress remains in_progress. This checkpoint implements the explicit standard decimal/percent
branch and its digit, grouping, sign, numbering-system and rounding policies. Currency, units,
alternate notation and explicit locale-matcher policy remain separate source requirements.

## Public API and lifetime

ProgressProps::format accepts Option<NumberFormatOptions>. None selects the official default
percent branch using value / 100. Some(Default::default()) selects decimal formatting of the raw
value. Some options with NumberStyle::Percent scales that raw value once inside the formatter.
The raw f64, fill percentage, status and existing parts remain independent of formatted text.

Integer digits accept 1..=21, fraction digits 0..=100, and significant digits 1..=21. Typed policies
cover the four grouping modes, five sign modes, nine rounding modes, both precision priorities
and stripping fractional zeroes from integral results. Allowed increments follow ECMA-402.
Only an active precision branch validates its digit bounds: an unused fraction bound remains
unused when Auto selects significant digits.

Numbering-system options are structurally validated. An exact available option overrides the
locale extension; an unknown well-formed option retains an accepted extension. The existing
NumberLocale negotiation supplies the locale. Defaults, explicit standard options and independent
control descriptions share one prepared native engine with the existing official ICU/CLDR data.

Null skips format preparation. Used invalid options fail before replacing accepted names, domains
or subscriptions. A later null or valid reconfiguration recovers an owner that encountered a
dynamic format error. Explicit aria text still requires valid formatting; custom aria callbacks
receive its result and the raw reading. The native custom formatter extension owns its policy and
does not prepare unused native options, consistently with its existing locale precedence.

## Structure and root causes

options.rs owns the typed declarations, precision.rs resolves digit bounds and exact rounding,
format.rs formats prepared values, and percent.rs supplies shared signs, special symbols and
percent affixes. Both old default wrappers delegate to this path. No browser runtime or additional
production dependency is introduced. Configuration prepares once per owner; value updates reuse it.

The first unmodified explicit-format regression displayed 13% for raw 12.5 and an empty format
object. It now displays 12.5. A separate independent input-capture error used String(-0), losing
its sign; the mathematical input record now preserves negative zero and a regression checks it.

Real windows exposed another root cause: invalid negative/NaN/infinite percentage assignments
were converted to Auto, erasing an accepted width. CSS rejects an invalid assignment while
retaining the accepted declaration. Indicator defaults now retain that declaration; null removes
it. Two failed-first regressions and the actual negative-value frame cover this behavior. The
state contains declarations, with no measured geometry or layout cache and no Taffy modification.
The existing finite f64-to-f32 representability boundary stays separate.

## Independent evidence and remaining gates

The unchanged official helper records 1,934 option/locale combinations and 87,030 inputs.
A separate Python Decimal implementation reads the hash-verified raw CLDR archives and evaluates
the standard precision rules. Native results match all independent expectations, including
constructor failures, unused bounds, negative zero, nonfinite values, carry, extreme magnitudes,
all allowed increments and numbering-system fallback.

The browser differs in 899 retained cases. Examples include CLDR data-version differences in
Somali NaN, Arabic-system percent spacing and signs, plus step-rounding results for extreme or
near-half inputs. The independent expectations and browser outputs are both retained; production
has no locale-name or sample-value corrections. Browser numeric/data fidelity is an open gate,
not an exact-browser claim. The actual ICU step path is a research lead rather than a proven
version-specific root cause.

Four actual native/browser profiles cover eight explicit configurations and four retained states:
initial, negative, null and rounded carry. They match 384 boxes, 256 text fields and 384 solid
samples exactly. These checks do not establish glyph, fallback/shaping, DPR/raster or platform-AT
equivalence. The complete Progress and 64-component port are not promoted; five components remain
verified, and App adoption remains on HOLD.

Sources: [frozen helper](screenshots/progress-options-browser-inputs/formatNumber.mjs),
[ECMA-402 2026 digit resolution](https://tc39.es/ecma402/2026/#sec-setnumberformatdigitoptions),
[CSSOM property assignment](https://drafts.csswg.org/cssom/#dom-cssstyledeclaration-setproperty).

![Actual native formats](screenshots/native-progress-options-nova-light-initial.png)

![Pinned official browser formats](screenshots/browser-progress-options-nova-light-initial.png)

## Final candidate validation

The unchanged Git renderer e4463f6d394f98db6dd366fdf0285e6641169287 and Tileink
3691b054d103f4e7f2e57ea114cb92a2a50f7733 build this candidate without path overrides.
The workspace passes 1,254 Release tests in 121 library/integration suites, with five original
ignores, its compiled/running source-copy consumer, formatting, strict workspace/all-target
Release Clippy, zero doc-test cases and 23 evidence-tool tests. Both data checks reproduce their
checked-in outputs. The final-source native windows retain all 384 boxes, 256 text fields and
384 solid samples exactly. Source, executable and capture hashes are in
screenshots/progress-options-native.json. These results do not close the documented remaining gates.

## Currency follow-up

Standard currency style is now implemented in the [currency checkpoint](number-currency.md).
It reuses the exact numeric core and preserves explicit precision, full CLDR identity rules and
numbering-system-safe separator overrides. Units, alternate notation, explicit locale matcher
and the documented complete-browser/paint/AT/raster gates remain open.

## Alternate notation follow-up

The later [notation checkpoint](number-notation.md) adds scientific, engineering and compact formats
to the same numeric core. Earlier checkpoint limits and counts above remain historical; explicit
localeMatcher and the documented complete-browser, platform-AT and raster/DPR gates remain open.

## Explicit matching follow-up

The later [locale matching checkpoint](number-matching.md) adds both typed matcher options and
fixes negotiation before data fallback. Its BestFit policy matches the pinned Chromium default;
earlier checkpoint counts and limitations above remain historical. Remaining full-port gates
are recorded in the newer report. App dependency adoption remains a separate HOLD decision.
