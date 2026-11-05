# Message Scroller native port

Status: pending. Pinning behavior sources does not constitute a native implementation.

The Base registry wrapper imports @shadcn/react/message-scroller. The package at the same
immutable registry commit is @shadcn/react 0.3.1. Its exact Message Scroller implementation,
unit/browser/performance tests and shared use-render source are archived under
upstream/shadcn-react-0.3.1. Git blob identities and SHA-256 contents are checked before storing
and by the registry integrity checks. The existing shadcn MIT notice applies. These are
source/reference artifacts; Rust production code will not load React, JavaScript or a browser.

## Source contracts to preserve

- The headless Provider owns position, anchoring, automatic following and visibility. Root,
  Viewport, Content, Item and Button retain separate caller-composed native parts.
- Keep the four source modes distinct: following-bottom, free-scrolling, anchored-to-message
  and settling-jump. User scroll intent and programmatic scrolling have different effects.
- Preserve the three initial positions (start, end, last-anchor), optional stable message IDs,
  explicit anchor rows, prepend preservation, and visibility in source order.
- Preserve the 8px edge threshold, 64px previous-item peek and 0px default scroll margin;
  source geometry and command tests remain the behavior oracle.
- Port all three public hooks as independent native state/command accessors. Native APIs may
  use explicit window-scoped provider handles rather than React hooks or a synthetic DOM.
- Use gfx_ui::motion for temporal execution. Preserve authored button timing/easing and avoid
  a second animation clock. Programmatic scrolling and real input must remain interruptible.
- Native scroll/layout must use the official Taffy dependency. Document upstream differences
  without local fixture geometry or a maintained layout fork.
- Check geometry, IDs and state transitions before relying on pictures. Final acceptance also
  needs real input, scrollbar/overflow, prepend/streaming, native pixel and accessibility review.

The component remains pending until its working native parts and semantic/native evidence exist.
