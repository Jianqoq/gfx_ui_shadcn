# Custom native Button styles

Pass an application-owned Rust type into Button::configure_with_style. The type
implements ButtonStyle and can override colors, metrics, or both. Each method
receives the values already resolved from the selected theme, variant, and size.

```rust
use gfx_ui_shadcn::{
    button::{ButtonEvents, ButtonProps, ButtonStyle, ButtonVisualState, ControlColors},
    gfx_ui::Color,
};

struct RunButtonStyle {
    hover: Color,
}

impl ButtonStyle for RunButtonStyle {
    fn colors(&self, state: ButtonVisualState, mut base: ControlColors) -> ControlColors {
        if state.hovered && !state.disabled {
            base.background = self.hover;
        }
        base
    }
}

// Inside the native widget's setup, with button, ctx and theme in scope.
button.configure_with_style(
    ctx,
    &theme,
    ButtonProps { label: "Run backtest", ..Default::default() },
    ButtonEvents::default(),
    RunButtonStyle { hover: Color::rgba(37, 99, 235, 1.0) },
)?;
```

The [native example](../examples/button_style.rs) also supplies pressed, focus,
and disabled colors. Its metrics method customizes height, radius, and each
horizontal padding independently, including the sides with icons.

## Implementation

The style seam sits between the official recipe and the native property bindings.
The internal composed palette resolves in the parent presentation and has
different animation ownership. The public style path evaluates the style against
the Button's live state and gives its color targets to the normal Motion
binding. This keeps color retargeting and reduced motion in the existing driver.

Actual focus and the focus-visible affordance are separate inputs. Keyboard,
pointer, accessibility, and disabled activation use the normal Button control.
The geometry source is independent of the visual state, so hover and press do
not resolve padding, size, or font metrics. The layout method receives effective
per-side padding after the official icon rules have been applied.
Implement color_dependencies to subscribe to your own StateCell values. The
native example changes its hover color while the pointer stays over the button.
The new color uses the same Motion binding and the measured button stays fixed.

Style methods are pure calculations. Geometry values must be finite, with a
positive height, font size, and line height. Other lengths accept zero.
An invalid initial style returns an error before replacing the current
configuration. A live theme change that produces invalid geometry preserves the
last valid layout and reports the error through the
native frame owner. A subsequent valid update clears that error.

The interface currently belongs to Button. Color and layout overrides cover the
exposed fields. Other presentation details, including the shadow, opacity
transition, and press translation, follow the component recipe.
