//! Base Button: native semantic activation and official visual state recipes.
mod appearance;
mod shadow;
pub use crate::style::{ControlColors, Size as ButtonSize, Variant as ButtonVariant};
use crate::{
    bindings::Bindings,
    button_group::{ButtonGroupItem, ButtonGroupMember, ring_radius},
    interaction::{ButtonAvailability, Control},
    motion,
    style::{Interaction, Style, button_colors},
    theme::{FONT_FAMILY, Theme, Tokens},
};
pub use appearance::{ButtonLayout, ButtonStyle, ButtonVisualState};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{Rect, Svg, SvgDocument, Text},
    interaction::component_event::Activated,
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    scene::event_ctx::EventCtx,
    semantics::SemanticRole,
    text::{TextAlign, TextUnderline, TextWeight, TextWrap},
    var::StateCell,
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy)]
pub struct ButtonProps<'a> {
    pub label: &'a str,
    pub variant: ButtonVariant,
    /// Reactive recipe selection without rebuilding the button or retiring focus.
    pub variant_source: Option<&'a StateCell<ButtonVariant>>,
    pub activation_keys: gfx_ui::interaction::ActivationKeys,
    pub size: ButtonSize,
    pub disabled: Option<&'a StateCell<bool>>,
    pub invalid: Option<&'a StateCell<bool>>,
    pub expanded: Option<&'a StateCell<bool>>,
    pub leading_icon: Option<&'a str>,
    pub trailing_icon: Option<&'a str>,
    pub accessible_name: Option<&'a str>,
    pub has_popup: bool,
    /// A custom nonnative root exposes aria-disabled and does not inherit HTML FieldSet disability.
    pub native_button: bool,
    /// Keep a disabled button eligible for Tab and programmatic focus.
    pub focusable_when_disabled: bool,
}

impl Default for ButtonProps<'_> {
    fn default() -> Self {
        Self {
            label: "",
            variant: ButtonVariant::default(),
            variant_source: None,
            activation_keys: gfx_ui::interaction::ActivationKeys::default(),
            size: ButtonSize::default(),
            disabled: None,
            invalid: None,
            expanded: None,
            leading_icon: None,
            trailing_icon: None,
            accessible_name: None,
            has_popup: false,
            native_button: true,
            focusable_when_disabled: false,
        }
    }
}

pub(crate) type ButtonPalette = fn(Tokens, Interaction, bool, ControlColors) -> ControlColors;

