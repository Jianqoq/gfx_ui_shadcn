# Carousel

The native port follows the Base Carousel wrapper at the pinned registry revision and its
Embla Carousel 8.5.2 dependency. It provides `Carousel`, `CarouselContent`, `CarouselItem`,
`CarouselPrevious`, `CarouselNext`, and `use_carousel`. The browser dependency is installed
by the comparison fixture. The Rust crate uses gfx_ui directly.

```rust
use gfx_ui_shadcn::carousel::{
    Carousel, CarouselContent, CarouselEvents, CarouselItem, CarouselItemProps,
    CarouselOptions, CarouselOrientation, CarouselProps, CarouselState, use_carousel,
};
use gfx_ui_shadcn::gfx_ui::{build::{BuildContext, Widget}, layout::StyleExt, prelude::*};
use gfx_ui_shadcn::theme::Theme;

fn build_gallery(ctx: &mut BuildContext, theme: &Theme) -> anyhow::Result<Box<Carousel>> {
    let mut gallery = Carousel::build(ctx)?;
    let state = CarouselState::new(
        CarouselOrientation::Horizontal,
        CarouselOptions { loop_slides: true, ..Default::default() },
    );
    gallery.configure(ctx, theme, &state, CarouselProps::default(), CarouselEvents::default())?;
    gallery.root.width(px(320.));
    let api = use_carousel(&gallery);
    gallery.root.handle().push_with::<CarouselContent, _>(move |viewport, ctx| {
        viewport.configure(ctx, &api, 16.)?;
        viewport.inner.root.height(px(160.));
        let slides = viewport.inner.track.handle();
        for _ in 0..3 {
            let api = api.clone();
            slides.push_with::<CarouselItem, _>(move |slide, ctx| {
                slide.configure(ctx, &api, CarouselItemProps::default())?;
                // Append actual slide widgets to slide.root.handle().
                Ok(())
            }).map_err(anyhow::Error::new)?;
        }
        Ok(())
    })?;
    Ok(gallery)
}
```

The same API handle connects the previous and next buttons. Install the component source with
`cargo gfx-ui-shadcn add carousel`. The example scene composes the buttons and painted slide
children, and shows how to read selectedness, scroll progress, snap points, and visible slides.

## Native layout and input

- Use the actual untransformed layout to form snap groups and enforce edge containment. The
  default 16 px physical inset on slides is cancelled by the track's negative margin. The
  clipped viewport and the track therefore have distinct widths. A 320 px viewport has a
  336 px default track and a 336 px snap step.
- Publish the first API snapshot after the queued initial slides commit. This preserves a
  nonzero start index. Later size and slide changes rebuild the snap layout using the last
  selected index, clamped to the new layout. Plugins clean up before reinitialization and on
  owner retirement.
- Track transforms move the same live nodes during drag and scrolling. Window pointer
  transactions handle releases outside the clip and suppress the click after a recognized drag.
  A press inside a text field or select stays with that control. Keyboard shortcuts are scoped
  to the Carousel. Tab focus can reveal a slide.
- Windows promotes touch to mouse input and supplies the device identity on the button message.
  With that identity the first nonzero touch movement checks the slide and cross axes. A cross-first
  or overlapping contact ends the gesture. Touch uses Embla's device-specific flick factors.
- Windows UI Automation reports the role descriptions `carousel` and `slide` on the region and
  slide groups. The application's names and interaction capabilities remain independent.
- Authored Embla displacement and velocity samples become keyframes. gfx_ui Motion schedules
  playback, interpolates between the samples, and signals completion. Input event timestamps
  only measure flick velocity. A sampled position can cross its target before settling, so
  completion follows the Motion track rather than comparing position to target.
- Native options are reactive and typed. Breakpoints apply the last matching full option set.
  Native instant Motion policy also makes navigation synchronous.

## Comparison

```powershell
npm ci --prefix reference/carousel-deps --legacy-peer-deps
node reference/capture-carousel.mjs
cargo build --release --locked --example carousel --features dx12
$env:SHADCN_CAPTURE = '1'
foreach ($style in @('nova', 'vega')) {
    $env:SHADCN_STYLE = $style
    foreach ($mode in @('light', 'dark')) {
        $env:SHADCN_MODE = $mode
        foreach ($case in @('horizontal', 'grouped', 'vertical', 'rtl-loop', 'one')) {
            $env:SHADCN_CASE = $case
            & target/release/examples/carousel.exe
            if ($LASTEXITCODE -ne 0) { throw 'Carousel capture failed' }
        }
    }
}
python tools/compare_carousel.py
```

The matrix covers horizontal and vertical navigation, keyboard focus, mouse dragging, automatic
groups, resize, RTL loop wrap and the insufficient-content fallback. It compares snapped states,
visible slide indices, control states, events, geometry, sampled surface colors and chevron
directions. The 20 scenes cover 76 interaction states, 576 measured boxes, and 44 screenshot
pairs. Measured boxes and sampled surface colors match. The largest settled offset difference
is 0.000915 px. [Recorded comparison](carousel-native.json)

## Windows touch and accessibility

```powershell
node reference/capture-carousel.mjs --touch
./tools/capture_carousel_touch.ps1 -Executable target/release/examples/carousel.exe
python tools/compare_carousel.py --touch
```

The test covers 28 gestures in 12 Nova and Vega scenes in light and dark. Chromium and real
Windows touch injection agree on horizontal and vertical swipes, cross-first input, overlap during
an active drag, and gestures that start inside an editor. The test verifies foreground and
hit ownership before injection, checks foreground ownership again after each gesture, and
reads the Windows accessibility provider's role descriptions. [Recorded touch comparison](carousel-touch.json)

The native measurements use renderer `7a05e7fa86c0eacf054d11e74240ac7edfcfe6f6` and Tileink
`dee84f8d6645d22fc465317bc4f6d82e3e6ccefd`.

## Scope differences

- Browser DOM observer callbacks and plugin objects map to native layout commits and a typed
  plugin lifecycle. The comparison covers the established native event and interaction paths.
- The reference keeps the pinned Nova/Vega source's physical spacing and chevrons. The browser
  installer's optional RTL class rewrite is outside this source comparison.
- Windows DX12 is the native acceptance platform. Other display backends, touch hardware and
  all intermediate fling trajectories need separate measurements.

![Native Nova carousel after dragging](screenshots/native-carousel-nova-light-horizontal-drag.png)
