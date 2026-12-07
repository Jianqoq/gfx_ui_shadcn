use super::super::{
    SidebarContext,
    structure::{ButtonState, Kind, Part, Scope, attributes},
};
use crate::{
    bindings::Bindings,
    button::ButtonEvents,
    checkable::ChangeDecision,
    data::SourceElement,
    dialog::{DialogAction, DialogActionState},
    interaction::Control,
    label::LabelLink,
    motion,
    theme::{FONT_FAMILY, Theme},
    tooltip::{
        Position, Side, Tooltip, TooltipActionEvents, TooltipContent, TooltipEvents, TooltipProps,
        TooltipState, TooltipTrigger, TooltipTriggerOptions, TooltipTriggerProps,
    },
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Svg, SvgDocument, Text},
    input::CursorIcon,
    interaction::{ActivationKeys, PointerEvents},
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{Dimension, LengthPercentage, Overflow},
    },
    macros::component,
    prelude::*,
    props::BorderRadius,
    semantics::{SemanticPopup, SemanticRole},
    text::{TextEllipsize, TextStyle, TextWeight, TextWrap},
    var::StateCell,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarMenuButtonSize {
    #[default]
    Default,
    Small,
    Large,
}
impl SidebarMenuButtonSize {
    fn name(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Small => "sm",
            Self::Large => "lg",
        }
    }
    fn height(self) -> f32 {
        match self {
            Self::Default => 32.0,
            Self::Small => 28.0,
            Self::Large => 48.0,
        }
    }
    pub(in crate::sidebar) fn accessory_top(self) -> f32 {
        match self {
            Self::Default => 6.0,
            Self::Small => 4.0,
            Self::Large => 10.0,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarMenuButtonVariant {
    #[default]
    Default,
    Outline,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarMenuSubButtonSize {
    Small,
    #[default]
    Medium,
}

#[derive(Clone, Copy)]
pub struct SidebarTooltip<'a> {
    pub label: &'a str,
    pub position: Position,
    pub trigger: TooltipTriggerOptions,
    /// Explicitly override the default condition of a collapsed desktop Sidebar.
    pub hidden: Option<bool>,
}
impl<'a> SidebarTooltip<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            position: Position {
                side: Side::Right,
                ..Default::default()
            },
            trigger: TooltipTriggerOptions::default(),
            hidden: None,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct SidebarMenuButtonProps<'a> {
    pub label: &'a str,
    /// Explicit accessible name, independent of the visible label.
    pub accessible_name: Option<&'a str>,
    pub icon: Option<&'a str>,
    /// Uses native link semantics and Enter activation when present. The host owns routing.
    pub href: Option<&'a str>,
    pub disabled: Option<&'a StateCell<bool>>,
    pub active: bool,
    pub active_source: Option<&'a StateCell<bool>>,
    pub expanded: Option<&'a StateCell<bool>>,
    pub size: SidebarMenuButtonSize,
    pub size_source: Option<&'a StateCell<SidebarMenuButtonSize>>,
    pub variant: SidebarMenuButtonVariant,
    pub variant_source: Option<&'a StateCell<SidebarMenuButtonVariant>>,
    pub tooltip: Option<SidebarTooltip<'a>>,
    pub provider: Option<&'a SidebarContext>,
}
#[derive(Clone, Copy, Default)]
pub struct SidebarMenuSubButtonProps<'a> {
    pub label: &'a str,
    /// Explicit accessible name, independent of the visible label.
    pub accessible_name: Option<&'a str>,
    pub icon: Option<&'a str>,
    pub href: Option<&'a str>,
    pub disabled: Option<&'a StateCell<bool>>,
    pub active: bool,
    pub active_source: Option<&'a StateCell<bool>>,
    pub size: SidebarMenuSubButtonSize,
    pub size_source: Option<&'a StateCell<SidebarMenuSubButtonSize>>,
}

/// A caller can supply typed custom content while the outer native action owns hit testing,
/// tooltip registration and focus. The default Text renders a single ellipsized label.
pub trait SidebarMenuLabel: Widget + StyleExt + 'static {
    fn set_label(&mut self, _label: &str) {}
}
impl SidebarMenuLabel for DynChildren {}
impl SidebarMenuLabel for Text {
    fn set_label(&mut self, label: &str) {
        self.text(label.to_owned()).wrap(TextWrap::None);
        self.ellipsize(TextEllipsize::End(std::num::NonZeroUsize::MIN));
    }
}

