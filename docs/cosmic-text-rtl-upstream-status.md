# Cosmic Text RTL first-word width: upstream status

Checked on 2026-11-04 against the official `pop-os/cosmic-text` repository. This is a
read-only upstream investigation: no issue or PR was created, and no dependency or
fork was adopted. The existing standalone reproduction remains in
[scroll-area.md](scroll-area.md#upstream-issue-draft-rtl-first-word-width-is-zero).

On 2026-12-08 and 2026-12-09 the official remote still advertised the same `main` revision below.
The Scroll Area RTL placement change uses the existing Taffy layout direction and
keeps the official Cosmic Text pin.

## Conclusion

The latest official `main` inspected is
[`b07cb90a872cb9fec7fea1c72d734f81907fe3ad`](https://github.com/pop-os/cosmic-text/commit/b07cb90a872cb9fec7fea1c72d734f81907fe3ad),
committed on 2026-10-27 at 14:18:25 UTC. The fresh-line/continuation ambiguity that
causes our forced-RTL Latin first-word width bug is still present in that revision.
This conclusion follows from the exact source path below, rather than from a release
number or a search-result title. The official remote branch was independently
checked with `git ls-remote`, then the standalone reproduction was rerun in Release
mode against this exact main SHA with no patches.

An existing upstream contribution, [PR #521](https://github.com/pop-os/cosmic-text/pull/521),
describes the **same underlying width-measurement bug**. It is **closed and unmerged**.
Its reproduction uses forced LTR with an opening RTL word and ellipsis, while ours
uses forced RTL with a Latin word and alignment. These differ in surface symptoms,
but both reach the same fresh-line sentinel alias in `get_glyph_start_end`.

## Source evidence at the inspected main revision

1. [`ShapeLine::layout_spans`, lines 1778–1782](https://github.com/pop-os/cosmic-text/blob/b07cb90a872cb9fec7fea1c72d734f81907fe3ad/src/shape.rs#L1778-L1782)
   still converts an absent resume point into `SpanWordGlyphPos::ZERO`.
2. [The first-word width calculation, lines 1834–1844](https://github.com/pop-os/cosmic-text/blob/b07cb90a872cb9fec7fea1c72d734f81907fe3ad/src/shape.rs#L1834-L1844)
   treats the resulting span-zero/word-zero position as a continuation and measures
   only the glyph interval returned by the shared helper.
3. [`get_glyph_start_end`, lines 1623–1640](https://github.com/pop-os/cosmic-text/blob/b07cb90a872cb9fec7fea1c72d734f81907fe3ad/src/shape.rs#L1623-L1640)
   takes a concrete position rather than an optional position. For the first word
   running against the base direction, the fresh-line zero becomes the empty
   interval `(0, 0)`. The emitted glyphs can therefore have nonzero extent even
   while their measured word width is zero.

The fresh 2026-11-04 standalone Release run against official main reproduces it:
`AAPL`, Inter 14px/24px, buffer width 200, no wrapping, forced RTL. No gfx_ui,
Scroll Area, browser or Taffy code is involved, and the dependency is unpatched.

```text
Left: rtl=true line_w=0.000000 glyphs=4 x=[-36.380859, 0.000000]
End: rtl=true line_w=0.000000 glyphs=4 x=[-36.380859, 0.000000]
Right: rtl=true line_w=0.000000 glyphs=4 x=[163.619141, 200.000000]
```

The independent probe lives in `artifacts/cosmic-rtl-main-repro`; its run log is
`artifacts/cosmic-rtl-main-2026-11-04.log`. These local artifacts are supplementary:
the self-contained reproduction is in the linked issue draft, while the exact
revision and observed output are retained here.

## Existing same-cause PR

[PR #521](https://github.com/pop-os/cosmic-text/pull/521) was opened on 2026-07-07
and closed on 2026-07-08 without merging. Its description explicitly identifies
fresh-line span-zero/word-zero aliasing, a zero first-word measurement through the
same helper, and additional overflow-range truncation. The proposed fix separates
the real traversal start from an unaliasable sentinel.

The [author's withdrawal comment](https://github.com/pop-os/cosmic-text/pull/521#issuecomment-4912311345)
attributes withdrawal to missing the PR template and the author's interpretation of
AI-assisted contribution requirements; the author says the change remains in a
downstream fork. This is **not evidence that maintainers rejected the technical
root cause or that the fix was merged elsewhere**. The PR's recorded state and
current main source establish the narrower conclusion above. The project continues
using the official dependency, as requested.

## Related reports that should not be confused with this bug

| Upstream item | Inspected status | Relationship |
| --- | --- | --- |
| [PR #514](https://github.com/pop-os/cosmic-text/pull/514) | Merged 2026-06-27 | Adds explicit buffer base direction. It includes a [partial glyph-retention fix, commit `4fe1195e`](https://github.com/pop-os/cosmic-text/commit/4fe1195e6451d6aaa3dc383895d6fd366ea9fc7b), but that guards emitted glyph ranges rather than eliminating the width-path sentinel alias. PR #521 explicitly follows up on this remaining gap. |
| [Issue #169](https://github.com/pop-os/cosmic-text/issues/169) | Closed as completed 2023-08-28 | Earlier aligned-line width including the alignment offset. Similar area, different measured-width failure. |
| [Issue #252](https://github.com/pop-os/cosmic-text/issues/252) | Open | Mixed-direction word wrapping overflows its buffer in 0.11.2. Related layout symptoms, but its report alone does not establish the same sentinel root cause. |

## Search boundary and future issue preparation

Searched official GitHub issues across open and closed states for `RTL`, `bidi`,
`alignment`, `line_w`, zero plus width, `set_direction`, `SpanWordGlyphPos`,
`get_glyph_start_end`, `521`, first word, forced, and width plus RTL. Searched PRs
across all states for RTL, right-to-left, bidi, line width, zero width,
`SpanWordGlyphPos`, `get_glyph_start_end`, and `set_direction`. None of these result
sets reached the per-query 100-result limit.

No standalone issue with our exact AAPL/alignment reproduction was found in those
searches. This is a bounded search result, not proof that no report exists under
other terminology. There is already a same-cause PR, so any future issue should
reference #521, attach the small AAPL reproduction, state the precise official
main SHA tested, and distinguish glyph emission from width measurement. Recheck
main and the PR's state immediately before posting.
