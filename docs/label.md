# Native Label and FieldLabel

The actual Label owner now provides its text recipe to native descendants:
14px / 500 / 14px for Label, and 14px / 500 / 19.25px for FieldLabel at the
default font size. The native recipes preserve unitless factors 1.0 and 1.375,
so root or explicit child font-size changes recompute leading at the actual Text.
The Field recipe's leading-snug overrides standalone Label's leading-none.
Both the convenience Text and arbitrary static or late native children use the
same declaration. Family, tracking, wrapping and alignment inherit normally.

The former implementation styled only its convenience Text. Custom children
inherited an unrelated outer 32px/40px body, while the convenience Text ignored
an application style on the actual Label root. Moving the recipe to that root
fixes both directions of inheritance; it is not a font-size adjustment in the
acceptance scene. FieldLabel's dynamic content host also retains the source's
8px gap between direct children.

## Application styles

Provide body defaults at an application or theme surface, then configure the
Label and author its content:

```rust
theme.provide_text_style(ctx, app_root.id())?;
label.configure(ctx, &theme, LabelProps {
    has_custom_content: true,
    ..Default::default()
})?;
label.root.handle().push_with::<Text, _>(|text, _| {
    text.text("Account name".to_owned());
    Ok(())
})?;
```

An application can replace the declaration on the actual host with a live
native TextStyle:

```rust
use gfx_ui_shadcn::gfx_ui::{
    text::{TextStyle, TextWeight},
    var::State,
};

let style = State::new(TextStyle {
    font_size: Some(18.0),
    line_height: Some(26.0.into()),
    weight: Some(TextWeight(600)),
    ..Default::default()
});
ctx.provide_text_style(label.id(), &style)?;
style.set(TextStyle {
    font_size: Some(20.0),
    line_height: Some(28.0.into()),
    weight: Some(TextWeight::BOLD),
    ..Default::default()
});
```

Missing authored fields retain the same owner's Label recipe before inheriting
outer declarations. This replaces only the owner's authored source; the recipe
and application source have independent lifetimes. Registration order is irrelevant,
and reconfiguring the Label preserves its authored source. Clearing authored fields
restores current defaults. Explicit Text child setters remain independent.
See [Authored native text styles](text-style.md) for the shared native cascade.

Parent color is read outside the Label's owner, preventing a feedback loop with
its own declaration. A parent's authored brush is preserved; an unscoped Label
uses theme foreground. FieldContext invalid state retains its existing error
foreground. The normal native text engine handles inheritance and paint-only
color changes; no component walks Text descendants, reshapes glyphs on hover,
or runs another animation clock.

Family is no longer forced on the convenience Text. The window's explicit
default_font and an application/theme body declaration supply the font when no
closer owner overrides it. Actual owner removal retires readings and producers.
A removed Label rejects configuration before changing its retained properties.

## Evidence

[Native scene](../examples/label_typography.rs) ·
[Official source capture](../reference/capture-label-typography.mjs) ·
[Semantic regressions](../tests/label_typography.rs) ·
[Pixel and layout comparison](../tools/compare_label_typography.py)

Six failing-first native regressions cover root defaults, authored live host
metrics, inherited family, explicit child metrics, late dynamic content,
retired-owner rejection and FieldLabel's child gap. The real Nova/Vega
light/dark windows additionally retain the same owners across parent recoloring,
child insertion and live root sizing.

[Native inherited ink](screenshots/native-label-typography-nova-light-append.png) ·
[Unmodified browser](screenshots/browser-label-typography-nova-light-append.png) ·
[Native dark](screenshots/native-label-typography-nova-dark-append.png)

The original window used the base Inter face at all sizes. In the 18px/600
Root override, the unmodified browser width was 115.21875px, the optical-none
control was 117px, and the native width was 116.99121px. Sixteen default width
mismatches were isolated to this difference at 18px and the resize to 20px.

