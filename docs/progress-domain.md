# Progress source domains and aria fallback

Progress remains in_progress. This follow-up removes an invented native domain restriction and
matches the pinned Base 1.6.0 root, indicator and default aria helper. It builds on the
[independent native parts](progress-parts.md), not the retired component implementation.

## Raw values and platform metadata

ProgressReading::new is now infallible and retains value, min and max as authored, including
signed zero, reversed endpoints, NaN and infinities. The source formula stays exactly
(value - min) * 100 / (max - min); status depends on finite value and equality with max,
independently of whether that formula yields a valid CSS percentage. Native style omits an
invalid width as before. No clamping, endpoint swapping or substituted available range is used.

The previous implementation used SemanticNumericRange as the rendering domain, so a reversed or
nonfinite endpoint rejected configuration even though the official component renders it. The fix
separates source reading from optional platform metadata. Finite ordered ranges are published;
other domains clear the previous native numeric-range property while retaining raw source data,
status, readable text and any finite current value. That omission is a platform boundary, not a
reason to reject or rewrite the source. Foreign/retired owner checks remain before rebinding.

Raw min/max also participate in Object.is-style reading equality. A domain-only change from 0 to
-0 reaches existing Value consumers without replacing their nodes, even if percentage/text match.
The old native-domain rejection test described the wrong contract and is removed in favor of
the frozen source comparisons and existing actual ownership/rebinding regressions.

## Default accessible text

The official default helper returns "indeterminate progress" for null. Otherwise it uses the
formatted string when nonempty, then falls back to ECMAScript Number-to-string plus "%".
Native custom formatter callbacks can expose this fallback by returning an empty string.
Ryu's ECMAScript spelling preserves the source distinction: fallback -0 becomes "0%", whereas
normal Intl display may show "-0%"; exponent and infinity spellings also match.

Explicit value_text and custom aria_formatter keep their authored precedence, including an
intentional empty result. The fallback does not overwrite caller-provided aria text.
The regression oracle executes the verbatim pinned private helper rather than duplicating its
logic or generating expected strings from Rust.

## Evidence

The official browser scene freezes sixteen domains in Nova/Vega and light/dark plus eighteen
default-helper inputs. Six native semantic/edge tests cover raw source readings, stale range
removal, exact fallback, explicit overrides, source hashes and domain-only signed-zero updates.

Four actual native domain windows compare 192 boxes (maximum 0.012513 logical px) and 320 exact
solid-color samples. Four additional reading windows retain 168 box comparisons and 280 exact
samples from the earlier oracle. The shared example driver supports both datasets and mounts the
unnamed case as a true bare Progress root, rather than hiding invented Label/Value children.

ProgressReading::new no longer returns Result. Callers remove the old unwrap/?; min and max are
available on the resulting reading. Progress::configure still validates actual owner/window
liveness and returns its native Result. No dependency, SDK, Taffy or Cosmic Text version changes
are needed. The full inventory remains 64 components / five verified. Transition, Intl options,
consumer styling, overlapping paint/hit order, platform AT and DPR/raster gates remain open.

[Measurement](screenshots/progress-domain-comparison.json) and
[source/binary proof](screenshots/progress-domain-native.json) describe this candidate.

![Native source domains](screenshots/native-progress-domain-nova-light.png)

![Official browser domains](screenshots/browser-progress-domain-nova-light.png)

## Final verification

The component/CLI workspace passes 1,228 library/integration Release tests in 116 suites, with
five pre-existing ignores. The actual copied-source consumer compiles and runs. Formatting,
workspace documentation tests (zero cases) and strict workspace/all-target Release Clippy pass.
The eight actual native windows use final source and unchanged SDK/dependency revisions.
These results do not promote Progress or the full registry; the remaining gates above still apply.
