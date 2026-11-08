# SelectTrigger instance colors

SelectTrigger::configure_with_style(ctx, theme, context, props, style) keeps the existing source
metrics, native events, form/FieldSet behavior, focus ownership, selection and popup model.
Ordinary configure uses the same pinned default palette as before.

The instance-owned SelectTriggerStyle has two optional hooks:

- color_dependencies() declares additional application sources read by colors.
- colors(tokens, state, base) receives live Theme tokens, effective visual state and the already
  resolved official ControlColors. Return the adjusted colors.

SelectTriggerVisualState exposes mode, size, hovered, pressed, focus_visible, disabled, expanded,
invalid, read_only and placeholder. focus_visible is the keyboard affordance, not actual pointer
focus. Tokens and visual inputs are watched automatically. Extra dependencies retarget paint;
they do not recompute the trigger geometry. Hooks must be side-effect-free.

ControlColors is the same type exported by Button. ButtonStyle and SelectTriggerStyle can share
a local palette function; Button's trait and metrics have not been changed. The Select interface
passes tokens directly, so callers need no captured Theme just to recolor a hover.

```rust
use gfx_ui_shadcn::{
    select::{ControlColors, SelectTriggerStyle, SelectTriggerVisualState},
    theme::Tokens,
};

struct AppTriggerStyle;

impl SelectTriggerStyle for AppTriggerStyle {
    fn colors(
        &self,
        tokens: Tokens,
        state: SelectTriggerVisualState,
        mut base: ControlColors,
    ) -> ControlColors {
        if !state.disabled && !state.invalid && !state.focus_visible {
            base.border = tokens.border;
            if state.hovered {
                base.background = tokens.accent;
            }
        }
        base
    }
}
```

The example retains default focus/error/disabled colors. The interface intentionally also allows
applications to customize them explicitly. Existing surface_mut and chevron_mut stay available;
a separately authored content color can override inherited foreground, and the decorative arrow
retains its source muted color unless the caller styles that public part.

The native color target still runs through the existing motion::bind. There is no new event
handler, animation clock, font compensation or default light-mode hover. Reconfiguring to the
ordinary configure retires all old custom dependencies; removal retires them with the owner.

Root cause: direct surface setters cannot express a stable live palette tied to the trigger's
own hover/focus/invalid state without duplicating its controller. This extension adds the missing
paint policy at the existing resolution point, after the source recipe and before Motion.
The runnable example is [examples/select_trigger_style.rs](../examples/select_trigger_style.rs).
It verifies actual default/custom hover, live token and extra-source pixels, focus/error priority,
readonly/disabled behavior and retained identity/geometry in light and dark.

The library plus Select/FieldSet and installer suites pass 701 Release tests; formatting and strict
all-target workspace Release Clippy pass. Two actual native windows verify the painted states and
unchanged input behavior. Git-ignored official reference inputs needed by the isolated checkout
were restored only after matching the frozen SHA-256 values; no source gate was weakened.

![Native light hover](screenshots/native-select-style-light-custom-hover.png)
![Native dark hover](screenshots/native-select-style-dark-custom-hover.png)
