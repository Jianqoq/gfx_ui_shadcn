//! Shared source skin and activation for the convenience and authored Button paths.
use super::{
    Appearance, ButtonEvents, ButtonLayout, ButtonProps, ButtonSize, ButtonVariant,
    ButtonVisualState, shadow,
};
use crate::{
    bindings::Bindings,
    button_group::{ButtonGroupItem, ring_radius},
    form::FormButton,
    interaction::{ButtonAvailability, Control},
    motion,
    style::{Interaction, Style, button_colors},
    theme::{Mode, Theme, Tokens},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{Rect, SvgDocument},
    input::CursorIcon,
    layout::StyleExt,
    motion::MotionPolicy,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::SemanticRole,
    text::TextUnderline,
    var::StateCell,
};
use std::cell::Cell;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct IconEdges {
    pub start: bool,
    pub end: bool,
    pub laid_out: bool,
}

pub(super) struct Surfaces<'a> {
    pub root: &'a mut Rect,
    pub body: &'a mut Rect,
    pub ring: &'a mut Rect,
}

pub(super) struct Setup<'a> {
    pub props: ButtonProps<'a>,
    pub appearance: Appearance,
    pub group: Option<&'a ButtonGroupItem>,
    pub authored: Option<StateCell<IconEdges>>,
}

pub(super) enum Action<'a> {
    Button(ButtonEvents),
    Link { href: &'a str, events: ButtonEvents },
}

pub(super) struct Applied {
    pub ink: StateCell<Color>,
    pub metrics: StateCell<ButtonLayout>,
    pub underline: StateCell<Option<TextUnderline>>,
    pub leading: Option<SvgDocument>,
    pub trailing: Option<SvgDocument>,
}

pub(super) struct Skin {
    pub bindings: Bindings,
    pub control: Control,
    data: crate::data::Provider,
    input_group: crate::input_group_context::Part,
    availability: crate::fieldset::Reading,
}

impl Skin {
    pub fn new(
        ctx: &mut BuildContext,
        root: &Rect,
        ring: &mut Rect,
    ) -> gfx_ui::errors::Result<Self> {
        ring.set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        ctx.provide_text_selection_host(
            root.id(),
            Some(gfx_ui::elements::TextSelectionHost::Button),
        )?;
        let availability = crate::fieldset::Reading::new(ctx, root)?;
        let data = crate::data::Provider::button(ctx, root)?;
        let input_group = crate::input_group_context::Part::new(
            ctx,
            root,
            crate::input_group_context::Kind::Button,
        )?;
        let control = Control::default();
        control.observe_space_cancellation(ctx, root.id())?;
        let bindings = Bindings::default();
        bindings.attach(ctx, root.id())?;
        Ok(Self {
            bindings,
            control,
            data,
            input_group,
            availability,
        })
    }

