//! Shared source skin and activation for the convenience and authored Button paths.
mod events;

use super::{
    Appearance, ButtonEvents, ButtonLayout, ButtonProps, ButtonRenderLink, ButtonSize,
    ButtonVariant, ButtonVisualState, shadow,
};
use crate::{
    bindings::Bindings,
    button_group::{ButtonGroupItem, ring_radius},
    form::FormButton,
    interaction::{ButtonAvailability, Control},
    label::LabelLink,
    motion,
    style::{Interaction, Style, button_colors},
    theme::{Mode, Theme, Tokens},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget, WidgetEventBindings},
    elements::{Rect, SvgDocument},
    input::CursorIcon,
    layout::StyleExt,
    motion::MotionPolicy,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::SemanticRole,
    text::{TextColorReading, TextColorScope, TextUnderline},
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
    pub body: Option<&'a mut Rect>,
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
    Link {
        href: &'a str,
        events: ButtonEvents,
    },
    RenderLink {
        link: &'a ButtonRenderLink<'a>,
        events: ButtonEvents,
    },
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
    inherited_ink: TextColorReading,
    events: WidgetEventBindings,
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
        let inherited_ink = ctx.text_color_reader(root.id(), TextColorScope::Ancestors)?;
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
            inherited_ink,
            events: WidgetEventBindings::default(),
        })
    }

    pub fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability.prepare(ctx)?;
        self.inherited_ink.prepare(ctx)?;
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
        let Surfaces {
            root,
            mut body,
            ring,
        } = surfaces;
        let owner = root.id();
        let direct = body.is_none();
        let Setup {
            props,
            appearance,
            group,
            authored,
        } = setup;
        let authored_name = props.accessible_name.filter(|name| !name.trim().is_empty());
        let name =
            authored_name.or_else(|| (!props.label.trim().is_empty()).then_some(props.label));
        let authored_content = authored.is_some();
        if !authored_content && name.is_none() {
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
        self.inherited_ink.prepare(ctx)?;
        let size = props.size;
        let composed = matches!(appearance, Appearance::Composed(_));
        let toolbar_focusable = match appearance {
            Appearance::Toolbar {
                focusable_when_disabled,
            } => Some(focusable_when_disabled),
            _ => None,
        };
        // A style is independent of who owns the button's activation and press transform.
        // Capture the shared policy here, keeping the two subscriptions local to this root.
        let style = props.style.map(|handle| handle.0.clone());
        let custom_colors = style
            .as_ref()
            .map(|s| s.color_dependencies())
            .unwrap_or_default();
        let custom_metrics = style
            .as_ref()
            .map(|s| s.metrics_dependencies())
            .unwrap_or_default();
        let color_style = style.clone();
        let bare_link = matches!(action, Action::Link { .. });
        let rendered_link = match &action {
            Action::RenderLink { link, .. } => Some(*link),
            _ => None,
        };
        let link = bare_link || rendered_link.is_some();
        let form =
            (!link && props.native_button && props.form.button_type != super::ButtonType::Button)
                .then_some(props.form);
        if let Some(form) = form {
            form.validate(ctx)?;
        }
        let actual_focus = StateCell::new(ctx.scene.is_focused(root.id()));
        let ink_source = self.inherited_ink.source();
        let inherited = ink_source.clone();
        let map_colors =
            move |tokens: Tokens, variant, state: Interaction, focused, expanded, invalid| {
                let mut base = button_colors(tokens, variant, state, expanded, invalid);
                // Resting Outline and Ghost have no declared foreground. Their hover and
                // expanded classes explicitly select the theme foreground.
                if matches!(variant, ButtonVariant::Outline | ButtonVariant::Ghost)
                    && !expanded
                    && (!state.hovered || state.disabled)
                    && let Some(Brush::Solid(ink)) = inherited.get_ref().as_ref()
                {
                    base.foreground = *ink;
                }
                // The bare buttonVariants recipe retains border-transparent. Button's cn removes
                // it when Outline supplies border-border. Dark and focus selectors still win.
                if bare_link
                    && variant == ButtonVariant::Outline
                    && tokens.mode == Mode::Light
                    && !state.focused
                    && !invalid
                {
                    base.border = Color::TRANSPARENT;
                }
                if let Appearance::Composed(palette) = appearance {
                    base = palette(tokens, state, invalid, base);
                }
                if let Some(style) = &color_style {
                    style.colors(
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
                    )
                } else {
                    base
                }
            };
        let convenience_edges = IconEdges {
            start: props.leading_icon.is_some(),
            end: props.trailing_icon.is_some(),
            laid_out: false,
        };
        let layout_edges = authored.clone();
        let custom_layout = style.is_some();
        let layout_style = style;
        let map_layout = move |style: Style, radius| {
            let edges = layout_edges
                .as_ref()
                .map_or(convenience_edges, StateCell::get_val);
            let base =
                ButtonLayout::from_recipe(size, style.button(size, radius), edges.start, edges.end);
            if let Some(style) = &layout_style {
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
            &gfx_ui::var::State::new(if bare_link {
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
        // A popup can render any Button on a root with its own handlers. The scoped
        // writer below replaces only this recipe's events, even on a fixed-child Button.
        self.bindings.clear();
        if !direct {
            root.drop_animations(ctx)?;
        }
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
        self.availability
            .publish_disabled(&self.bindings, &native_disabled);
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
            Action::RenderLink { link, events } => {
                root.semantic_role(SemanticRole::Button)
                    .semantic_url(link.href);
                let semantics = root.semantics_handle();
                self.bindings.on_retire(move || semantics.clear_url());
                events
            }
        };
        let handlers = events::Handlers {
            control: &self.control,
            bindings: &self.bindings,
            availability: &availability,
            bare_link,
            rendered_link: rendered_link.is_some(),
            composite: toolbar_focusable.is_some(),
            keys: props.activation_keys,
            focus: actual_focus.clone(),
            events,
        };
        let default_submitter =
            form.map(|props| FormButton::new(ctx, owner, props, disabled.clone()));
        {
            let mut writer = ctx.replace_widget_event_bindings(root, &mut self.events)?;
            handlers.install(root, &mut writer);
            if let Some(link) = rendered_link {
                let href = link.href.to_owned();
                let navigate = link.navigate.clone();
                writer.set_activation_default(move |event| {
                    if !disabled.get_val() {
                        navigate(&href, event)?;
                    }
                    Ok(())
                });
            } else if let Some(button) = default_submitter {
                writer.set_activation_default(move |event| button.activate(event));
            }
        }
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
                ink_source.dependency(),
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
        if body.is_some() {
            root.color(Color::TRANSPARENT)
                .border_widths(BorderWidths::all(0.0));
        }
        let surface = body.as_deref_mut().unwrap_or(root);
        shadow::bind(ctx, owner, &self.bindings, surface, theme, &variant_source);
        // The source bg-clip-padding excludes the transparent border from visible fill;
        // keep the full border box for layout/focus/hit testing rather than shrinking the button.
        surface
            .background_clip(gfx_ui::props::BackgroundClip::PaddingBox)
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
            root.default_width(&self.bindings.cell([m.dependency()], move || {
                let m = m.get_val();
                if m.square {
                    gfx_ui::lib::taffy::Dimension::length(m.height)
                } else {
                    gfx_ui::lib::taffy::Dimension::auto()
                }
            }));
        } else if initial_layout.square {
            root.default_width(&height);
        } else {
            root.default_width(gfx_ui::lib::taffy::Dimension::auto());
        }
        if let Some(body) = body.as_deref_mut() {
            body.height(pct(100.0))
                .width(gfx_ui::lib::taffy::Dimension::auto())
                .min_width(px(0.0))
                .flex_grow(1.0)
                .flex_direction(flex_row())
                .align_items(align_center())
                .justify_content(justify_center());
        }
        let surface = body.as_deref_mut().unwrap_or(root);
        surface.border_widths(BorderWidths::all(1.0));
        let m = metrics.clone();
        surface.gap(&self.bindings.cell([m.dependency()], move || {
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
                    owner,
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
                surface.pad_left(&padding);
            } else {
                surface.pad_right(&padding);
            }
        }
        let m = metrics.clone();
        let radius = self.bindings.cell([m.dependency()], move || {
            BorderRadius::all(m.get_val().radius)
        });
        let radius = if let Some(group) = group {
            surface.border_widths(&group.border_widths(&self.bindings, 1.0));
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
        surface.border_radius(&radius);
        if body.is_some() {
            root.border_radius(&radius);
        }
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
        body.unwrap_or(root).opacity(&opacity);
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
        // Authored content can supply the name without copying its text into ButtonProps.
        // Only the convenience Button has a fixed child set and requires a declared name.
        LabelLink::use_native_reference(
            ctx,
            root,
            !link && props.native_button,
            authored_name.is_some(),
        )?;
        let semantics = root.semantics_handle();
        semantics.set_name_from_descendant_text(authored_content);
        if let Some(name) = name {
            semantics.set_name(name);
        } else {
            semantics.clear_name();
        }
        root.semantic_invalid(&invalid);
        self.data.bind_source_expanded(props.expanded);
        if props.expanded.is_some() {
            root.semantic_expanded(&expanded);
        } else {
            root.semantics_handle().clear_expanded();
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

#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::{
        build::Widget,
        macros::component,
        testing::{settled_semantic_snapshot, with_build_context},
    };

    #[component(hierarchy:surface {ring})]
    struct DirectButtonSurface {
        #[child]
        surface: Rect,
        #[child]
        #[overlay]
        ring: Rect,
    }

    #[component(hierarchy:parent {button})]
    struct AmbientButton {
        #[child]
        parent: Rect,
        #[child]
        button: DirectButtonSurface,
    }

    #[test]
    fn reconfiguration_keeps_the_authored_handler_and_releases_only_the_old_action() {
        use crate::button::Button;
        use std::rc::Rc;

        with_build_context(|ctx| {
            let mut button = Button::build(ctx).unwrap();
            let theme = Theme::default();
            let props = ButtonProps {
                label: "Save",
                ..Default::default()
            };
            let authored = Rc::new(());
            let retained = Rc::downgrade(&authored);
            button.root.on_activated(ctx, move |_| {
                let _ = &authored;
                Ok(())
            });
            let original = Rc::new(());
            let retired = Rc::downgrade(&original);
            button
                .configure(
                    ctx,
                    &theme,
                    props,
                    ButtonEvents::new(move |_| {
                        let _ = &original;
                        Ok(())
                    }),
                )
                .unwrap();
            assert!(retired.upgrade().is_some());
            button
                .configure(ctx, &theme, props, ButtonEvents::default())
                .unwrap();
            assert!(retired.upgrade().is_none());
            assert!(retained.upgrade().is_some());
            button.root.drop_events(ctx).unwrap();
            assert!(retained.upgrade().is_none());
        });
    }

    #[test]
    fn only_resting_outline_and_ghost_inherit_the_live_ancestor_ink() {
        use gfx_ui::text::TextStyle;
        use gfx_ui::var::State;

        with_build_context(|ctx| {
            let mut scene = AmbientButton::build(ctx).unwrap();
            let theme = Theme::default();
            theme.motion.set(MotionPolicy::Instant);
            let variant = StateCell::new(ButtonVariant::Outline);
            let expanded = StateCell::new(false);
            let red = Color::rgb(174, 25, 57);
            let blue = Color::rgb(23, 75, 171);
            let style = |color| TextStyle {
                color: Some(Brush::Solid(color)),
                ..Default::default()
            };
            let ink = State::new(style(red));
            ctx.provide_text_style(scene.parent.id(), &ink).unwrap();
            let mut skin = Skin::new(ctx, &scene.button.surface, &mut scene.button.ring).unwrap();
            let applied = skin
                .configure(
                    ctx,
                    Surfaces {
                        root: &mut scene.button.surface,
                        body: None,
                        ring: &mut scene.button.ring,
                    },
                    &theme,
                    Setup {
                        props: ButtonProps {
                            label: "Browse",
                            variant_source: Some(&variant),
                            expanded: Some(&expanded),
                            ..Default::default()
                        },
                        appearance: Appearance::Recipe,
                        group: None,
                        authored: None,
                    },
                    Action::Button(ButtonEvents::default()),
                )
                .unwrap();
            let foreground = theme.tokens.get_val().foreground;
            let primary = theme.tokens.get_val().primary_foreground;
            for (recipe, ancestor, hovered, open, expected) in [
                (ButtonVariant::Outline, red, false, false, red),
                (ButtonVariant::Outline, blue, false, false, blue),
                (ButtonVariant::Outline, blue, true, false, foreground),
                (ButtonVariant::Outline, blue, false, true, foreground),
                (ButtonVariant::Ghost, red, false, false, red),
                (ButtonVariant::Ghost, red, true, false, foreground),
                (ButtonVariant::Ghost, red, false, true, foreground),
                (ButtonVariant::Default, blue, false, false, primary),
            ] {
                variant.set(recipe);
                ink.set(style(ancestor));
                expanded.set(open);
                skin.control.state.set(Interaction {
                    hovered,
                    ..Default::default()
                });
                skin.prepare(ctx).unwrap();
                settled_semantic_snapshot(scene.as_mut(), ctx, (300., 100.)).unwrap();
                assert_eq!(
                    applied.ink.get_val(),
                    expected,
                    "{recipe:?} hover={hovered} expanded={open}"
                );
            }
        });
    }

    #[test]
    fn shared_button_recipe_resolves_size_and_semantics_on_the_same_native_surface() {
        with_build_context(|ctx| {
            let mut button = DirectButtonSurface::build(ctx).unwrap();
            let id = button.surface.id();
            button.surface.automation_id("direct");
            let theme = Theme::default();
            theme.motion.set(MotionPolicy::Instant);
            let mut skin = Skin::new(ctx, &button.surface, &mut button.ring).unwrap();
            skin.configure(
                ctx,
                Surfaces {
                    root: &mut button.surface,
                    body: None,
                    ring: &mut button.ring,
                },
                &theme,
                Setup {
                    props: ButtonProps {
                        accessible_name: Some("Archive"),
                        size: ButtonSize::IconLg,
                        variant: ButtonVariant::Outline,
                        ..ButtonProps::default()
                    },
                    appearance: Appearance::Recipe,
                    group: None,
                    authored: None,
                },
                Action::Button(ButtonEvents::default()),
            )
            .unwrap();
            let snapshot = settled_semantic_snapshot(button.as_mut(), ctx, (300., 100.)).unwrap();
            let node = snapshot.unique_node_by_automation_id("direct").unwrap();
            assert_eq!(node.name.as_deref(), Some("Archive"));
            assert_eq!(node.role, SemanticRole::Button);
            let (width, height) = ctx.tree.size(id).unwrap();
            assert_eq!(width, height);
            assert!(width > 30.0);
            assert_eq!(button.id(), id);
        });
    }
}
