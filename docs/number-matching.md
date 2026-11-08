# Explicit locale matching

NumberFormatOptions exposes NumberLocaleMatcher::Lookup and BestFit (the default), re-exported
through Progress. Both use the current native prefix policy, which matches the pinned Chromium
156 default. ECMA-402 leaves BestFit implementation-defined. The reference runner independently
records that the target browser uses Prefix by default and changes behavior when its experimental
distance-matching flag is explicitly enabled. That experiment is not the default target policy.

## Correct negotiation before data fallback

All requested BCP-47 tags are validated before selecting any language. Canonicalization uses
the official ICU locale algorithm. Match the first available canonical prefix, removing trailing
subtags and extension singletons according to RFC 4647. Keep the selected request's Unicode
options with that matched prefix. A known full variant wins before truncation.

The native availability index contains 975 identifiers, derived from 657 numeric-data locales,
their officially supported default-content regions and scriptless language-region aliases.
The numeric JSON file index alone is insufficient: it deliberately omits inherited data such as
en-US and zh-Hant-TW. Using it for negotiation lost zh-TW's script-specific minus-sign rule.
The failed-first default-region regression now preserves both the matched region and that sign.
This catalog is generated offline from hash-verified CLDR metadata. The existing numeric table is
reused with 318 additional inherited identifiers; both tables are immutable at runtime.

Per-item ICU data fallback is a later operation. The previous native availability check used data
fallback during negotiation and then retained the unmatchable requested identifier. A failed-first
regression with [sr-Arab, fr-FR] selected fr-FR, although sr is available. The corrected match is sr.
The same issue affected unsupported scripts before other language preferences.

Undefined language is not a human-language match even though the storage index includes und.
Well-formed unregistered long primary tags are validated and skipped. If no request matches,
use the runtime platform locale. Only platform identifiers may normalize POSIX underscores.
An unused locale stays deferred for null Progress input, as in the source helper.
Authored preference strings, raw IEEE-754 values, ranges and component owners stay unchanged.

The prepared formatter resolves its language once during configuration. Subsequent value updates
reuse that formatter; no browser runtime, per-frame language search, locale-name workaround,
dependency fork or process-wide cache of user locale strings is introduced.

## Public use

~~~rust
use gfx_ui_shadcn::progress::{
    NumberFormatOptions, NumberLocale, NumberLocaleMatcher, ProgressProps,
};
let props = ProgressProps {
    locale: NumberLocale::new(["sr-Arab", "fr-FR"]),
    format: Some(NumberFormatOptions {
        locale_matcher: NumberLocaleMatcher::Lookup,
        ..Default::default()
    }),
    ..Default::default()
};
~~~

BestFit accepts the same valid requests with the pinned default policy. Keeping the two typed
source options does not promise the non-default experimental ICU-distance algorithm. The
ordinary data-fallback providers, numeric rounding and native custom Value/aria callbacks retain
their separate responsibilities.

## Independent evidence

The unchanged official Base UI formatter runs in real Chrome. The fixture covers the complete
657-language CLDR catalog, 1,374 request/mode combinations, Unicode numbering systems, script and
region fallback, variants, invalid later preferences, long unknown languages and runtime defaults.

A separate Python oracle chooses prefixes from the original hash-verified CLDR archive and
computes 6,780 numeric expectations using raw symbols and exact Decimal arithmetic. It does not
read native tables or native output. The 12 runtime-default rows are tested as a separate native
contract rather than hard-coding the browser profile's en-US as every machine's default. Invalid
grammar records remain tied to the unmodified browser helper and native validation tests.

All independent numeric expectations pass. The 874 browser differences are explicitly retained
as coverage/data differences, not accepted as browser-string parity or counted as unique new bugs.
They overlap some earlier locale-data cases. Source hashes, archive identities and the engine
policy reference remain bound to the oracle.

The actual native/browser matching scene covers eight request/mode combinations in four retained
input states: initial, negative zero, null and infinity. New source/executable-bound evidence belongs
in screenshots/progress-matching-native.json; older checkpoint reports retain their original bytes.

Source definitions: [ECMA-402 prefix matching](https://tc39.es/ecma402/2026/#sec-lookupmatchinglocalebyprefix),
[implementation-defined BestFit](https://tc39.es/ecma402/2026/#sec-lookupmatchinglocalebybestfit).
Full Intl/browser-data behavior, remaining CSS and painter/hit order, platform AT and full
text-raster/DPR fidelity remain open. This checkpoint does not complete Progress or the 64-entry port.

## Final validation — 2026-11-08

The final component/CLI workspace passes 1,321 Release tests in 125 suites, with five original
ignores. The source-installed consumer actually compiles and runs. Documentation tests (zero
cases), formatting, strict all-target workspace Release Clippy and 49 evidence-tool tests pass.
Both the independent decimal oracle and generated 318-entry inherited catalog reproduce offline
from the exact official archives. The existing integration candidate and its 805 SDK inputs are
preserved without App dependency updates.

Four actual final-source DX12 windows cover Nova/Vega, light/dark and all four input phases.
Their 384 boxes, 256 text fields and 384 solid paint samples match the pinned browser scene exactly.
The eight root owners stay stable through every phase, and raw inputs retain their exact bits.
The comparison does not assert whole-image parity: Arabic-digit glyph shapes/ink still differ
between native and browser font fallback. That visible limitation, full text raster/DPR, platform
accessibility and the other remaining Progress style/paint gates stay open.

Source, executable, compiler inputs, browser references and captures are bound in
[screenshots/progress-matching-native.json](screenshots/progress-matching-native.json).
Earlier source-bound checkpoint reports are retained with their original bytes.