With [prepared Inter faces](cosmic-text-optical-sizing.md), all 168 native boxes
are within 0.041016 logical px of default Chromium. Positions and heights stay
within two 1/64px browser layout units. The largest width difference at 20px
fits within three units. All 312 ink checks and all retained-owner actions
pass. The optical-none control differs by up to 2.509766px. The fresh Chromium
capture has identical measured rows and source hashes to the committed fixture.

The later [authored caption](#authored-caption-text) and [declared target](#declared-control-targets)
checks cover platform naming and click/focus in additional real windows.
The [inline row regressions](#inline-layout) cover a populated Label in actual
windows and the live narrow RTL layout. [Mixed-script captures](#mixed-script-ink)
also compare the actual glyph order and ink for both directions.

Reproduce with:

```shell
node reference/capture-label-typography.mjs
cargo build --release --features dx12 --example label_typography
```

Run the native example with SHADCN_CAPTURE=1 and each SHADCN_STYLE=nova/vega,
SHADCN_MODE=light/dark pair. The pixel tool uses Pillow only for verification;
install tools/requirements.txt in the capture Python environment. Run
python tools/compare_label_typography.py artifacts to check the browser default and
report the separate optical-none control.


## Current implicit association

A standalone Label discovers the first labelable control in current authored order. Native Button, Input, Textarea, Checkbox and
Switch register their selection and naming surfaces with the window's existing
label index. The explicit target takes precedence, and existing LabelLink
connections also participate. FieldLabel keeps its Field and manual
association policies.

Disabled and CSS-hidden controls retain their authored position. Source-absent
subtrees and physical Portal branches are skipped. Reparented controls follow
their new source position. A retained Button that changes to a custom
nonnative root withdraws its native labelability on that frame.

The previous implementation added descendants in on_mounted callbacks. Such an
event could precede attachment, could occur before Label configuration, and did
not run again when retained controls were moved. Even the initial real-window
association could therefore be missing. The root fix registers authorized control
identities immediately and projects their current topology in the native
layout-input preparation phase, after dynamic candidate commit or rollback.
Failed candidates retain the existing ownership check and cleanup path.

The window publishes all committed targets and naming relationships in a single
projection. Each Label caches its authored order by topology, labelability,
registration and source-presence revisions and reuses the traversal stack.
Stable layout, hover, unrelated theme changes and painting reuse this state.
There is no extra layout pass or independent animation clock. Removing the Label
retires the link; a retired or foreign-window link rejects new connections before
replacing an existing control's accessible relationship.

A nonnative Switch chooses one naming Label through its generated input
reference. The association registry uses the direct source parent and next
source element, folding only the native layout hosts registered by Label and
FieldLabel. Other associations remain available for activation. The registry
visits each relevant source sibling list once after a topology change. Changing
a provider's assembly status invalidates the same projection as source
presence. This fixes the aggregate native name concatenating every connected
Label where Base UI chooses one.

[Order regressions](../tests/label_association_order.rs) cover retained reordering
and identity, insertion/removal, controls configured before the label, disabled
first controls, reparenting, explicit target priority, and live native
eligibility changes. FieldLabel's existing path is also exercised. Three additional
[boundary regressions](../src/label/link/tests.rs) cover live source absence versus
CSS visibility, retired links and foreign-window links.

The [native window](../examples/label_order.rs) and
[unmodified browser capture](../reference/capture-label-order.mjs) exercise six
states in Nova/Vega light/dark: initial, reordered, inserted, removed, restored
and disabled. They compare the actual associated control, a direct second-control
click, physical caption clicks, Tab order and retained identities. The
[differential tool](../tools/compare_label_order.py) matches all 24 association and
focus states. Source hashes and the native report's reference digest reject stale
evidence. Browser screenshots wait for finite CSS transitions to finish.

The same scene compares 24 pointer focus sequences. It samples focus before
the press, while held, and after release. A native caption uses ordinary
pointer focus on press. A completed caption click delegates focus and
activation to its available control. Releasing outside does not activate the
control. Direct presses on nested buttons follow their ordinary focus path.

The old focus-preserving flag kept the previous control focused on caption
press. The old release callback also forced a blur when the target was
disabled or unavailable. Presses now use the renderer's default focus
policy, and a click with no available target leaves focus alone. In the
disabled case, Tab during the hold can move focus to another button and
releasing the caption keeps that new focus. Base FieldLabel's focus-only
mode retains its separate subtree policy.

The selection matrix adds 20 sequences with the standard caption policy and
a caller-authored `user-select: text` override. After a drag that starts and
ends on the caption, Chromium keeps the selected text and activates the
associated control once. Releasing outside keeps the selection, and a
disabled control receives no activation. A click on selectable caption text
still activates the control normally.

The renderer used to suppress the click whenever a document drag created a
range. Label and native FieldLabel now declare their actual caption host
through `TextSelectionHost::Label`. The text document keeps the click eligible
for an accepted drag from plain caption text. The renderer's release routing
still validates the endpoint and the Label forwards through the control's
standard disabled and focus rules. Nested button or link text retains its
own selection policy. The paired native scenes use renderer
`fb94597fe11b7434fa001b6d7d331d5dce38e019`.

[Native disabled state](screenshots/native-label-order-nova-light.png) ·
[Official disabled state](screenshots/browser-label-order-nova-light.png) ·
[Behavior report](screenshots/label-order-comparison.json).

Reproduce with:

```shell
node reference/capture-label-order.mjs
cargo build --release --locked --features dx12 --example label_order
```

Run the native example with SHADCN_CAPTURE=1 for each SHADCN_STYLE=nova/vega
and SHADCN_MODE=light/dark pair, then:

```shell
python tools/compare_label_order.py artifacts
```

The current DX12 rerun matches the same 24 states using automatic discovery
in the fixture. [Portal boundary and root slot regressions](../src/label/link/tests.rs)
exercise native source boundaries and default metadata.


## Authored caption text

The retained Label root publishes the default `data-slot="label"`. Its text
seed contributes the visible convenience caption. Passive Text descendants
inside the custom content host contribute their displayed strings, including
text queued after initial composition. The prefix and custom children therefore
appear together in the associated control's name. A caller-authored accessible
name retains precedence.

The native naming projection previously exposed the convenience caption only.
The custom host now opts into inherited descendant text using the renderer's
existing naming machinery. The ordinary Label text retains its separate
contribution, so it appears once. The mixed convenience and custom caption in
the acceptance scene now produces Billing name in both Chromium and Windows
UI Automation across the four theme profiles. See the
[platform name receipt](screenshots/label-windows-uia.json).

## Declared control targets

Set `LabelProps::target` to the native control's element ID. Input, Textarea,
Checkbox and Switch resolve that declaration for activation and accessible naming.
This is the native counterpart of the
[official Label documentation's htmlFor example](https://ui.shadcn.com/docs/components/base/label#usage).

```rust
label.configure(ctx, &theme, LabelProps {
    text: "Account name",
    target: Some(input.id()),
    ..Default::default()
})?;
```

The earlier implementation recorded the target for clicks while leaving the naming
relationship dependent on a separate LabelLink connection. The window-local
index now resolves declared targets after native candidate commit, alongside
manual connections. This lets an inserted Label name an existing sibling control
and keeps the same label/control identities across reconfiguration. The target
may be configured later. An authored editor name has precedence over automatic
association; clearing that name restores the declared label.

Each declared target contributes one weak relationship and reuses the current
tree-order and presence projection. Stable layout continues to reuse the cached
relationships. Manual connections deduplicate against declared targets and retain
their existing focus-observation and naming behavior.

[Editor naming and retargeting](../tests/input_label_names.rs) ·
[Dynamic labels](../tests/label_multiple.rs) ·
[Checkable controls](../tests/checkable_label_names.rs)

The actual multi-label window now exercises this declaration directly. In
Nova and Vega, light and dark, Windows UI Automation matches Chromium for
both multi-label naming and a mixed convenience/custom caption. The separate window comparison
covers 20 retaining click, type and Tab states. The unchanged typography
comparison also passes 168 geometry observations with a maximum difference of
0.02636719 logical px and 312 ink checks. The refreshed pointer matrix
also passes all 36 states, including Portal and peer-disabled behavior.

[Windows UI Automation receipt](screenshots/label-windows-uia.json) ·
[Name verification script](../tools/capture_label_uia.ps1) ·
[Window behavior report](screenshots/label-multiple-comparison.json) ·
[Typography report](screenshots/label-typography-current.json) ·
[Pointer behavior report](screenshots/label-pointer-current.json)

## Composed label relationships

Several labels may describe one editable control. Connect each label to that
control using the existing native LabelLink API. The published list follows
current authored tree order, independently of connection-call order:

```rust
first.configure(ctx, &theme, LabelProps {
    text: "Account name", target: Some(input.id()), ..Default::default()
})?;
second.configure(ctx, &theme, LabelProps {
    text: "Legal name", target: Some(input.id()), ..Default::default()
})?;
second.link().connect_text_input(ctx, input.as_mut())?;
first.link().connect_text_input(ctx, input.as_mut())?;
```

Reordering retained labels reorders their relationship. Reassigning or removing
one label preserves other labels on the old control. A repeated connection does
not duplicate a contribution. FieldLabel participates in the same aggregate.
A detached label cannot name a control in a separate tree. These relationships
follow the source's [HTML label contract](https://html.spec.whatwg.org/multipage/forms.html#the-label-element).

Previously each connection replaced the control's entire labelled_by source.
The root fix is one window-owned aggregate, with weak label/model entries and
per-control contributions. Authored paths and same-tree membership are cached by
structure, registration and source-presence versions. Stable frames do not sort
labels, walk descendant trees or recalculate font metrics. Snapshot reads visit
only that control's connected contributions.

Each control owns one native focus/blur observer pair and one retirement callback.
Scope markers reuse live observers and recover after a control reconfigures its
events. An empty control slot remains until the control retires; dropping it when
its last label disappears would reinstall another observer pair on reconnection.
Removing a label drops its weak contribution without leaving a closure that owns
the label. Native observer APIs preserve authored focus and activation capability:
the former Widget::on_focused/on_blurred path inadvertently made passive roots
focusable. This is a root policy/lifetime fix, not an activation workaround.

Input and Textarea now allow omitted explicit names, as their pinned source does.
An empty/whitespace accessible_name clears an old explicit declaration. It does
not invent a name or remove label relationships. The previous required-name check
prevented ordinary Label composition and even default editor props. Three
[failing-first regressions](../tests/input_label_names.rs) cover defaults, linked
naming and clearing a previous explicit name. The old rejection regression now
uses a genuine foreign-window configuration error to preserve its atomicity check.

The actual narrow-window capture also found 14px input text where the source uses
16px below 768px. Configuration can precede the first viewport. A pending initial
seed now consumes the real size before child measurement; known viewports still
seed immediately and later resize events keep their existing path. No viewport
size, font spacing or Taffy geometry is fabricated. The new regression covers both
styles, Input/Textarea and the 767.5/768px boundary.

[Association regressions](../tests/label_multiple.rs) ·
[Native window](../examples/label_multiple.rs) ·
[Official browser capture](../reference/capture-label-multiple.mjs) ·
[Strict differential](../tools/compare_label_multiple.py).

Four actual Nova/Vega light/dark windows compare 20 states: initial, first-label
click, typing, second-label click and Tab. They retain the same input and edited
value, compare label IDs/names, focus and the actual native/browser font size.
The existing 24-state retained-order window matrix is rerun after the model refactor.

[Native typed state](screenshots/native-label-multiple-nova-light-typed.png) ·
[Official typed state](screenshots/browser-label-multiple-nova-light-typed.png) ·
[Behavior report](screenshots/label-multiple-comparison.json).

Chromium and Windows UI Automation also compare the named Edit nodes. The first
input takes the ordered names of its two explicit labels. The other input is
implicitly associated through a composed, wrapping label. Its Name is
"Billing name" and its Value is "Member", independently. The renderer previously
read the enclosed editor's current value while computing its associated name.
It now omits the named control for component-managed label traversal while
preserving the value, label relationship and explicit reference rules. The
renderer regression also changes the editor value and checks that it contributes
only when the same label is explicitly referenced by an unrelated control.

Reproduce with:

```shell
node reference/capture-label-multiple.mjs
cargo build --release --locked --features dx12 --example label_multiple
```

Run the native example with SHADCN_CAPTURE=1 and each SHADCN_STYLE=nova/vega,
SHADCN_MODE=light/dark pair, then:

```shell
python tools/compare_label_multiple.py artifacts
```

## Inline layout

Label owns one native flex row. The convenience caption, statically declared
children, and mounted runtime children all use it for layout. The former nested
content row covered the full label width. Static children were its siblings,
so an auto-width label could allocate the row all available space and leave
the Input OTP editor at zero width, with its visible slots overflowing.
The single row gives every adjacent child the source's 8px gap and uses the
label width as the containing block for percentage children.

Use `label.root.handle()` to mount runtime content and
`label.root.surface_mut()` to style the surface. The root's grouped opacity
applies to static and mounted children. Turning off mounted content retains
the caption and statically declared children. Inline direction continues to
control placement without changing authored order or remounting.

The caption stays available as the label's own semantic text. An opted-in
content-derived name also reads passive text in the same row. The separately
painted copy of the caption is excluded from inference so it contributes
only once. An authored accessible name retains priority.

The mounted-content flag controls presentation only. The previous gate also
disabled implicit association and passive caption inference, leaving a visible
static Button without its Label when the flag was left at its default. Native
discovery and caption inference now follow the authored tree regardless of that
flag. Source-absent branches remain excluded and explicit targets still win.
A failing-first [regression](../tests/label_association_order.rs) covers the
default, live flag changes, and retained controls changing source tag.

The [layout regressions](../tests/label_layout.rs) cover percentage widths,
overflow, live RTL, mounted-child visibility, and an intrinsic-width label
combining static OTP slots with runtime text.

### Convenience caption whitespace

The source's anonymous flex text collapses spaces, tabs and segment breaks.
A whitespace-only caption leaves no flex item, and a nonbreaking space keeps
its width. Label and FieldLabel normalize the convenience caption before text
measurement and content-derived naming. Previously a single ordinary space
created a 3.73px text item plus the 8px child gap, and a repeated space or
newline could force an extra line at an otherwise sufficient width.

Caller-owned Text children use their own text and wrapping declarations.
The [native and Chromium geometry receipt](screenshots/label-content-layout.json)
covers empty and whitespace-only captions, a nonbreaking space, wide and
wrapped text, and visible overflow in LTR and RTL. The actual Label and
Checkbox rectangles match across four Nova/Vega light/dark profiles.
The 72 boxes differ by at most 0.016602 logical px. Headless regressions
also reconfigure the same Label and FieldLabel next to retained children.

Reproduce with `node reference/capture-label-content-layout.mjs`, then run
the DX12 Release `label_content_layout` example with `SHADCN_CAPTURE=1`
for each profile.

## Label clicks across physical Portals

Implicit association follows the physical source subtree. Explicit targets can
cross a Portal to a mounted control in the same window document. On a shared
layout-preparation pass, the registry resolves both accessible naming and
caption activation against the currently committed target. Registered roots
that opt out of native labelability stay out of automatic association;
an authored native widget can still use an explicit target or a manual
LabelLink. Missing explicit targets never fall back to another wrapped control.

The old click handler asked for visible-only activation and used the raw
requested ID before checking membership. As a result, a mounted but CSS-hidden
button ignored the caption, whereas a nonnative root could receive an HTML
label's click even with no matching naming relationship. The native handler
now uses the renderer's associated-control activation policy. That preserves
visibility-independent source association and checks attachment, disabled
ancestry and modal availability before dispatch. Unclassified caller widgets
retain ordinary visibility-gated activation, verified in the same window.

The [native Portal window](../examples/label_portal.rs) and
[Chromium capture](../reference/capture-label-portal.mjs) cover 36 cases across
four themes. The same caption click follows implicit and explicit targets,
including a hidden control and a newly mounted replacement. The disabled,
detached and nonnative cases deliver no extra activation. Direct clicking
the portaled button never activates the local implicit target. The scene
updates its explicit reference after the replacement factory commits.
[Portal comparison](screenshots/label-portal-comparison.json).

## Mixed-script ink

The [prepared text regression](../tests/label_bidi.rs) compares visual
grapheme order and horizontal cluster edges in 32 captions against Chromium.
It includes Arabic and Hebrew mixed with Latin words and digits, Chinese
with a Latin ticker, and numbers with punctuation. Both LTR and RTL use the
same Label row and source theme. The unmodified browser default thresholds
are 0.25 logical px for the measured cluster edges.

The [native window](../examples/label_bidi.rs) and
[browser scene](../reference/label-bidi.tsx) compare 32 actual caption
rectangles and their painted ink. The maximum box difference is 0.171875
logical px and the maximum individual ink-edge difference is one pixel.
[Mixed-script comparison](screenshots/label-bidi-comparison.json).

## Native select composition

NativeSelect registers its retained owner as a source-labelable control.
Implicit and explicit Label clicks both focus and open the single select.
A multiple select takes focus without opening a popup or changing selection.
A hidden mounted owner still receives the click and has no popup or focus.
The disabled owner stays labelled and receives no click. Removing an
authored accessible name restores the live Label relationship.

The [native window scenario](../examples/label_native_select.rs) records
28 states across Nova and Vega, light and dark, against Chromium. Its
owner ID and initial selection survive all seven phases. The
[Windows UI Automation capture](../tools/capture_native_select_label_uia.ps1)
also verifies 16 computed names, roles and enabled states supplied by the
actual platform provider. [Behavior and UIA receipt](screenshots/label-native-select-comparison.json).

## Native button composition

Toggle, AccordionTrigger, CollapsibleTrigger, SelectTrigger and TabsTrigger
register the button that receives the source click in the shared Label
registry. The missing registration previously made wrapped buttons
undiscoverable and left their accessible names disconnected from explicit
labels. Accordion's generated heading is a separate owner. Use
`AccordionTrigger::control_id()` when pointing a Label at its button.

An authored accessible name still wins while the caption can activate the
button. Ordinary button text remains a fallback. The source root type decides
automatic labelability, including when Toggle changes between a button and
an authored generic root on the same retained widget. A generic root with
ARIA button semantics retains its own content name.

The [four-theme fixture](../examples/label_pressables.rs) compares 36 actual
click, focus and state transitions. Clicking a button inside its wrapping
Label invokes it once. A click on an external caption uses the target's
normal action, including the Select popup's focus transfer and Tabs
selection. In the disabled Toggle case the name stays connected and the
button's pressed state stays unchanged. The [UIA capture](../tools/capture_label_pressables_uia.ps1)
compares the 32 computed Windows names to Chromium. The
[headless regressions](../tests/label_pressables.rs) verify current
relationships through source-root and authored-name changes.
[Behavior and UIA receipt](screenshots/label-pressables-comparison.json).

Run `node reference/capture-label-pressables.mjs`, build the Release
`label_pressables` example with `dx12` and run it with `SHADCN_CAPTURE=1`
for each Nova/Vega light/dark profile. Use the UIA capture script with the
same executable.

## Popup actions and authored source tags

Dialog's default Trigger and Close, ComboboxTrigger, NavigationMenuTrigger,
and AttachmentTrigger register their actual native buttons. Explicit labels
share each button's normal activation transaction. The modal scopes still
move focus to the Dialog's first action and restore it to the trigger on
close. A Combobox label click preserves focus on the trigger when its
editor lives outside the popup. The popup editor receives entry focus when
it is inside the popup, including when its body mounts during opening.

The shared Label index now checks the effective source tag. A control
reconfigured from button to link, generic root or image stops participating
in HTML-style association. The source-tag revision invalidates explicit
and implicit associations together, independently of ordinary data
attribute updates. Existing manual connections and separate generated
source inputs keep their established behavior.

The [native window scenario](../examples/label_popups.rs) compares actual
caption clicks and focus with the [pinned browser scene](../reference/label-popups.tsx).
It includes a generic Dialog action, a label explicitly targeting an
anchor, and the anchor's real direct click. The
[source-tag regression](../tests/label_source_tags.rs) changes the rendered
tag on a retained widget and checks both label associations as they retire
and return. The [comparison receipt](screenshots/label-popups-comparison.json)
includes the independent Windows UI Automation name captures.

Run `node reference/capture-label-popups.mjs`, build the Release
`label_popups` example with `dx12`, and run it with `SHADCN_CAPTURE=1`
for each Nova/Vega light/dark profile. Use
`tools/capture_label_pressables_uia.ps1 -Scenario popups` with that
executable to query the actual platform names, including the Dialog close
button inside its live portal.

Input, Textarea and Field retain their separate acceptance records.

## Specialized native controls

A default Radio's ID belongs to its generated radio input. That input forwards
focus to the visible item and requests one ordinary selection. A native-button
Radio takes the ID itself and uses the button's native accessible-name fallback.
Read-only radios accept caption focus without selection. Disabled generated
inputs block caption focus and selection according to their own FieldSet
availability, independently of the visible span. An unnamed RadioGroup leaves
its children available to the enclosing Label's accessible-name traversal.

A Slider Root is a group. An explicit caption targeting the group's ID leaves its thumbs untouched. An implicit caption discovers the first retained
range input in source order and focuses it without changing either value.
Arrow Right then applies that input's normal keyboard step. Authored label
references continue to take precedence, and removing or rebuilding thumbs
reconciles the existing relation.

Input OTP inherits the same native Label association as other TextControl
editors. The caption focuses the single editor, whose next digit updates the
ordinary slot projection. The decorative slots share that single editable target.

The [browser oracle](../tests/fixtures/label-specialized-controls-browser.json)
records the exact source, Nova/Vega light/dark pointer and keyboard cases, and
Chromium's computed names. The [Windows receipt](screenshots/label-specialized-controls.json)
records the matching native interactions and Windows UI Automation names. The
[semantic regressions](../tests/label_specialized_controls.rs) check authored
names, removed names, explicit group targets, and changing range inputs.
The same comparison measures both explicit and wrapped OTP layouts. In Nova
and Vega the 8px caption gap and slot group dimensions match the browser.
Other roots use the same source-tag and association rules described above.

Reproduce with `node reference/capture-label-specialized-controls.mjs` and the
Release `label_specialized_controls` example built with `dx12`. Run the example
with `SHADCN_CAPTURE=1` for each profile, then run
`tools/capture_label_pressables_uia.ps1 -Scenario specialized-controls`.

### Checkbox and Switch in disabled FieldSets

Standalone Label activates the generated input for a default Checkbox or Switch. Its
availability follows the live FieldSet scope, including the first legend exception. A
disabled input retains the Label relationship and rejects caption focus and activation.
Direct pointer input on the visible nonnative control retains its own source activation
policy. The native-button variants follow the inherited native button rules.

The missing input availability on the shared Label reference let a caption route through
the visible root's action. The Label registry now consumes the same effective disabled
state as the input, and the visible control keeps its existing pointer and keyboard path.
The failed-first DX12 replay showed a caption focus its disabled Checkbox and fire a second
change callback. The Chromium control stayed checked and unfocused. The regression switches
the same FieldSet off and on with both references still mounted.

The [Chromium capture](../reference/capture-label-checkable-fieldset.mjs) and
[native replay](../examples/label_checkable_fieldset.rs) exercise wrapped and explicit
labels, the first legend, native-button controls and direct pointer input in four
Nova/Vega light/dark profiles. The native replay compares checked state, focus and
change-callback count after each click, and checks Label relationships and retained IDs.
All 96 Windows DX12 interactions matched Chromium.

Run the capture, then build `label_checkable_fieldset` in Release with `dx12`. Run
the native example for `SHADCN_PROFILE=0`, `1`, `2` and `3`.

## Sidebar buttons

Group and menu actions register their native button roots with standalone Label.
Their previous ARIA button roles supplied platform roles without an implicit
Label candidate or an associated name on the control.
A caption forwards through their normal activation path and uses the same
disabled state as native pointer and keyboard interaction. A disabled
FieldSet applies independently of a supplied disabled property. An explicit
button name stays first in naming order.

The Sidebar trigger's visually hidden text supplies a content name. This lets
an associated caption supply the name in the same cases as the official
Button. The rail keeps its authored name and negative tab stop. Its
`button_mut()` accessor exposes the real hosted button for explicit labels,
so clicking a caption can focus and activate the rail across its native
Portal.

A primary menu button remains labelable with a Tooltip attached. Its visible
text supplies the fallback name, and an explicit accessible name takes priority.
The old menu action root only had a platform role. In particular it could
receive a click through the generic explicit-target fallback without reporting
the Label relationship. The shared menu root now declares its source element
and updates its native reference on every successful configuration. A primary
menu item rendered as a link and a sub-menu link both retain their own names,
and a caption never activates either link. Reconfiguring a retained primary
menu item as a button restores the caption relationship on the same owner.

The [paired receipt](screenshots/label-sidebar.json) measures 40 real caption
clicks and 40 platform names across Nova and Vega in both color modes. It
also verifies the existing disclosure transaction for the trigger and rail.
The screenshots show the pointer and accessibility fixtures. Caption and
icon positions differ between their respective layouts.

The [pointer focus sequences](#current-implicit-association) cover the shared caption policy.

Reproduce with `node reference/capture-label-sidebar.mjs`, the Release
`label_sidebar` example with `dx12` and `SHADCN_CAPTURE=1`, and
`tools/capture_label_pressables_uia.ps1 -Scenario sidebar`.

## Native acceptance

Standalone Label is verified against the pinned installation. The four
Nova/Vega light/dark windows compare 72 layout boxes within 0.016602 logical
px and 36 implicit associations for static Checkbox descendants using the
default Label props. The separate physical-input matrix matches all 36
pointer states, 192 cursor observations and four keyboard sequences. Windows
UI Automation matches eight computed names and four nonempty editable values.
The authored-content, selection, nested-control, Portal and retargeting
scenarios above cover the rest of the Label contract.

The same Label and Checkbox scene renders at 100%, 125%, 150% and 200% on
independent DX12 targets and in Chromium at the corresponding device scale.
The 16 image pairs match 144 caption lines within one physical pixel and
preserve all 48 inkless captions. The measured edges allow the engines'
different antialiasing coverage. The render targets use the same native
widget tree as the interactive Label example.

Run `node reference/capture-label-content-layout.mjs` and the Release DX12
`label_content_layout` example with `SHADCN_CAPTURE=1` for each style and color
mode, then `python tools/compare_label_scale.py artifacts`. The pointer scenes
use `node reference/capture-label-pointer.mjs` and
`python tools/capture_label_pointer.py --exe <label_pointer.exe>`.
The UI Automation reproduction uses the script in the declared targets section.

[Acceptance report](screenshots/label-acceptance.json) ·
[Nova native 125%](screenshots/native-label-content-layout-nova-light-1.25.png) ·
[Nova Chromium 125%](screenshots/browser-label-content-layout-nova-light-1.25.png) ·
[Vega native 200%](screenshots/native-label-content-layout-vega-dark-2.png) ·
[Vega Chromium 200%](screenshots/browser-label-content-layout-vega-dark-2.png).
