# Native Progress composition

Progress is in_progress. This checkpoint replaces the previous fixed heading template with the
five real native parts exported by the pinned source: Progress, ProgressLabel, ProgressValue,
ProgressTrack and ProgressIndicator. It keeps the source-value checkpoint in [progress.md](progress.md)
and adds independent composition, state, ownership and settled-layout evidence.

## Native API and ownership

Progress owns one actual DynChildren surface. Like the official wrapper, it appends only its
generated Track and Indicator after caller-authored children. It invents no heading, Label or
Value. An additional ProgressTrack is empty unless the caller authors children inside it.
All five parts remain directly styleable native primitives. The later [domain checkpoint](progress-domain.md)
makes ProgressReading::new infallible and exposes raw min/max.

Author Label and Value in the component hierarchy, as [the real example](../examples/progress_parts.rs)
does. Progress::configure now receives BuildContext, Theme, the controlled value and ProgressProps.
The old ProgressProps label and show_value conveniences are removed; content and visibility belong
to the actual caller-owned parts. ProgressProps also exposes aria_formatter and value_text for
readable numeric semantics without rewriting the visible value. Invalid or foreign configuration
is rejected before replacing the accepted model.

Each part resolves the nearest Progress root through actual native logical ancestry. Resolution
is cached by topology/provider revision. Ordinary value updates use root-owned subscriptions and
shared immutable display data; they do not traverse the tree, reconstruct children or republish
unchanged status attributes. ProgressDisplay exposes the raw reading, formatted value and readable
value text. ProgressValue supports a formatter or caller-authored native children with custom=true
and display(). The custom-renderer argument is "indeterminate" for null, matching Base.

Label registration follows native child mount/preparation order. Value updates do not rerun the
mount effect. Multiple Labels follow the pinned useRegisteredLabelId behavior: the latest mounted
Label registers its id, and cleanup of any mounted Label clears the registration. Retained widgets
stop observing external values and themes on removal or whole-window teardown.

## Root causes and defaults

Four failed-first regressions motivated the implementation:

- Ordinary floating-point equality lost the visible 0% to -0% update. Reading comparison now follows
  React Object.is semantics for signed zero and NaN, without changing the authored numeric value.
- Rebinding a controller reinstalled layout defaults and reset caller-authored Track height, Indicator
  width and root gap. Defaults now have a constructor-owned lifetime and stable theme facade;
  configuration replacement only replaces input/theme subscriptions. Primitive overrides stay in force.
- Appending a generated static Track after runtime children exposed a renderer suffix-only assumption.
  Renderer 9710f5b877729e6f8e3669a017e000ee4e1b5a05 preserves static children before and after the
  contiguous managed dynamic range. Invalid managed gaps/reorders still reject before factories.
  Empty managed ranges retain ordinary append-at-end insertion. Progress reconciles its generated
  child during topology preparation; static and dynamic ownership remain separate.

- Calling a user Value formatter from a pure Derived computation held a State borrow during caller
  code and could panic on a synchronous input change. Value renderers now use owned, cancelable
  subscriptions, clone their immutable reading before caller code and discard older reentrant
  deliveries. Both initial and later reentry show the latest value; window teardown releases the
  caller's captured resources even if the Rust widget is retained. A dynamic factory now only
  configures the renderer; caller code waits until committed native ancestry resolves the real
  root. It never receives a fabricated indeterminate placeholder. A genuine null root still
  mounts the renderer once, even when its data equals the earlier disconnected placeholder.

These fix native value equality, binding ownership, layout transactions and user-callback delivery.
Official Taffy and Cosmic Text dependencies remain unchanged. Determinate Indicators inherit their
actual parent's height declaration; indeterminate Indicators use the source h-full rule. Layout
direction follows the nearest native declaration, including a provider sharing the Progress root.

## Evidence and remaining gates

The independent official Chromium scene and four actual DX12 native windows exercise Nova/Vega,
light/dark, initial 40%, updated 80%, null and negative zero. Each state contains 38 measured parts:
plain composition, an empty authored Track, custom value text, nested roots, RTL and an Indicator
inside a padded ordinary parent. The comparison covers 608 native/browser boxes (maximum difference
0.013672 logical px), 640 exact solid-color samples and unchanged native owner identities across
updates. This is settled geometry and solid paint, not whole-page text-raster equivalence.

[Measured comparison](screenshots/progress-parts-comparison.json) and
[source/executable proof](screenshots/progress-parts-native.json) preserve input and capture hashes.
The earlier source-reading evidence remains a separate checkpoint.

Remaining gates include source transition execution through gfx_motion, locale/Intl options,
full consumer-style coverage and DPR/text raster review. Reversed/nonfinite source domains are
handled by the later [domain fidelity checkpoint](progress-domain.md).
The later [platform accessibility review](progress-accessibility.md) checks label text, readable
status and the Windows numeric range. Generated/native
root aliases still need explicit overlapping paint/hit-order acceptance; layout
child order is not proof of painter order. Padded Tracks also retain the official Taffy overflow
boundary (no CSS overflow:auto on the other axis); the padded case here uses an ordinary parent.
The complete registry remains 64 components / five verified, and Progress is not promoted.

![Actual native Progress parts](screenshots/native-progress-parts-nova-light-initial.png)

![Pinned official browser parts](screenshots/browser-progress-parts-nova-light-initial.png)

## Verification of this candidate

The final component/CLI workspace passes 1,223 library/integration Release tests in 115 suites,
with the five pre-existing ignores. The copied-source consumer builds and runs against the exact
Git dependency. Workspace documentation tests (zero cases), formatting and strict workspace/all-target
Release Clippy pass. Nine actual native windows were rebuilt from the final source: four parts
profiles, four raw-reading profiles and the combined Controls mouse/keyboard/paint scenario.
The raw-reading recheck adds 168 boxes (maximum 0.009369px) and 280 exact color samples.

The component lock changes only renderer and its macro package to 9710f5b8. Official Taffy,
Cosmic Text, gfx_motion and Tileink pins remain unchanged. This is a candidate for the App's
later isolated integration; its accepted baseline, main branch and three locks remain untouched.
