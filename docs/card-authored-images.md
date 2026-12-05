# Card authored images

The first-image padding rule and both image corner rules follow the effective
source tag on each direct child. The former implementation used the Rust
`CardImage` type to decide which children matched. An outer author declaration
could turn that root into a generic element and the Card would still remove its
top padding and keep the image corners.

`CardImage` remains the Rect-backed helper. Use `CardImageRender<W>` when a
caller-owned native widget paints the image. Implement `CardImageSurface` by
returning the widget's own Rect surface. The adapter uses that root for both
layout and paint, without adding an intermediate child. The application controls
the brush, size and accessible name. The example applies the recipe to an
authored `Cover` widget and switches its source tag while retaining its identity.

An existing surface can use `DataAttributes::set_source_element` with
`SourceElement::Image` to participate in the Card's structural rule. Use
`CardImageRender<W>` to apply the image corners to that surface as well. A
`SourceElement::Other` declaration removes the match. Passing `None` restores
the wrapped root's source tag. Semantic Image roles and brushes remain
independent of source tags. Hidden source elements count toward first and last
position, and children of native assembly hosts retain source order. Exhaustive
`SourceElement` matches can handle the new `Image` variant as a passive tag.

## Verification

The pinned browser renders the installed Card recipe around actual `img` and
`div` elements. Four Nova/Vega light and dark pairs cover 20 states, including
changing the cover tag at the default and smaller widths and restoring the
original composition. All 220 native layout boxes agree within 0.015 logical px.
All 200 sampled cover and corner pixels match. Tab, Space and pointer activation
work on the same retained Header action in each native window.

The [comparison record](screenshots/card-authored-image/summary.json) includes
the source and binary hashes.

- [Chromium image](screenshots/card-authored-image/browser-vega-dark-small-image.png) · [Native image](screenshots/card-authored-image/native-vega-dark-small-image.png)
- [Chromium generic element](screenshots/card-authored-image/browser-vega-dark-small-other.png) · [Native generic element](screenshots/card-authored-image/native-vega-dark-small-other.png)

```powershell
cargo build --release --locked --features dx12 --example card_authored_image
python tools/capture_card_authored_image.py --exe target/release/examples/card_authored_image.exe
```
