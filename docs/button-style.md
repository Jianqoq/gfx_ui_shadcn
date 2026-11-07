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
not resolve padding, size, or font metrics. The metrics method receives effective
per-side padding after the official icon rules have been applied.
Implement color_dependencies to subscribe to your own StateCell values. The
native example changes its hover color while the pointer stays over the button.
The new color uses the same Motion binding and the measured button stays fixed.

## Live application geometry

A style may read application state in `metrics` as well as `colors`. Declare those
sources in `metrics_dependencies`; they are subscribed independently from
`color_dependencies`. For example:

```rust
use gfx_ui_shadcn::{
    button::{ButtonLayout, ButtonSize, ButtonStyle},
    gfx_ui::var::{Dependency, StateCell},
};

struct RoomyButton {
    height: StateCell<f32>,
}

impl ButtonStyle for RoomyButton {
    fn metrics_dependencies(&self) -> Vec<Dependency> {
        vec![self.height.dependency()]
    }

    fn metrics(&self, _: ButtonSize, mut base: ButtonLayout) -> ButtonLayout {
        base.height = self.height.get_val();
        base.padding_left = 18.0;
        base.padding_right = 18.0;
        base.radius = 6.0;
        base
    }
}

// With button, ctx, theme, props and events in the native setup's scope:
let height = StateCell::new(40.0);
button.configure_with_style(ctx, &theme, props, events,
    RoomyButton { height: height.clone() })?;
height.set(48.0); // Updates this button; its native owner and focus survive.
```

The root cause of stale custom geometry was that the previous metrics binding
subscribed only to the theme. Application metric sources now enter that same
native binding directly. This is a root fix: no reconfiguration, widget replacement,
geometry polling or component animation clock is involved. Color-only updates do
not resolve geometry, and metric-only updates do not resolve the color recipe.
Removing or reconfiguring the native owner retires both sets of subscriptions.

[Regression tests](../tests/button_style_geometry.rs) cover live font/icon sizes,
per-side padding, square sizing, instance isolation, invalid values and recovery,
and retired bindings. The native example includes a **Toggle density** button;
its automation also checks live resizing while keyboard focus stays on the same
native Button. The source installer compiles and runs the same API from copied
component sources in an independent consumer project.

Style methods are pure calculations. Geometry values must be finite, with a
positive height, font size, and line height. Other lengths accept zero.
An invalid initial style returns an error before replacing the current
configuration. A live application or theme change that produces invalid geometry preserves the
last valid layout and reports the error through the
native frame owner. A subsequent valid update clears that error.

Native screenshots: [configured](screenshots/native-button-style-idle.png),
[hover](screenshots/native-button-style-hover.png),
[live resizing with retained keyboard focus](screenshots/native-button-style-roomy.png).

The interface currently belongs to Button. Color and layout overrides cover the
exposed fields. Other presentation details, including the shadow, opacity
transition, and press translation, follow the component recipe.