#[component(hierarchy:root {tooltip},initialize:initialize)]
pub struct SidebarMenuButton<W: SidebarMenuLabel = Text> {
    #[child]
    root: TooltipTrigger<MenuView<W>>,
    #[child]
    tooltip: Tooltip,
    #[default(TooltipState::default())]
    tooltip_state: TooltipState,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: SidebarMenuLabel> SidebarMenuButton<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn body_mut(&mut self) -> &mut W {
        &mut self.root.inner.body
    }
    pub fn surface_mut(&mut self) -> &mut Rect {
        &mut self.root.inner.surface
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: SidebarMenuButtonProps<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        let disabled = Self::disabled(&props);
        self.configure_action(
            ctx,
            theme,
            props,
            DialogActionState {
                disabled: &disabled,
                expanded: props.expanded,
                has_popup: false,
            },
            events,
        )
    }
}

impl<W: SidebarMenuLabel> DialogAction for SidebarMenuButton<W> {
    type Props<'a> = SidebarMenuButtonProps<'a>;
    fn disabled(props: &Self::Props<'_>) -> StateCell<bool> {
        props.disabled.cloned().unwrap_or_default()
    }
    fn configure_action(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: Self::Props<'_>,
        state: DialogActionState<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        let tooltip = props.tooltip.unwrap_or_else(|| SidebarTooltip::new(""));
        tooltip.position.validate()?;
        tooltip.trigger.validate()?;
        let model = props
            .provider
            .map(|provider| provider.validate(ctx))
            .transpose()?;
        if props.tooltip.is_some() && model.is_none() && tooltip.hidden.is_none() {
            return Err(anyhow::anyhow!("SidebarMenuButton's tooltip requires a SidebarProvider or an explicit visibility override").into());
        }
        self.bindings.clear();
        let unavailable = self.tooltip_state.disabled.clone();
        match (props.tooltip, tooltip.hidden, model.as_ref()) {
            (None, _, _) => unavailable.set_if_changed(true),
            (_, Some(hidden), _) => unavailable.set_if_changed(hidden),
            (_, None, Some(model)) => {
                let (open, mobile) = (model.desktop_open.clone(), model.mobile.clone());
                let hidden = self
                    .bindings
                    .cell([open.dependency(), mobile.dependency()], move || {
                        open.get_val() || mobile.get_val()
                    });
                self.bindings.watch(hidden.as_state(), move |hidden| {
                    unavailable.set_if_changed(hidden)
                });
            }
            _ => unreachable!("validated tooltip provider"),
        }
        let text = tooltip.label.to_owned();
        self.tooltip.configure::<Text, _>(
            ctx,
            theme,
            &self.tooltip_state,
            TooltipProps {
                position: tooltip.position,
                viewport: model.as_ref().map(|model| &model.viewport),
                ..Default::default()
            },
            TooltipEvents::default(),
            move |content: &mut Box<TooltipContent<Text>>, _, _| {
                content
                    .inner
                    .body
                    .text(text.clone())
                    .accessible_name(text.clone());
                Ok(())
            },
        )?;
        let mut trigger = TooltipTriggerProps::new(MenuProps {
            menu: SidebarMenuButtonProps {
                disabled: Some(state.disabled),
                expanded: state.expanded.or(props.expanded),
                ..props
            },
            sub: None,
            has_popup: state.has_popup,
        });
        trigger.options = tooltip.trigger;
        self.root.configure(
            ctx,
            theme,
            &self.tooltip.context(),
            trigger,
            TooltipActionEvents::new(move |event| {
                if let Some(callback) = &events.on_activate {
                    callback(event)?;
                }
                Ok(ChangeDecision::Accept)
            }),
        )
    }
}

