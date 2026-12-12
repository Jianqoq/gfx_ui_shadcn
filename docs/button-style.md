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

## Sharing a style across composed buttons

`ButtonStyleHandle::new` accepts an application type implementing `ButtonStyle`.
Pass a reference through `ButtonProps::style` when the owner of the button is
a trigger, close control, toolbar or other component that accepts Button props.
For a `ButtonRender`, set the same field on `ButtonRenderProps::button`.

```rust
use gfx_ui_shadcn::{
    button::{ButtonProps, ButtonStyleHandle},
    dialog::DialogActionEvents,
    gfx_ui::Color,
};

// Use the RunButtonStyle above with a DialogTrigger<ButtonContent>
// and a DialogClose<Button>. The trigger's children supply its visible text.
let shared = ButtonStyleHandle::new(RunButtonStyle {
    hover: Color::rgba(37, 99, 235, 1.0),
});
let props = ButtonProps {
    style: Some(&shared),
    ..Default::default()
};
trigger.configure(ctx, &theme, &dialog.context(), props, None, DialogActionEvents::default())?;
close.configure(
    ctx, &theme, &dialog.context(),
    ButtonProps { label: "Close", ..props },
    DialogActionEvents::default(),
)?;
```

Each button retains the style when configured. The caller can drop its handle
after setup or clone it into a deferred content factory. Hover, focus, disabled
and expanded state belong to each root. A change to a shared dependency reaches
every subscribed button. Reconfiguring one button with `style: None` returns it
to the recipe and releases only its subscriptions. An explicit
`configure_with_style` argument takes precedence for that call. The original
`ButtonProps` remains copyable and reusable. Exhaustive struct literals written
before the field was added need `style: None` or `..Default::default()`.

## Implementation

The style seam sits between the official recipe and the native property bindings.
The internal composed palette resolves first and its parent keeps animation
ownership. The public style path evaluates the style against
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

Color and layout overrides cover the exposed Button fields. Other presentation
details, including the shadow, opacity transition, and press translation, follow
the component recipe.

## Rendering on an authored root

Use `ButtonRender<W>` when a caller-supplied widget is the painted and semantic root.
The widget exposes its own opacity-capable Rect through `ButtonContentSurface`.
Register the widget's activation callbacks on `render.root` before or after applying the recipe.
Use `ButtonRenderProps::button` for the recipe, `attributes` for authored data keys,
and `authored_form` for the native submitter or reset action. Typed styles are
supported through `configure_with_style`. Set `button.native_button = false` for
a custom element root.

The authored activation callbacks run first. Use `prevent_default` to cancel the form or
navigation default. Use `prevent_component_action` to skip the Button callback while keeping
the native default. Reconfiguration replaces the component's callbacks and form association
while keeping the caller's handlers and native ID. Removing the form action restores the
default that the widget already owned. Scoped event bindings give each layer its own lifetime.
The recipe shares the GFX Motion bindings used by ButtonContent.

For an anchor root, supply `ButtonRenderLink::new(href, navigate)` as `ButtonRenderProps::link`.
The surface exposes Button semantics and keeps the anchor destination. Enter and primary click
take the ordinary activation route, followed by the navigation default. Space release invokes
only the Button callback. Previously a passive key handler ran that callback inline, before
later handlers could cancel it. The scoped keyboard default now runs after all raw handlers.
`prevent_keyboard_activation` cancels the Space action in either registration order, as
verified by [the authored-root example](../examples/button_render_root.rs).
A disabled anchor can retain Tab focus and its raw pointer click
callbacks while suppressing the Button action and navigation. The navigation callback receives
the destination and the native activation context so the application can handle navigation.

## Authored Button content

Use `ButtonContent` when the control contains caller-owned native widgets. Its
`content` is a `DynChildren` surface by default. Append text, marked or sized SVGs,
and nested widgets through its handle. Static compositions can provide their own
`ButtonContentSurface` with an opacity-capable Rect root.

```rust,ignore
button.configure(
    ctx,
    &theme,
    ButtonProps {
        variant: ButtonVariant::Outline,
        ..Default::default()
    },
    ButtonEvents::default(),
)?;
button.content.handle().push_with::<Text, _>(|text, _| {
    text.text("New message".to_owned());
    Ok(())
})?;
```

The authored children are direct flex items of the painted surface. The
convenience Button and ButtonContent share the same recipe, disabled rules,
Motion, keyboard activation, focus ring and ButtonGroup behavior. The logical
root uses an explicit accessible name or label when supplied. Visible
authored text provides the fallback for ButtonContent and ButtonRender, including
styled links. Use `accessible_name` for an icon-only authored control. Set
`native_button: false` for a nonnative source root.

Use `DataAttributes` to mark `icon=inline-start` or `icon=inline-end` on a native
descendant. The marker changes its physical padding side in either layout
direction. The nearest authored direction orders the flex children. Text and
SVGs inherit the Button colors and typography defaults. SVGs can set explicit
dimensions. The Button Link recipe applies its underline to in-flow authored
text. Reconfiguration preserves the children and their event handlers.

The original fixed label and SVG slots could express only their built-in order,
and the source tag reported a button even after choosing nonnative semantics.
The shared skin now owns source identity and both paths' input and paint.
`reference/capture-button-content.mjs` records the official geometry and
key sequences. The Release DX12 `button_content` example uses those cases
with `SHADCN_STYLE=nova|vega` and `SHADCN_MODE=light|dark`.

A clickable child can own the raw native mouse capture. Previously the
Button's pressed feedback was tied to mouse events dispatched to its root,
so the child could activate correctly while the Button missed its active
translation. ButtonContent now observes the primary button transition within
its native subtree and keeps the existing Motion translation. The child's
capture, click propagation, and Button activation use the renderer's normal
dispatch.

