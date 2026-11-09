
# Slider native platform names and descriptions

This checkpoint composes the public Root metadata API with renderer
f67126cb962a6b6c1bbf25d0dd7756c2034452ac. Tileink remains
64a4aedbbe54dd7ea65be2029a49d9ad81fc55db and Motion remains
ed9807a0d35ecf6eb7270b73649fed67b7fce72f. Taffy and Cosmic Text remain official.
The App's separately accepted zero-value visibility pair is not changed.
At this checkpoint the isolated initial-hidden visibility correction was still
separate. The [integration follow-up](slider-visibility-integration.md) reconciles it
with this fuller implementation. App adoption still requires owner acceptance.

## Root cause and boundary

The earlier [Root checkpoint](slider-accessibility.md) correctly published independent
label and description relationships, but its actual Windows UIA capture still read
Group fallback instead of Allocation. A separate failed native-node regression found
that described_by did not materialize the description property. The older managed
UIA probe did not observe FullDescription. These common renderer defects arise because AccessKit prioritizes a direct label, and its
Windows adapter does not derive FullDescription from described_by alone.

The renderer now resolves the current converted text of declared related targets
into native label/description properties while retaining the actual target IDs.
Root explicit labels and descriptions stay on the group; only labelled_by is shared
with physical numeric inputs. No component-specific speech copy, remount, rewritten
value, extra hidden input or layout/font/data/animation recalculation is introduced.

Nine SDK regressions cover fallback priority, live description changes, clearing,
Label-role text, shared targets, Unicode/whitespace, alias/container traversal,
cycles, hidden/protected text and a 10,000-level content tree. SDK validation is
recorded in its own committed development report; actual Windows acceptance is
recorded separately here.

## Independent platform acceptance

tools/run_slider_platform.py starts only owned native examples and queries their
real Windows UIA providers. The executable digest is checked before and after every
observation. tools/compare_slider_platform.py compares Root name and FullDescription plus
each physical Slider name and FullDescription against the untouched official browser AX
tree. It rejects old or mixed executables, wrong scenes, missing/duplicate groups,
wrong input counts, fallback names, missing help and leaked group-only descriptions.
Its negative regression also rejects the archived real failing Windows capture.

The platform matrix measures the initial state of all 32 Nova/Vega light/dark
source scenes. It does not measure assistive speech or dynamic UIA phases. The
separate real native interaction matrix covers all 256 source states for raw
metadata, ordered relationships, live text, count changes, numeric values, focus,
form entries, callbacks and retained input identities. SDK tree-update tests
separately verify that a referenced text edit republishes an otherwise unchanged
owner and that clearing a relationship removes the prior derived property.

## Remaining parity gates

The native relationship contract retains ordered unique IDs. Repeating an HTML
IDREF can repeat text in Chromium's computed name and description. The independent
source fixture retains that original browser result. The platform comparator
records the difference explicitly and checks the native unique-target contract;
it never promotes that case to exact browser parity or changes a reference value.

Automatic Field association and physical label/track interaction, complete raster,
Motion, high-DPI and actual assistive-technology behavior still require acceptance.
This checkpoint does not promote Slider or any other registry entry to verified,
and does not establish complete native accessible-name equivalence.

The UIA launcher prefers the available modern PowerShell host. Its failed-first
desktop regression caught selection of a legacy powershell.exe that could not
load Get-FileHash, failing before window launch. The available modern host can
load the cmdlet in the same desktop environment.
The native component and SDK were unaffected; the regression now checks the actual
selected shell can load that required cmdlet.

The original managed probe read HelpText. That is the adapter's placeholder
property, so its empty value alone was not evidence of a description failure.
The official accesskit_windows 0.35.2 source maps native description to
UIA_FullDescriptionPropertyId (30159), and placeholder to UIA_HelpTextPropertyId.
The old managed API does not register FullDescription. The capture therefore uses
the public UIA COM property interface for actual Name, FullDescription and HelpText,
while retaining the owned-process/handle checks. The comparator separately verifies
empty placeholder help in these source scenes. A failed-first regression rejects
using matching placeholder help in place of an incorrect FullDescription.