    pub fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability.prepare(ctx)?;
        self.input_group.prepare(ctx)
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        surfaces: Surfaces<'_>,
        theme: &Theme,
        setup: Setup<'_>,
        action: Action<'_>,
    ) -> gfx_ui::errors::Result<Applied> {
        let Surfaces { root, body, ring } = surfaces;
        let Setup {
            props,
            appearance,
            group,
            authored,
        } = setup;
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
        ctx.validate_owner(root.id())?;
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
        let link = matches!(action, Action::Link { .. });
        let form =
            (!link && props.native_button && props.form.button_type != super::ButtonType::Button)
                .then_some(props.form);
        if let Some(form) = form {
            form.validate(ctx)?;
        }
        let actual_focus = StateCell::new(ctx.scene.is_focused(root.id()));
        let map_colors =
            move |tokens: Tokens, variant, state: Interaction, focused, expanded, invalid| {
                let mut base = button_colors(tokens, variant, state, expanded, invalid);
                // The bare buttonVariants recipe retains border-transparent. Button's cn removes
                // it when Outline supplies border-border. Dark and focus selectors still win.
                if link
                    && variant == ButtonVariant::Outline
                    && tokens.mode == Mode::Light
                    && !state.focused
                    && !invalid
                {
                    base.border = Color::TRANSPARENT;
                }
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
        let convenience_edges = IconEdges {
            start: props.leading_icon.is_some(),
            end: props.trailing_icon.is_some(),
            laid_out: false,
        };
        let layout_edges = authored.clone();
        let custom_layout = matches!(&appearance, Appearance::Custom(_));
        let map_layout = move |style: Style, radius| {
            let edges = layout_edges
                .as_ref()
                .map_or(convenience_edges, StateCell::get_val);
            let base =
                ButtonLayout::from_recipe(size, style.button(size, radius), edges.start, edges.end);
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
        // buttonVariants supplies CSS classes. Only Button itself generates a data-slot.
        let attributes = crate::data::Attributes::default();
        self.data.bind(
            ctx,
            &gfx_ui::var::State::new(if link {
                attributes
            } else {
                attributes.with("slot", "button")
            }),
        )?;
        self.data.set_source_element(Some(if link {
            crate::data::SourceElement::Link
        } else if props.native_button {
            crate::data::SourceElement::Button
        } else {
            crate::data::SourceElement::Other
        }));
        // Authored children own their callbacks. Reconfiguration retires only this Button.
        root.drop_events(ctx)?;
        self.bindings.clear();
        root.drop_animations(ctx)?;
        // HTML buttons have a UA default cursor even inside a peer-disabled Label.
        // Store that declaration so ancestors never override an enabled nested button.
        root.cursor_icon(if link {
            CursorIcon::Pointer
        } else {
            CursorIcon::Default
        });
        let availability = ButtonAvailability::new(
            &self.bindings,
            &self.availability,
            &disabled,
            props.native_button,
            toolbar_focusable.unwrap_or(props.focusable_when_disabled),
        );
        let disabled = availability.disabled.clone();
        let native_disabled = availability.native_disabled.clone();
        let part = &self.input_group;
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
        if link {
            self.control
                .install_link(root, ctx, &self.bindings, &native_disabled);
        } else {
            self.control.install_button(
                root,
                ctx,
                &self.bindings,
                &availability,
                props.activation_keys,
                toolbar_focusable.is_some(),
            );
        }
        root.interaction_handle().set_enter_activation_repeats(true);
        let focus = actual_focus.clone();
        root.on_focused(ctx, move |_| {
            focus.set_if_changed(true);
            Ok(())
        });
        let focus = actual_focus.clone();
        root.on_blurred(ctx, move |_| {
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
                root.id(),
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
        root.color(Color::TRANSPARENT)
            .border_widths(BorderWidths::all(0.0));
        shadow::bind(ctx, root.id(), &self.bindings, body, theme, &variant_source);
        // The source bg-clip-padding excludes the transparent border from visible fill;
        // keep the full border box for layout/focus/hit testing rather than shrinking the button.
        body.background_clip(gfx_ui::props::BackgroundClip::PaddingBox)
            .color(paint(|p| p.background))
            .border_color(paint(|p| p.border));
        let p = colors.clone();
        let fg = self
            .bindings
            .cell([p.dependency()], move || p.get_val().foreground);
        ring.color(Color::TRANSPARENT)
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
                .chain(authored.iter().map(StateCell::dependency))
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
        let m = metrics.clone();
        let height = self.bindings.cell([m.dependency()], move || {
            gfx_ui::lib::taffy::Dimension::length(m.get_val().height)
        });
        root.height(&height)
            .flex_shrink(0.0)
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center());
        if custom_layout {
            let m = metrics.clone();
            root.width(&self.bindings.cell([m.dependency()], move || {
                let m = m.get_val();
                if m.square {
                    gfx_ui::lib::taffy::Dimension::length(m.height)
                } else {
                    gfx_ui::lib::taffy::Dimension::auto()
                }
            }));
        } else if initial_layout.square {
            root.width(&height);
        } else {
            root.width(gfx_ui::lib::taffy::Dimension::auto());
        }
        body.height(pct(100.0))
            .width(gfx_ui::lib::taffy::Dimension::auto())
            .min_width(px(0.0))
            .flex_grow(1.0)
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center())
            .border_widths(BorderWidths::all(1.0));
        let m = metrics.clone();
        body.gap(&self.bindings.cell([m.dependency()], move || {
            gfx_ui::lib::taffy::LengthPercentage::length(m.get_val().gap)
        }));
        let policy = authored.map(|edges| {
            let policy = theme.motion.clone();
            self.bindings
                .cell([policy.dependency(), edges.dependency()], move || {
                    if edges.get_val().laid_out {
                        policy.get_val()
                    } else {
                        MotionPolicy::Instant
                    }
                })
        });
        for (pick, leading) in [
            (
                (|m: ButtonLayout| m.padding_left) as fn(ButtonLayout) -> f32,
                true,
            ),
            (
                (|m: ButtonLayout| m.padding_right) as fn(ButtonLayout) -> f32,
                false,
            ),
        ] {
            let metric = metrics.clone();
            let target = self
                .bindings
                .cell([metric.dependency()], move || pick(metric.get_val()));
            let applied = if let Some(policy) = &policy {
                motion::bind(
                    ctx,
                    root.id(),
                    &self.bindings,
                    target.as_state(),
                    policy.as_state(),
                )
            } else {
                target.as_state().clone()
            };
            let padding = self.bindings.cell([applied.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(applied.get_val())
            });
            if leading {
                body.pad_left(&padding);
            } else {
                body.pad_right(&padding);
            }
        }
        let m = metrics.clone();
        let radius = self.bindings.cell([m.dependency()], move || {
            BorderRadius::all(m.get_val().radius)
        });
        let radius = if let Some(group) = group {
            body.border_widths(&group.border_widths(&self.bindings, 1.0));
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
        root.border_radius(&radius);
        body.border_radius(&radius);
        let state = self.control.state.clone();
        let variant = variant_source;
        let underline = self
            .bindings
            .cell([state.dependency(), variant.dependency()], move || {
                (variant.get_val() == ButtonVariant::Link
                    && state.get_val().hovered
                    && !state.get_val().disabled)
                    .then_some(underline)
            });
        ring.position(absolute())
            .inset_left(px(-3.0))
            .inset_right(px(-3.0))
            .inset_top(px(-3.0))
            .inset_bottom(px(-3.0))
            .border_widths(BorderWidths::all(3.0));
        let r = radius.clone();
        ring.border_radius(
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
            root.id(),
            &self.bindings,
            opacity_target.as_state(),
            &theme.motion,
        );
        body.opacity(&opacity);
        if composed {
            root.translate(gfx_ui::lib::peniko::kurbo::Affine::IDENTITY);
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
                root.id(),
                &self.bindings,
                shift.as_state(),
                &theme.motion,
            );
            root.translate(&self.bindings.cell([shift.dependency()], move || {
                gfx_ui::lib::peniko::kurbo::Affine::translate((0.0, f64::from(shift.get_val())))
            }));
        }
        root.accessible_name(props.accessible_name.unwrap_or(props.label))
            .semantic_invalid(&invalid);
        if props.expanded.is_some() {
            root.semantic_expanded(&expanded);
        } else {
            root.semantics_handle().clear_expanded();
        }
        let events = match action {
            Action::Button(events) => {
                root.semantic_role(SemanticRole::Button);
                events
            }
            Action::Link { href, events } => {
                root.semantic_role(SemanticRole::Link).semantic_url(href);
                let semantics = root.semantics_handle();
                self.bindings.on_retire(move || semantics.clear_url());
                events
            }
        };
        root.on_activated(ctx, move |e| {
            if let Some(callback) = &events.on_activate {
                callback(e)?;
            }
            Ok(())
        });
        if let Some(form) = form {
            let button = FormButton::new(ctx, root.id(), form, disabled);
            ctx.set_activation_default(root.id(), move |event| button.activate(event))?;
        }
        availability.install(root, &self.bindings);
        if let Some(group) = group {
            group.watch_focus(&self.bindings, &self.control.state, |state| {
                state.focused && !state.disabled
            });
        }
        Ok(Applied {
            ink: fg.as_state().clone(),
            metrics: metrics.as_state().clone(),
            underline: underline.as_state().clone(),
            leading,
            trailing,
        })
    }
}