#[derive(Clone)]
enum Appearance {
    Recipe,
    Toolbar { focusable_when_disabled: bool },
    Composed(ButtonPalette),
    Custom(Rc<dyn ButtonStyle>),
}
pub type ButtonHandler = Rc<dyn Fn(&mut EventCtx<Activated>) -> anyhow::Result<()>>;
#[derive(Default)]
pub struct ButtonEvents {
    pub on_activate: Option<ButtonHandler>,
}
impl ButtonEvents {
    pub fn new(f: impl Fn(&mut EventCtx<Activated>) -> anyhow::Result<()> + 'static) -> Self {
        Self {
            on_activate: Some(Rc::new(f)),
        }
    }
}
#[component(hierarchy:root {surface {leading label trailing} ring},initialize:initialize,prepare:prepare)]
pub struct Button {
    #[child]
    pub root: Rect,
    // Opacity applies to the surface, while the external ring keeps its full extent.
    #[child]
    #[opacity]
    pub surface: Rect,
    #[child]
    pub leading: Svg,
    #[child]
    pub label: Text,
    #[child]
    pub trailing: Svg,
    #[child]
    #[overlay]
    pub(crate) ring: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(Control::default())]
    control: Control,
    #[default(None)]
    data: Option<crate::data::Provider>,
    #[default(None)]
    group: Option<ButtonGroupItem>,
    #[default(None)]
    input_group: Option<crate::input_group_context::Part>,
    #[default(None)]
    availability: Option<crate::fieldset::Reading>,
}
impl Button {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        // A CSS focus ring has no hit node; keep glyphs and the real button as input targets.
        self.ring
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        ctx.provide_text_selection_host(
            self.root.id(),
            Some(gfx_ui::elements::TextSelectionHost::Button),
        )?;
        self.availability = Some(crate::fieldset::Reading::new(ctx, self.root.as_ref())?);
        self.data = Some(crate::data::Provider::button(ctx, self.root.as_ref())?);
        self.input_group = Some(crate::input_group_context::Part::new(
            ctx,
            self.root.as_ref(),
            crate::input_group_context::Kind::Button,
        )?);
        self.control
            .observe_space_cancellation(ctx, self.root.id())?;
        self.bindings.attach(ctx, self.id())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability.as_ref().unwrap().prepare(ctx)?;
        self.input_group.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ButtonProps<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_appearance(ctx, theme, props, events, Appearance::Recipe)
            .map(|_| ())
    }

    /// Configure a custom style while retaining native activation, focus and Motion.
    pub fn configure_with_style(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ButtonProps<'_>,
        events: ButtonEvents,
        style: impl ButtonStyle,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_appearance(
            ctx,
            theme,
            props,
            events,
            Appearance::Custom(Rc::new(style)),
        )
        .map(|_| ())
    }

    /// A composed button supplies its CSS palette and owns the outer press transform.
    pub(crate) fn configure_with_palette(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ButtonProps<'_>,
        events: ButtonEvents,
        palette: Option<ButtonPalette>,
    ) -> gfx_ui::errors::Result<Control> {
        self.configure_appearance(
            ctx,
            theme,
            props,
            events,
            palette.map_or(Appearance::Recipe, Appearance::Composed),
        )
    }

    pub(crate) fn configure_toolbar(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ButtonProps<'_>,
        events: ButtonEvents,
        focusable_when_disabled: bool,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_appearance(
            ctx,
            theme,
            props,
            events,
            Appearance::Toolbar {
                focusable_when_disabled,
            },
        )
        .map(|_| ())
    }

    fn configure_appearance(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ButtonProps<'_>,
        events: ButtonEvents,
        appearance: Appearance,
    ) -> gfx_ui::errors::Result<Control> {
        if props.label.trim().is_empty()
            && props.accessible_name.is_none_or(|s| s.trim().is_empty())
        {
            return Err(anyhow::anyhow!("An icon-only Button requires an accessible name").into());
        }
        let disabled = props
            .disabled
            .cloned()
            .unwrap_or_else(|| StateCell::new(false));
        let invalid = props
            .invalid
            .cloned()
            .unwrap_or_else(|| StateCell::new(false));
        let expanded = props
            .expanded
            .cloned()
            .unwrap_or_else(|| StateCell::new(false));
        let variant_source = props
            .variant_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.variant));
        ctx.validate_owner(self.id())?;
        let size = props.size;
        let composed = matches!(appearance, Appearance::Composed(_));
        let toolbar_focusable = match appearance {
            Appearance::Toolbar {
                focusable_when_disabled,
            } => Some(focusable_when_disabled),
            _ => None,
        };
        let custom_colors = match &appearance {
            Appearance::Custom(style) => style.color_dependencies(),
            _ => Vec::new(),
        };
        let custom_metrics = match &appearance {
            Appearance::Custom(style) => style.metrics_dependencies(),
            _ => Vec::new(),
        };
        let color_style = appearance.clone();
        let actual_focus = StateCell::new(ctx.scene.is_focused(self.id()));
        let map_colors =
            move |tokens: Tokens, variant, state: Interaction, focused, expanded, invalid| {
                let base = button_colors(tokens, variant, state, expanded, invalid);
                match &color_style {
                    Appearance::Recipe | Appearance::Toolbar { .. } => base,
                    Appearance::Composed(palette) => palette(tokens, state, invalid, base),
                    Appearance::Custom(style) => style.colors(
                        ButtonVisualState {
                            variant,
                            size,
                            mode: tokens.mode,
                            hovered: state.hovered,
                            pressed: state.pressed,
                            focused,
                            focus_visible: state.focused,
                            disabled: state.disabled,
                            expanded,
                            invalid,
                        },
                        base,
                    ),
                }
            };
        let leading_icon = props.leading_icon.is_some();
        let trailing_icon = props.trailing_icon.is_some();
        let custom_layout = matches!(&appearance, Appearance::Custom(_));
        let map_layout = move |style: Style, radius| {
            let base = ButtonLayout::from_recipe(
                size,
                style.button(size, radius),
                leading_icon,
                trailing_icon,
            );
            if let Appearance::Custom(style) = &appearance {
                style.metrics(size, base)
            } else {
                base
            }
        };
        let initial_layout = map_layout(theme.style.get_val(), theme.tokens.get_val().radius);
        if custom_layout {
            initial_layout.validate()?;
        }
        let initial = map_colors(
            theme.tokens.get_val(),
            variant_source.get_val(),
            self.control.state.get_val(),
            actual_focus.get_val(),
            expanded.get_val(),
            invalid.get_val(),
        );
        // Validate every asset before retiring the current model: a failed second icon is atomic.
        let leading = props
            .leading_icon
            .map(|s| SvgDocument::parse(s, initial.foreground))
            .transpose()?;
        let trailing = props
            .trailing_icon
            .map(|s| SvgDocument::parse(s, initial.foreground))
            .transpose()?;
        let underline = TextUnderline::new(4.0, 1.0).map_err(anyhow::Error::new)?;
        // Source Button emits data-slot only; its size variant is a class, not data-size.
        self.data.as_ref().unwrap().bind(
            ctx,
            &gfx_ui::var::State::new(crate::data::Attributes::default().with("slot", "button")),
        )?;
        self.drop_events(ctx)?;
        self.bindings.clear();
        self.drop_animations(ctx)?;
        // HTML buttons have a UA default cursor even inside a peer-disabled Label.
        // Store that declaration so ancestors never override an enabled nested button.
        self.root.cursor_icon(gfx_ui::input::CursorIcon::Default);
        let availability = ButtonAvailability::new(
            &self.bindings,
            self.availability.as_ref().unwrap(),
            &disabled,
            props.native_button,
            toolbar_focusable.unwrap_or(props.focusable_when_disabled),
        );
        let disabled = availability.disabled.clone();
        let native_disabled = availability.native_disabled.clone();
        let part = self.input_group.as_ref().unwrap();
        part.bindings.clear();
        let d = disabled.clone();
        let i = invalid.clone();
        let f = actual_focus.clone();
        let scope = part.bindings.cell(
            [d.dependency(), i.dependency(), f.dependency()],
            move || crate::input_group_context::Scope {
                disabled: d.get_val(),
                invalid: i.get_val(),
                focused: f.get_val() && !d.get_val(),
                ..Default::default()
            },
        );
        part.bind_scope_source(scope.as_state());
        self.control.install_button(
            self.root.as_mut(),
            ctx,
            &self.bindings,
            &availability,
            props.activation_keys,
            toolbar_focusable.is_some(),
        );
        self.root
            .interaction_handle()
            .set_enter_activation_repeats(true);
        let focus = actual_focus.clone();
        self.root.on_focused(ctx, move |_| {
            focus.set_if_changed(true);
            Ok(())
        });
        let focus = actual_focus.clone();
        self.root.on_blurred(ctx, move |_| {
            focus.set_if_changed(false);
            Ok(())
        });
        let tokens = theme.tokens.clone();
        let state = self.control.state.clone();
        let variant = variant_source.clone();
        let invalid_source = invalid.clone();
        let expanded_source = expanded.clone();
        let target = self.bindings.cell(
            [
                tokens.dependency(),
                state.dependency(),
                variant_source.dependency(),
                invalid.dependency(),
                expanded.dependency(),
                actual_focus.dependency(),
            ]
            .into_iter()
            .chain(custom_colors),
            move || {
                map_colors(
                    tokens.get_val(),
                    variant.get_val(),
                    state.get_val(),
                    actual_focus.get_val(),
                    expanded_source.get_val(),
                    invalid_source.get_val(),
                )
            },
        );
        let colors = if composed {
            target.as_state().clone()
        } else {
            motion::bind(
                ctx,
                self.id(),
                &self.bindings,
                target.as_state(),
                &theme.motion,
            )
        };
        let paint = |pick: fn(crate::style::ControlColors) -> Color| {
            let p = colors.clone();
            self.bindings
                .value([p.dependency()], move || Brush::Solid(pick(p.get_val())))
        };
        self.root
            .color(Color::TRANSPARENT)
            .border_widths(BorderWidths::all(0.0));
        shadow::bind(
            ctx,
            self.id(),
            &self.bindings,
            &mut self.surface,
            theme,
            &variant_source,
        );
        // The source bg-clip-padding excludes the transparent border from visible fill;
        // keep the full border box for layout/focus/hit testing rather than shrinking the button.
        self.surface
            .background_clip(gfx_ui::props::BackgroundClip::PaddingBox)
            .color(paint(|p| p.background))
            .border_color(paint(|p| p.border));
        self.label.color(paint(|p| p.foreground));
        let p = colors.clone();
        let fg = self
            .bindings
            .cell([p.dependency()], move || p.get_val().foreground);
        self.leading.current_color(&fg);
        self.trailing.current_color(&fg);
        self.ring
            .color(Color::TRANSPARENT)
            .border_color(paint(|p| p.ring));
        let tokens = theme.tokens.clone();
        let style = theme.style.clone();
        let reporter = custom_layout.then(|| ctx.error_reporter());
        let last = Cell::new(initial_layout);
        // Geometry previously listened only to the theme. Application-owned metric sources
        // must participate here; subscribing them to colors left layout stale or reshaped on hover.
        let metrics = self.bindings.cell(
            [tokens.dependency(), style.dependency()]
                .into_iter()
                .chain(custom_metrics),
            move || {
                let next = map_layout(style.get_val(), tokens.get_val().radius);
                if let Some(reporter) = &reporter {
                    // Reject malformed live geometry before it reaches Taffy. Preserve the
                    // last valid layout and withdraw this owner's error on recovery.
                    if let Err(error) = next.validate() {
                        reporter.report(error);
                        return last.get();
                    }
                    reporter.clear();
                    last.set(next);
                }
                next
            },
        );
        let metric = |pick: fn(ButtonLayout) -> f32| {
            let m = metrics.clone();
            self.bindings
                .cell([m.dependency()], move || pick(m.get_val()))
        };
        let m = metrics.clone();
        let height = self.bindings.cell([m.dependency()], move || {
            gfx_ui::lib::taffy::Dimension::length(m.get_val().height)
        });
        self.root
            .height(&height)
            .flex_shrink(0.0)
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center());
        if custom_layout {
            let m = metrics.clone();
            self.root
                .width(&self.bindings.cell([m.dependency()], move || {
                    let m = m.get_val();
                    if m.square {
                        gfx_ui::lib::taffy::Dimension::length(m.height)
                    } else {
                        gfx_ui::lib::taffy::Dimension::auto()
                    }
                }));
        } else if initial_layout.square {
            self.root.width(&height);
        } else {
            self.root.width(gfx_ui::lib::taffy::Dimension::auto());
        }
        self.surface
            .height(pct(100.0))
            .width(gfx_ui::lib::taffy::Dimension::auto())
            .min_width(px(0.0))
            .flex_grow(1.0)
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center())
            .border_widths(BorderWidths::all(1.0));
        let m = metrics.clone();
        self.surface
            .gap(&self.bindings.cell([m.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(m.get_val().gap)
            }));
        let m = metrics.clone();
        self.surface
            .pad_left(&self.bindings.cell([m.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(m.get_val().padding_left)
            }));
        let m = metrics.clone();
        self.surface
            .pad_right(&self.bindings.cell([m.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(m.get_val().padding_right)
            }));
        let m = metrics.clone();
        let radius = self.bindings.cell([m.dependency()], move || {
            BorderRadius::all(m.get_val().radius)
        });
        let radius = if let Some(group) = &self.group {
            self.surface
                .border_widths(&group.border_widths(&self.bindings, 1.0));
            group.radius(
                &self.bindings,
                &radius,
                matches!(
                    size,
                    ButtonSize::Xs | ButtonSize::Sm | ButtonSize::IconXs | ButtonSize::IconSm
                ),
            )
        } else {
            radius
        };
        self.root.border_radius(&radius);
        self.surface.border_radius(&radius);
        self.label
            .text(props.label.to_owned())
            .font_size(&metric(|m| m.font))
            .line_height(&metric(|m| m.line))
            .weight(TextWeight::MEDIUM)
            .family(FONT_FAMILY)
            .align(TextAlign::Center)
            .min_width(px(0.0));
        self.label.wrap(TextWrap::None);
        self.label.visible(!props.label.is_empty());
        let state = self.control.state.clone();
        let variant = variant_source;
        self.label.underline(&self.bindings.cell(
            [state.dependency(), variant.dependency()],
            move || {
                (variant.get_val() == ButtonVariant::Link
                    && state.get_val().hovered
                    && !state.get_val().disabled)
                    .then_some(underline)
            },
        ));
        for (icon, document) in [(&mut self.leading, leading), (&mut self.trailing, trailing)] {
            let m = metrics.clone();
            let icon_size = self.bindings.cell([m.dependency()], move || {
                gfx_ui::lib::taffy::Dimension::length(m.get_val().icon)
            });
            icon.visible(document.is_some())
                .width(&icon_size)
                .height(&icon_size)
                .flex_shrink(0.0);
            if let Some(document) = document {
                icon.document(document);
            }
        }
        self.ring
            .position(absolute())
            .inset_left(px(-3.0))
            .inset_right(px(-3.0))
            .inset_top(px(-3.0))
            .inset_bottom(px(-3.0))
            .border_widths(BorderWidths::all(3.0));
        let r = radius.clone();
        self.ring.border_radius(
            &self
                .bindings
                .cell([r.dependency()], move || ring_radius(r.get_val())),
        );
        // CSS :disabled opacity applies only to natively disabled controls. Toolbar buttons
        // that keep focus expose aria-disabled while retaining their normal text contrast.
        let disabled_source = native_disabled;
        let opacity_target = self.bindings.cell([disabled_source.dependency()], move || {
            if disabled_source.get_val() { 0.5 } else { 1.0 }
        });
        let opacity = motion::bind(
            ctx,
            self.id(),
            &self.bindings,
            opacity_target.as_state(),
            &theme.motion,
        );
        self.surface.opacity(&opacity);
        if composed {
            self.root
                .translate(gfx_ui::lib::peniko::kurbo::Affine::IDENTITY);
        } else {
            let state = self.control.state.clone();
            let has_popup = props.has_popup;
            let shift = self.bindings.cell([state.dependency()], move || {
                if state.get_val().pressed && !state.get_val().disabled && !has_popup {
                    1.0
                } else {
                    0.0
                }
            });
            let shift = motion::bind(
                ctx,
                self.id(),
                &self.bindings,
                shift.as_state(),
                &theme.motion,
            );
            self.root
                .translate(&self.bindings.cell([shift.dependency()], move || {
                    gfx_ui::lib::peniko::kurbo::Affine::translate((0.0, f64::from(shift.get_val())))
                }));
        }
        self.root
            .semantic_role(SemanticRole::Button)
            .accessible_name(props.accessible_name.unwrap_or(props.label))
            .semantic_invalid(&invalid);
        if props.expanded.is_some() {
            self.root.semantic_expanded(&expanded);
        } else {
            self.root.semantics_handle().clear_expanded();
        }
        let callback = events.on_activate;
        self.root.on_activated(ctx, move |e| {
            if let Some(callback) = &callback {
                callback(e)?;
            }
            Ok(())
        });
        availability.install(self.root.as_mut(), &self.bindings);
        if let Some(group) = &self.group {
            group.watch_focus(&self.bindings, &self.control.state, |state| {
                state.focused && !state.disabled
            });
        }
        Ok(self.control.clone())
    }
}
impl ButtonGroupMember for Button {
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        self.group = Some(item);
    }
    fn manages_group_focus() -> bool {
        true
    }
}