The Button remains pressed when the held pointer leaves its bounds. Releasing
or cancelling the capture clears pointer feedback independently of Space.
Moving focus clears native-button feedback, while the nonnative root retains
its pointer feedback until release. Applying aria-disabled to the nonnative
root preserves the held paint and blocks activation. The four DX12 scenes
compare the one-pixel offset, outside release, focus transfer, and stopped
child clicks against Chromium. They also exercise native capture cancellation.

## Styling a native link

The official buttonVariants helper applies the Button recipe to an anchor. Using
Button itself would give that same element the button role and Space behavior.
`ButtonContent::configure_link` applies the size, variant, focus ring and pointer
feedback to caller-authored children while preserving the native Link role.

```rust
use gfx_ui_shadcn::button::{ButtonLinkProps, ButtonVariant};

action.configure_link(
    ctx,
    &theme,
    ButtonLinkProps {
        label: "New message",
        href: "#destination",
        variant: ButtonVariant::Outline,
        ..Default::default()
    },
    move |destination, _| navigate(destination),
)?;
```

The application owns navigation. The callback receives the destination on Enter
or completed clicks. Space does not invoke it. An empty href remains a valid
destination, and reconfiguring the same owner as a Button clears the semantic
URL. Reconfiguration validates the accessible name before retiring the previous
link. Link roots publish their source anchor identity without the data-slot
declaration added by Button. Input Group add-ons use that source tag for their
direct-child selector, so an anchor does not receive a button's negative margin.

The plain anchor originally ran navigation as a Button callback. That allowed
`prevent_component_action()` to block the destination and bypassed
`prevent_default()`. Both plain and Button-rendered anchors now register
navigation as a native default. A caller can cancel that default in
`on_activated` without suppressing observation of the click. The paired
`button_content` example checks canceled and accepted Enter and pointer
activations against the resulting Chromium fragment.

The Chromium reference applies the pinned buttonVariants helper to a literal
anchor. The DX12 example checks its layout, Tab order, link role, URL, Enter,
Space, pointer translation and callback dispatch in both styles and modes. The
link preserves the held pointer offset when focus moves to another control.
Pixel checks also cover the raw light Outline recipe. It keeps the transparent
border class that Button drops during class merging. In both Button and the
link recipe, dark Outline keeps its input-colored border during keyboard focus
and still paints the focus ring. The invalid border takes precedence.

The links' idle and focused border checks sample the actual Chromium screenshot,
including any shadow beneath transparent border paint. A separate outside-edge
sample checks the exterior halo. The renderer uses Chromium's background-aware
knockout, so the same Vega light shadow is visible through the transparent
border without changing the component recipe or layout.

[Official Button as Link](https://ui.shadcn.com/docs/components/base/button#as-link)

## Button styles in popup triggers

`DialogTrigger<Button, P>::configure_with_style` and
`PopoverTrigger<Button, P>::configure_with_style` accept the same arguments as
their ordinary `configure` methods, followed by `style: impl ButtonStyle`:

```rust,ignore
dialog_trigger.configure_with_style(
    ctx, theme, &dialog.context(), button_props, payload, events, AppButtonStyle,
)?;
popover_trigger.configure_with_style(
    ctx, theme, &popover.context(),
    PopoverTriggerProps::new(button_props), events, AppButtonStyle,
)?;
```

The style configures the existing native Button. Its effective disabled source,
managed expanded source, popup press policy, activation cancellation, payload,
focus ownership and semantic target remain in the normal trigger transaction.
Popover also retains its measured anchor and hover registration. Live color and
metrics dependencies use Button's existing bindings; all animated color targets
still pass through the same `motion::bind`. Reconfiguration or removal retires the
old style and subscriptions. Invalid initial geometry preserves the prior style,
events and trigger registration. `ButtonProps` remains `Copy`.
Window ownership is validated before evaluating any render-action props, for both
default and styled configuration.

Styling a Button after configuring its trigger used to replace the trigger's
activation and expanded bindings. Separate styled overloads only covered the
fixed-label trigger. Putting the style on Button props lets the normal trigger
or close configuration install the action and its appearance together. This
also preserves toolbar navigation and the parent-owned press transform of a
composed button. Other render actions implement `DialogAction` directly.

[Semantic regressions](../tests/composed_trigger_style.rs) cover actual Dialog and
Popover composition, open/close state, payload, disabled semantics, live theme,
color/metrics dependencies, anchor updates, rejected styles and retirement.
The [native Dialog action example](../examples/dialog_action_parity.rs) verifies
activation order and cancellation across reconfiguration with and without authored
children. See the [Windows desktop verification](dialog.md#windows-desktop-verification)
for the tested configurations.

The Button skin used to drop every event on a built-in root when replacing its recipe.
This removed caller handlers and also hid navigation handlers that depended on that
blanket cleanup. Each owner now replaces its own event bindings. Button installs one
component action after caller activation handlers. Dropdown Menu and Toolbar separately
replace their arrow-key and focus handlers so a reassigned button releases the old owner.
Native form submission and navigation remain independently cancelable defaults.

## Inherited resting ink

The source Outline and Ghost styles inherit the foreground from their ancestors
until hover or expansion supplies the theme foreground. The shared native skin
previously used the theme foreground for every state. It now observes the
ancestor color before resolving the base recipe and passes the result to the
existing Motion binding for text and SVG. Explicit variant and custom palette
colors keep their priority.

The ButtonGroupText reference scene changes the parent's color on a retained
group and checks actual native label pixels against the original Chromium
recipe. The Button regression covers live inheritance, hover, expansion and the
explicit Default variant through the shared paint source.
