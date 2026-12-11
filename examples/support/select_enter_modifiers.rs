use gfx_ui_shadcn::gfx_ui::input::ModifiersState as Modifiers;

// Chromium activation on the pinned Base UI trigger and option button surfaces.
pub(super) const CASES: [(Modifiers, bool); 8] = [
    (Modifiers::empty(), true),
    (Modifiers::SHIFT, true),
    (Modifiers::CONTROL, false),
    (Modifiers::ALT, false),
    (Modifiers::SUPER, false),
    (Modifiers::CONTROL.union(Modifiers::SHIFT), false),
    (Modifiers::ALT.union(Modifiers::SHIFT), false),
    (Modifiers::SUPER.union(Modifiers::SHIFT), false),
];
