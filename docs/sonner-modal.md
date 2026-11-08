# Sonner in an active modal

The modal correction extends component `2e3a38b5bd740b5974f8561e05e8ac3b023a721e`.
It uses renderer `341566696f8be1f6d8e354cc4f073154df2b6bc6`, based directly on App's
accepted `4dd503b2`. Tileink `1fb6f760` and Motion `ed9807a0` are unchanged.
The unrelated Progress/locale candidate remains separate.

## Root cause

The native notification portal was painted independently above the modal, but a modal
semantic snapshot started at only one root. This excluded the notification and its
Copy/Close actions even though its pixels were visible. Granting pointer access alone
cannot make those controls accessible, and disabling modal isolation would expose the
whole background.

The renderer now supports an explicit `InteractionHandle::set_modal_branch` declaration.
Sonner declares its global notification viewport automatically. An available independent
branch joins modal pointer, focus-request and semantic domains; the modal still owns its
Tab trap, Escape, lifecycle and background isolation. No extra layout or semantic wrapper
is introduced. Unavailable ancestry still blocks a branch, and a modal opened inside a
branch continues to isolate that branch's sibling controls.

The declaration is registered once per viewport, independently of the number of notices.
Clearing it uses the shared live flags; removing the owner retires the sparse index entry.
No new notification animation, timer or task exists. The retained-widget SDK regression
checks an initially unmarked mounted root becoming a branch, then being cleared, without
changing layout topology.

## Verification

The failed-first actual DX12 scenario reported one active painted notice while the modal
snapshot omitted `sonner-failure`. The automatic failure screenshot and semantics are
preserved with the validation evidence.

`reference/capture-sonner-modal.mjs` runs the locked official Base Dialog and Sonner in
Chromium. In light and dark mode, Copy and Close remain accessible, each action works,
the dialog stays open, and background accessibility is restored only after closing the
dialog. Its frozen source hashes are checked by a Release regression.

`examples/sonner_modal.rs` uses the real native modal focus scope with actual automation
pointer clicks. The four profiles cover light/dark and both browser-style versus strict
native focus-request/pointer boundaries. It checks that only the modal and notification
are exposed, Copy is invoked once, toast Close removes the notice, and the modal remains.
This scenario tests native boundaries; App's full Chart settings form additionally checks
the actual system clipboard, outside-dismiss handling, retry and retained draft values.

The [validation report](screenshots/sonner-modal-native.json) binds the exact Git SDK pair,
test inputs, executable and browser/native evidence. The full component port and Sonner
remain in progress; this fix does not claim complete raster, assistive announcement,
all-style/icon or platform parity.
