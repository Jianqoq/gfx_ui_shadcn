# Native Calendar

Calendar and CalendarDayButton are native gfx_ui components. Add their sources to a Rust
project with `cargo gfx-ui-shadcn add calendar`. Calendar accepts a live month, a live
selection, a typed date matcher and a locale. The default locale formats Gregorian
dates in English. An application can supply its own captions, day names, labels and
week rules. [Pinned shadcn source](../upstream/base/calendar.tsx) ·
[DayPicker documentation](https://daypicker.dev/docs/selection-modes)

```rust
use gfx_ui_shadcn::calendar::{CalendarDate, CalendarEvents, CalendarMode, CalendarProps, CalendarState};

let october: CalendarDate = "2025-10-01".parse()?;
let state = CalendarState::new(october);
calendar.configure(
    ctx,
    &theme,
    &state,
    CalendarProps {
        mode: CalendarMode::Range { required: false, min: 2, max: Some(14), exclude_disabled: true },
        number_of_months: 2,
        show_week_number: true,
        ..Default::default()
    },
    CalendarEvents::default(),
)?;
```

Dates use Jiff civil days. The optional time zone resolves today's date. Month navigation,
range lengths and selection operate on dates across DST changes. A controlled source
publishes through `CalendarState::controlled_month` or `controlled_selection`; the
corresponding event reports the proposal. [Jiff civil dates](https://docs.rs/jiff/0.2.38/jiff/civil/struct.Date.html)

`CalendarProps::numerals` selects a supported decimal digit system for dates, captions,
year options and displayed week numbers. IDs and dropdown values retain the underlying civil
dates. Week-number accessibility labels use the locale's own week label, as in the source.

`CalendarProps::arithmetic` accepts a `CalendarArithmetic` implementation for today's date,
month and year boundaries, range length, caption choices, week numbering and keyboard steps.
Each default method uses civil Gregorian dates. Callers can override operations and compose
them with `CalendarLocale`. The grid keeps civil date identities and at most six seven-day
rows per month. `months_in_year` supplies the month choices. Its dates must use distinct
month numbers that resolve back through `date_in_month`. A year selection resolves
through `month_in_year`. Caption options are derived from the displayed calendar year.
The month dropdown used to capture twelve labels at setup and update only their disabled states.
It now refreshes the choices when the displayed year changes and keeps option owners when their
values, names and availability stay the same. New options read the latest selected month when
they mount. A year change can leave that value unchanged, so relying on a value-change event
would let the replaced options fall back to the first month. The native `arithmetic` case checks a two-year key step
and custom week labels. The `billing-periods` case displays periods that run from the 26th
through the 25th, selects a range across a civil month boundary, and exercises both caption
selectors using the same period calendar. The `reporting-periods` case selects period 13
and checks that entering another year updates all 13 choices with the new year in their names.
Run `node reference/check-calendar-date-choices.mjs` after installing the locked fixture
dependencies to check the same date values in DayPicker.

`CalendarContext::grid()` reads the displayed months, numbered weeks and their date
modifiers from the same model as the native grid. Reserved slots remain in the snapshot
with `hidden` set. `day_at(date, display_month)` reads one instance, including when a date
appears in two months as an outside date, without allocating the entire grid.
Use `select_day_at` and `focus_day_at` to act on one displayed instance. These methods
use the active Calendar grid and reject dates that are hidden, disabled or passive.
When a date appears twice, a month's outside cell retains that month's identity in
the activation callback and native focus.

`CalendarContext::navigation_targets()` exposes live previous and next date proposals.
An unavailable step has no target. An authored toolbar can read this source and call
`previous_month` or `next_month` even when it supplies its own controls. When paging
past a date bound, the proposal follows the source callback's date and the calendar
clamps its displayed month to the bound.
`CalendarLocale::previous_month_label` and `next_month_label` receive these same proposals.
They update the accessible names of the retained native buttons, including at the range limits.
An empty custom name uses the locale's ordinary direction label.
The authored-navigation example ends in November 2025. Its last row has one date and
retains the full-width 196 px square measured in the pinned Nova fixture in Chromium.

## Native contracts

- Use `CalendarRender<DynChildren>` to supply the Calendar's native container and add
  authored children. A custom widget can implement `CalendarSurface` with its own root
  paint surface. The Calendar mounts its controls in that same owner. It keeps the
  application-defined name when `CalendarProps::accessible_name` is absent at setup.
  The focus hook belongs to the Calendar's internal body, so setup and reconfiguration
  preserve the authored root's input handlers. The `calendar_render` example checks
  the authored child, pointer activation and keyboard focus across a month change.
- `CalendarProps::month_template` accepts a `CalendarMonthTemplate` with typed native
  containers for a month and its date grid. Its callback runs after the component
  applies its layout and accessibility settings. It receives the live period and index.
  The month and grid keep their native identities across navigation. The
  `calendar_render` example supplies a custom grid fill and a live period label.
- `CalendarProps::week_template` accepts a `CalendarWeekTemplate` with an authored
  native row container. The callback receives the month and row indices and the
  live week number and date bounds. The row keeps its native role and uses the
  same template for outgoing paint during a month transition.
- `CalendarProps::layout_style` exposes the retained months, caption, dropdown frames,
  navigation surfaces, headings row and weeks through `CalendarLayoutStyle`. The callback
  runs after the recipe is applied to the surface. The controls keep their native input
  behavior. The moving and outgoing weeks use the same style. The `calendar_render`
  example checks caption paint and retains the caption and grid owners across navigation.
- `CalendarLocale::grid_label` supplies each date grid's accessible name independently
  from the visible caption. It defaults to the localized caption and uses the same numeral
  system. The `calendar_render` example checks the live authored name after changing months.
- Month navigation updates retained day slots. Native focus tracks the civil day
  separately from its slot. Keyboard navigation preserves the focused day across
  selection and transfers focus when the target moves. External month changes clear
  focus when its date leaves the grid. A root focus check runs after committed layout
  when availability or month changes require it.
- `CalendarEvents::on_day_key_down` observes key presses on the originating date, with
  native key, modifier and repeat information. Arrow, Home, End and page navigation run
  before the callback. The callback can suppress native Enter or Space activation through
  `EventCtx::prevent_keyboard_activation`. The `keys` case checks the originating date,
  Shift navigation, an ordinary function key and cancellation of selection.
- The frame reads the viewport before layout, including the first frame, and switches
  from stacked months to a row at 768 px. Absolute previous and next buttons paint
  above the caption. The space between them passes pointer targeting to the caption.
- AfterCaption places the navigation after the final caption and before its date grid.
  Previously the navigation followed the entire months container in the native tree,
  so Tab entered the date grid directly from the year select. The navigation now lives
  in the final month. The positioned months row still supplies the full visual width.
  The read-order regression checks the semantic order and the navigation's horizontal
  bounds. Chromium and twelve Windows DX12 windows cover forward and reverse Tab with
  one month, two months and a right-to-left layout. [Chromium order test](../reference/check-calendar-tab-order.mjs)
- Hidden dates preserve their grid space. Their content and accessible targets are
  absent. Empty weeks and optional rows are removed from layout and semantics.
- The visible caption and an optional footer convey polite status text without taking
  focus. Setting a Status role replaces the renderer's automatic Text semantics, so
  setting only the drawn text previously left both Windows providers empty. The month
  title now updates the existing status provider with the same localized text that is
  displayed. The dropdown caption continues to announce through its existing provider.
  [Windows UI Automation check](../tools/capture_calendar_uia.ps1) covers the two caption
  layouts, a static calendar with a footer, and retaining the provider across navigation.
  All 12 windows also emitted a UI Automation LiveRegionChanged event with the new month.
- `Calendar::footer_content()` exposes a native widget slot. While a child is committed,
  the slot supplies the footer and publishes its readable children inside the status region.
  Clearing the slot restores the `CalendarProps::footer` text. The `custom-footer` example
  demonstrates a native footer that changes with month navigation. The Windows UI Automation
  check exercises those updates on the retained text node. All four authored footer windows
  emitted a LiveRegionChanged event with the updated text.
- Static date cells use block layout. The previous flex container sized a narrow cell
  to its text line's height even after the row resolved a smaller width. The source's
  blockified cell transfers that width across the aspect ratio. Static cells now remain
  square when navigation changes the intrinsic width of the calendar.
- Day buttons reuse the Button's native activation and Motion. A reactive
  `ButtonStyle` supplies selected, range and focus colors to the same paint binding.
  The standalone `CalendarDayButton` requests actual keyboard focus when its
  authored `focused` modifier turns on, after the button has visible layout.
  It previously drew the focus ring while leaving keyboard input on the previous
  control. Each false-to-true transition requests focus once.
  The `calendar_day_button` example checks real focus, Enter and owner identity.
  Range endpoints get the primary palette from their start or end flag, matching the
  source's separate selectors for endpoints and single selection.
  Use `CalendarProps::day_button_style` or `CalendarDayButton::configure_with_style`
  to supply a typed palette. The style resolves after the built-in palette and receives
  the current date, selection modifiers and native button interaction state. Declared
  color dependencies update the paint of retained date slots without changing geometry.
  The Calendar example's `custom` case shows an authored highlight that changes on selection.
  `CalendarProps::modifiers` assigns names to `CalendarMatcher` rules. A palette can read them
  through `colors_with_modifiers`, and event handlers or authored content can read the
  active set through `CalendarContext::modifiers`. The same civil date matches the same
  names when it appears in two months. Built-in selection and availability use their
  corresponding typed inputs. The example marks a booked day with its named rule.
  `CalendarProps::day_button_content` accepts a typed native widget factory for interactive
  dates. The factory receives a reactive `CalendarDay` for each retained slot. The mounted
  visual replaces the day number while the native button supplies the date name, pointer
  target and roving focus. The `custom-days` example exercises selection and month navigation.
  The same typed widget interface supports `caption_content` for label captions and
  `week_number_content` for the optional week-number column. Caption widgets read the first
  civil day of the month. Week-number widgets read the current number and first and last dates.
  The native caption and row header continue to publish their localized names. Four Windows
  windows emitted the updated month event and exposed the new name on the same week header.
  `day_cell_content`, `weekday_content` and `week_number_header_content` apply the interface
  to passive dates and the two column-header roles. Authored visuals follow each cell's
  visibility and leave localized names on the real grid cells and headers.
  `month_dropdown_content` and `year_dropdown_content` supply native trigger visuals.
  They receive the displayed date. The trigger still uses NativeSelect's keyboard,
  pointer and popup model, including accessible names and option states. The
  `custom-dropdown` example verifies authored paint, both selectors and owner identity.
- `CalendarProps::chevrons` takes optional parsed SVG documents for left, right and down.
  The caption and navigation retain their native controls, names and icon sizes. In RTL,
  Previous displays the right-pointing document and Next displays the left-pointing one.
  The `custom-icons` and `custom-icons-rtl` cases demonstrate the mapping and dropdowns.
  [Native chevron check](../tools/compare_calendar_chevrons.py)

## Comparison

The pinned wrapper uses React DayPicker 9.8.1. The fixture installs the exact locked
date packages separately from the Rust library. Compare Nova and Vega in light and
dark themes on Windows DX12 and Chromium with `tools/compare_calendar.py`.

```powershell
npm ci --prefix reference/calendar-deps --legacy-peer-deps
node reference/capture-calendar.mjs
cargo build --release --locked --example calendar --features dx12
$env:SHADCN_CAPTURE = '1'
foreach ($style in @('nova', 'vega')) {
    $env:SHADCN_STYLE = $style
    foreach ($mode in @('light', 'dark')) {
        $env:SHADCN_MODE = $mode
        foreach ($case in @('single', 'range', 'rtl', 'dropdown', 'static')) {
            $env:SHADCN_CASE = $case
            & target/release/examples/calendar.exe
            if ($LASTEXITCODE -ne 0) { throw "Calendar capture failed" }
        }
    }
}
python tools/compare_calendar.py
```

The comparison checks date cells, selected and disabled states, names, navigation and
selection events, actual dropdown option order and availability, keyboard focus, and
layout. The 20 scenes cover 100 states and 12,492 measured bounds. The archived report
recorded ordinary geometry within 0.017578 px and static cell geometry within 2.84375 px.
The static block layout brings the latter within 0.248047 px in a replay of the same
matrix. Sampled surface colors match across 48 pairs of screenshots, and the
initial arrows pointed in the same directions. The report retains source and image hashes. [Comparison report](calendar-native.json)

The pinned DayButton updates DayPicker's logical focus but drops its DOM ref. The
browser test records both, then focuses the logical target before exercising Enter.
Native navigation transfers actual focus and keeps it through a selection update.
Native keyboard focus also remains visible on a month or year dropdown. The installed
browser dropdown class resolves to a borderless 20 px trigger with an invisible input.

Native intrinsic measurement and Chromium's rounding can yield small position and width
differences in static cells. Interactive day and grid geometry is compared separately.
The Windows capture script has a `-Touch` option. It uses Win32 touch injection in the
native Calendar window and reads the resulting accessible date labels. Eight runs cover
single selection, tapping a disabled date, tapping Next, and completing a date range.
[Capture script](../tools/capture_calendar_uia.ps1) ·
[Windows touch injection](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-injecttouchinput)

## Windows acceptance

Both exported parts are verified against the pinned Base wrapper on Windows DX12,
with the Nova and Vega recipes in light and dark. The comparison covers the
standard selection modes, keyboard navigation, right-to-left layout, dropdowns,
mouse and touch input, native accessibility, and the reduced-motion path.

CalendarRender, CalendarMonthTemplate and CalendarWeekTemplate accept application-owned
native containers. Date buttons, headings, captions and dropdown triggers expose typed
visual slots, and the visible frames accept authored styles. The standalone day button
shares the grid's date palette, native activation and accessible labeling. Its Windows
example proves keyboard focus, Enter activation and the independent range endpoint color.
The source installer builds and runs the copied component in an independent Rust project.

Native date identity and chronological ordering use Jiff civil dates. Date operations
for periods and navigation are supplied through `CalendarArithmetic`. Format and speech
rules are supplied through `CalendarLocale`. The native APIs use these typed date and
widget contracts where the browser wrapper uses JavaScript dates, DOM parts and CSS.

The verified renderer revision is `fedcbb67b4bf7aed50272432f2550b4fce1bd4cb`.

### Scope differences

- Native customization uses Jiff civil dates with typed `CalendarArithmetic` and
  `CalendarLocale`. The browser's experimental custom `DateLib` adapters are outside
  this Windows acceptance.
- The Windows touch matrix verifies selection, disabled-day behavior, Next, and range
  completion. Multi-contact gestures and hardware-specific touch input remain unverified.
- Native validation covers Windows DX12. Other renderer backends and operating systems
  need their own captures.

## Month transitions

Set `CalendarProps::animate` to enable the source's 300 ms motion. Native Motion runs a single
eased timeline for the retained month captions and the week-list offsets. The captions
crossfade and the weeks slide horizontally inside the month, with the direction reversed
under RTL. Outgoing content is drawn from the prior calendar dates and selection. It is
excluded from the focus and accessibility trees. Existing navigation buttons and the active
day slots retain their native owners.

The transition is skipped when a date owns focus, if the first displayed month has not
changed, or if the count of visible months changes. Navigation during a running transition
keeps the live month current while the existing timeline finishes. An instant theme policy
discards motion synchronously. The semantic test reads the layout tree's committed viewport
width, which is also available during offscreen frames.

The [Chromium oracle](../reference/check-calendar-motion.mjs) samples both navigation
directions with LTR and RTL at 150 ms and exercises navigation from a focused day.
The four Windows cases are `motion-ltr`, `motion-rtl`, `motion-focus` and
`motion-reduced`. They use the same native Calendar example in Nova and Vega, light and dark.
The [caption pixel check](../tools/compare_calendar_motion.py) verifies that both outgoing
and incoming text appear at the midpoint in all eight animated window captures.

![Native Nova Calendar range](screenshots/native-calendar-nova-dark-range-complete.png)
![Pinned browser Nova Calendar range](screenshots/browser-calendar-nova-dark-range-complete.png)