#[component(hierarchy:root)]
pub struct SidebarMenuSubButton<W: SidebarMenuLabel = Text> {
    #[child]
    root: MenuView<W>,
}
impl<W: SidebarMenuLabel> SidebarMenuSubButton<W> {
    pub fn body_mut(&mut self) -> &mut W {
        &mut self.root.body
    }
    pub fn surface_mut(&mut self) -> &mut Rect {
        &mut self.root.surface
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: SidebarMenuSubButtonProps<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        let disabled = props.disabled.cloned().unwrap_or_default();
        self.root.configure_action(
            ctx,
            theme,
            MenuProps {
                menu: SidebarMenuButtonProps {
                    label: props.label,
                    accessible_name: props.accessible_name,
                    icon: props.icon,
                    href: props.href,
                    disabled: props.disabled,
                    active: props.active,
                    active_source: props.active_source,
                    ..Default::default()
                },
                sub: Some(props),
                has_popup: false,
            },
            DialogActionState {
                disabled: &disabled,
                expanded: None,
                has_popup: false,
            },
            events,
        )
    }
}

#[derive(Clone, Copy)]
struct MenuProps<'a> {
    menu: SidebarMenuButtonProps<'a>,
    sub: Option<SidebarMenuSubButtonProps<'a>>,
    has_popup: bool,
}

