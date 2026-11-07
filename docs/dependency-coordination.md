# Native UI dependency coordination

The component library and Trade App share one verified renderer revision. Publishing a component
revision and accepting it in the App are distinct checkpoints. Neither side follows an unverified
branch tip or changes the other chat's working tree.

The authorized cooperating App chat is `01a1a692-4725-7143-a7e2-e7e08f68dab8` on host `local`.
On publication, send exact revisions, material API/behavior changes, Release validation and
remaining limitations. The App reports its accepted pair and integration results back. Preserve
this agreement during handoff; messaging another destination needs the user's authorization.

## Accepted App baseline

- shadcn `234d52f71f341ba4835bdf801596b2619414afd5`, merged from the stable `1026719`
  baseline and the App extensions on `f26663bc`.
- renderer `6e73e4dc50d49ef84785684fc75546dedae0e0bf`, extending the typography and independent
  readable-value APIs on `99dbb6b` with opt-in resting-origin pixel-fit references.

The App confirmed its three lockfiles resolve one exact pair. It reported 501 UI Release tests,
37 host tests and 20 native window checks, formatting and strict all-target UI/host Release Clippy.
The merge preserves Select trigger surface/chevron access, DialogLayout and retained movable
Dialog position; Command's zero-padding/default-width behavior has its own regression.

The renderer was also independently validated here: 1,759 Release tests in 37 suites (three
existing ignores), four passing documentation tests (one existing ignore), formatting and strict
all-target Release Clippy. No Taffy or Cosmic Text fork is introduced. Pixel-fit references are
opt-in; the default component planner remains unchanged.

Earlier reports pinned to `1026719` / `99dbb6b` remain historical evidence for that exact pair.
Do not relabel their source hashes as fresh evidence after a dependency change.

## Upgrade protocol

1. Agree on immutable component/renderer revisions and required APIs.
2. Integrate in isolated checkouts and preserve concurrent work.
3. Validate the final combination, including copied-source consumers when dependencies change.
4. Publish exact revisions and notify the authorized counterpart.
5. The App owns launcher, UI and host manifest/lockfile updates together, without local path overrides.
6. Record its accepted pair here and in the App's `docs/development/ui-dependencies.md`.

Use independent build targets while both chats validate. Component work never edits App UI or
uses the retired component implementation as a reference.

## App component ownership

Ordinary components use the Git crate directly. Source copying is for fully custom components
chosen by the user, not an automatic migration step. Keep the source-install CLI available for
that explicit use case.

The App reported two remaining legacy capability dependencies: masked/password input and the full
RGBA picker used by Appearance. For the current password migration it confirmed default masking,
editable replacement, disabled/placeholder/change events, protected accessibility, no concealed
Copy/Cut and clearing values/preedit on reset. It does not require reveal UI or new Windows
clipboard-history/cloud policy. The accepted pair predates password support; notify the App when
equivalent native capabilities are published and verified before it replaces that exception.

## Password capability checkpoint — 2026-11-07

This checkpoint pins renderer `2a967fb29f9d77332440c558a249c344d12a86f8`, extending
`6e73e4dc` with opt-in obscured Text layout and protected semantics. InputState::password and the
live obscured state use that same native editor. Explicit TextFieldState struct literals need the
new field or ..Default::default(); AutomationNode now exposes optional protected metadata.
The renderer passed 1,765 Release tests plus four documentation tests (three existing test ignores
and one existing documentation ignore), formatting and strict all-target Release Clippy.

The component combination passed 1,186 workspace Release tests with five existing ignores,
including the source-install consumer, formatting, strict all-target Release Clippy and 23 Python
evidence-tool tests. The actual 48-window password matrix covers 412 source states and 120 native
IME/reset extensions. The optical-none condition matches all 229 pointer samples; the unchanged
default optical-auto condition retains four pointer and four long-value clipping differences.
See [Password Input](password-input.md) and its immutable source/executable-bound report.

The accepted App baseline above is unchanged until the App reports its new exact pair and
integration results. A separate renderer shadow correction is being investigated from 6e73e4dc;
its final combination must preserve the password SDK changes. Dependency changes require new
validation, never replacement hashes on an older capture.