#[derive(Clone, Copy, PartialEq)]
struct Shape {
    height: f32,
    left: f32,
    right: f32,
}
impl motion::Value for Shape {
    type Ramp = [(f32, f32); 3];
    fn prepare(a: Self, b: Self) -> Self::Ramp {
        [(a.height, b.height), (a.left, b.left), (a.right, b.right)]
    }
    fn sample([h, l, r]: Self::Ramp, t: f32) -> Self {
        Self {
            height: f32::sample(h, t),
            left: f32::sample(l, t),
            right: f32::sample(r, t),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Paint {
    background: Color,
    foreground: Color,
    icon: Color,
    outline: Color,
    focus: Color,
}

#[component(hierarchy:root {surface {icon body}},initialize:initialize,prepare:prepare)]
struct MenuView<W: SidebarMenuLabel> {
    #[child]
    #[view_transform]
    root: Rect,
    #[child]
    #[opacity]
    surface: Rect,
    #[child]
    icon: Svg,
    #[child]
    body: W,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    availability: Option<crate::fieldset::Reading>,
    #[default(Control::default())]
    control: Control,
}
impl<W: SidebarMenuLabel> MenuView<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(
            ctx,
            self.root.as_ref(),
            Kind::MenuButton,
            "sidebar-menu-button",
        )?);
        self.availability = Some(crate::fieldset::Reading::new(ctx, self.root.as_ref())?);
        self.surface
            .width(pct(100.0))
            .height(pct(100.0))
            .min_width(px(0.0))
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.0))
            .overflow_x(Overflow::Hidden)
            .overflow_y(Overflow::Hidden)
            .clip_children(true);
        self.icon
            .width(px(16.0))
            .height(px(16.0))
            .flex_shrink(0.0)
            .exclude_from_semantics();
        self.icon.set_pointer_events(PointerEvents::None);
        self.body.min_width(px(0.0));
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability.as_ref().unwrap().prepare(ctx)?;
        self.part.as_ref().unwrap().prepare(ctx)
    }
}
impl<W: SidebarMenuLabel> DialogAction for MenuView<W> {
    type Props<'a> = MenuProps<'a>;
    fn disabled(props: &MenuProps<'_>) -> StateCell<bool> {
        props.menu.disabled.cloned().unwrap_or_default()
    }
    fn configure_action(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: MenuProps<'_>,
        state: DialogActionState<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        let p = props.menu;
        let is_sub = props.sub.is_some();
        let sub_size = props.sub.map(|sub| {
            sub.size_source
                .cloned()
                .unwrap_or_else(|| StateCell::new(sub.size))
        });
        let asset = p
            .icon
            .map(|svg| SvgDocument::parse(svg, theme.tokens.get_val().sidebar_foreground))
            .transpose()?;
        let part = self.part.as_ref().unwrap();
        let b = part.bindings();
        b.clear();
        self.root.drop_events(ctx)?;
        let disabled = self
            .availability
            .as_ref()
            .unwrap()
            .bind_control_disabled(b, state.disabled);
        let active = p
            .active_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(p.active));
        let size = p
            .size_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(p.size));
        let variant = p
            .variant_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(p.variant));
        let expanded = state.expanded.or(p.expanded).cloned();
        part.bind_source_expanded(expanded.as_ref());
        let link = is_sub || p.href.is_some();
        self.control.install_with_keys(
            self.root.as_mut(),
            ctx,
            b,
            &disabled,
            if link {
                ActivationKeys::Enter
            } else {
                ActivationKeys::EnterAndSpace
            },
        );
        // This retained root can change between a source button and an anchor.
        part.set_source_element(if link {
            SourceElement::Link
        } else {
            SourceElement::Button
        });
        let authored_name = p.accessible_name.filter(|name| !name.trim().is_empty());
        LabelLink::use_native_reference(ctx, self.root.as_mut(), !link, authored_name.is_some())?;
        self.root
            .semantic_role(if link {
                SemanticRole::Link
            } else {
                SemanticRole::Button
            })
            .semantic_url(p.href.unwrap_or_default().to_owned())
            .semantic_disabled(&disabled);
        let semantic = self.root.semantics_handle();
        semantic.set_name_from_descendant_text(p.label.is_empty());
        if let Some(name) = authored_name {
            semantic.set_name(name);
        } else if p.label.is_empty() {
            semantic.clear_name();
        } else {
            semantic.set_name_from_content(p.label);
        }
        if props.has_popup {
            semantic.set_has_popup(SemanticPopup::Dialog);
        } else {
            semantic.clear_has_popup();
        }
        if let Some(expanded) = &expanded {
            semantic.set_expanded(expanded);
        } else {
            semantic.clear_expanded();
        }
        self.root.cursor_icon(if link {
            CursorIcon::Pointer
        } else {
            CursorIcon::Default
        });
        let handle = self.root.interaction_handle();
        handle.set_focus_target(true);
        handle.set_tab_stop(true);
        handle.set_activation_target(true);
        self.root.on_activated(ctx, move |event| {
            if let Some(action) = &events.on_activate {
                action(event)?;
            }
            Ok(())
        });

        let facts = part.facts();
        let f = facts.clone();
        let s = size.clone();
        let shape = b.cell([f.dependency(), s.dependency()], move || {
            let (facts, size) = (f.get_val(), s.get_val());
            if is_sub {
                Shape {
                    height: 28.0,
                    left: 8.0,
                    right: 8.0,
                }
            } else if facts.icon() {
                let pad = if size == SidebarMenuButtonSize::Large {
                    0.0
                } else {
                    8.0
                };
                Shape {
                    height: 32.0,
                    left: pad,
                    right: pad,
                }
            } else {
                Shape {
                    height: size.height(),
                    left: 8.0,
                    right: if facts.has_action { 32.0 } else { 8.0 },
                }
            }
        });
        let policy = super::transition(b, theme, 150);
        let shape = motion::bind(ctx, self.id(), b, shape.as_state(), policy.as_state());
        let m = shape.clone();
        let f = facts.clone();
        self.root
            .width(&b.cell([f.dependency()], move || {
                if !is_sub && f.get_val().icon() {
                    Dimension::length(32.0)
                } else {
                    Dimension::percent(1.0)
                }
            }))
            .height(&b.cell([m.dependency()], move || {
                Dimension::length(m.get_val().height)
            }))
            .min_width(px(0.0))
            .flex_shrink(0.0)
            .translate(Affine::translate((if is_sub { -1.0 } else { 0.0 }, 0.0)));
        let f = facts.clone();
        self.root
            .visible(&b.cell([f.dependency()], move || !is_sub || !f.get_val().icon()));
        let m = shape.clone();
        self.surface
            .pad_left(&b.cell([m.dependency()], move || {
                LengthPercentage::length(m.get_val().left)
            }))
            .pad_right(&b.cell([shape.dependency()], move || {
                LengthPercentage::length(shape.get_val().right)
            }));
        let t = theme.tokens.clone();
        let radius = b.cell([t.dependency()], move || {
            BorderRadius::all(t.get_val().radius * 0.8)
        });
        self.root.border_radius(&radius);
        self.surface.border_radius(&radius);
        let enabled = disabled.clone();
        self.surface
            .opacity(&b.cell([enabled.dependency()], move || {
                if enabled.get_val() { 0.5 } else { 1.0 }
            }));

        let t = theme.tokens.clone();
        let a = active.clone();
        let v = variant.clone();
        let interaction = self.control.state.clone();
        let visual = b.cell(
            [
                t.dependency(),
                a.dependency(),
                v.dependency(),
                interaction.dependency(),
            ],
            move || {
                let (t, state) = (t.get_val(), interaction.get_val());
                let highlighted = a.get_val() || state.hovered || state.pressed;
                let outline = !is_sub && v.get_val() == SidebarMenuButtonVariant::Outline;
                let foreground = if highlighted {
                    t.sidebar_accent_foreground
                } else {
                    t.sidebar_foreground
                };
                Paint {
                    background: if highlighted {
                        t.sidebar_accent
                    } else if outline {
                        t.background
                    } else {
                        Color::TRANSPARENT
                    },
                    foreground,
                    icon: if is_sub {
                        t.sidebar_accent_foreground
                    } else {
                        foreground
                    },
                    outline: if outline {
                        if state.hovered {
                            t.sidebar_accent
                        } else {
                            t.sidebar_border
                        }
                    } else {
                        Color::TRANSPARENT
                    },
                    focus: if state.focused {
                        t.sidebar_ring
                    } else {
                        Color::TRANSPARENT
                    },
                }
            },
        );
        let v = visual.clone();
        self.surface
            .color(b.value([v.as_state().dependency()], move || {
                Brush::Solid(v.get_val().background)
            }));
        let v = visual.clone();
        self.surface.ring(
            1.0,
            b.value([v.as_state().dependency()], move || {
                Brush::Solid(v.get_val().outline)
            }),
        );
        let v = visual.clone();
        self.root.ring(
            2.0,
            b.value([v.as_state().dependency()], move || {
                Brush::Solid(v.get_val().focus)
            }),
        );
        let v = visual.clone();
        self.icon
            .current_color(&b.cell([v.as_state().dependency()], move || v.get_val().icon));
        self.icon.visible(asset.is_some());
        if let Some(svg) = asset {
            self.icon.document(svg);
        }
        self.body.set_label(p.label);

        let a = active.clone();
        let s = size.clone();
        let sub = sub_size.clone().unwrap_or_default();
        ctx.provide_default_text_style(
            self.body.id(),
            b.value(
                [
                    visual.as_state().dependency(),
                    a.dependency(),
                    s.dependency(),
                    sub.dependency(),
                ],
                move || {
                    let small = if is_sub {
                        sub.get_val() == SidebarMenuSubButtonSize::Small
                    } else {
                        s.get_val() == SidebarMenuButtonSize::Small
                    };
                    TextStyle {
                        family: Some(FONT_FAMILY),
                        font_size: Some(if small { 12.0 } else { 14.0 }),
                        line_height: Some((if small { 16.0 } else { 20.0 }).into()),
                        color: Some(Brush::Solid(visual.get_val().foreground)),
                        weight: Some(if !is_sub && a.get_val() {
                            TextWeight::MEDIUM
                        } else {
                            TextWeight::NORMAL
                        }),
                        ..Default::default()
                    }
                },
            ),
        )?;

        let a = active.clone();
        let s = size.clone();
        let sub = sub_size.unwrap_or_default();
        part.attributes(
            ctx,
            b.value(
                [a.dependency(), s.dependency(), sub.dependency()],
                move || {
                    let (slot, size) = if is_sub {
                        (
                            "sidebar-menu-sub-button",
                            if sub.get_val() == SidebarMenuSubButtonSize::Small {
                                "sm"
                            } else {
                                "md"
                            },
                        )
                    } else {
                        ("sidebar-menu-button", s.get_val().name())
                    };
                    attributes(slot)
                        .with("size", size)
                        .with("active", if a.get_val() { "true" } else { "false" })
                },
            )
            .as_state(),
        )?;
        if !is_sub {
            let c = self.control.state.clone();
            let button = b.cell(
                [size.dependency(), active.dependency(), c.dependency()],
                move || {
                    Scope::Button(ButtonState {
                        size: size.get_val(),
                        hovered: c.get_val().hovered,
                        active: active.get_val(),
                    })
                },
            );
            part.scope(button.as_state());
        }
        Ok(())
    }
}
