//! Base Button: native semantic activation and official visual state recipes.
mod appearance;
mod content;
mod render;
mod shadow;
mod skin;
pub use crate::authored_link::AuthoredLink as ButtonRenderLink;
pub use crate::form::{ButtonFormProps, ButtonType};
pub use crate::style::{ControlColors, Size as ButtonSize, Variant as ButtonVariant};
use crate::{
    button_group::{ButtonGroupItem, ButtonGroupMember},
    interaction::Control,
    style::Interaction,
    theme::{FONT_FAMILY, Theme, Tokens},
};
pub use appearance::{ButtonLayout, ButtonStyle, ButtonVisualState};
pub use content::{ButtonContent, ButtonContentSurface, ButtonLinkProps};
use gfx_ui::{
    Brush,
    build::BuildContext,
    elements::{Rect, Svg, Text},
    interaction::component_event::Activated,
    layout::StyleExt,
    macros::component,
    prelude::*,
    scene::event_ctx::EventCtx,
    text::{TextAlign, TextWeight, TextWrap},
    var::StateCell,
};
pub use render::{ButtonRender, ButtonRenderProps};
use std::rc::Rc;

/// A reusable application style. Each configured Button subscribes with its own live state.
#[derive(Clone)]
pub struct ButtonStyleHandle(Rc<dyn ButtonStyle>);

impl ButtonStyleHandle {
    pub fn new(style: impl ButtonStyle) -> Self {
        Self(Rc::new(style))
    }
}

#[derive(Clone, Copy)]
pub struct ButtonProps<'a> {
    pub label: &'a str,
    pub variant: ButtonVariant,
    /// Reactive recipe selection without rebuilding the button or retiring focus.
    pub variant_source: Option<&'a StateCell<ButtonVariant>>,
    /// The skin retains the style after configuration. An explicit configure_with_style wins.
    pub style: Option<&'a ButtonStyleHandle>,
    pub activation_keys: gfx_ui::interaction::ActivationKeys,
    pub size: ButtonSize,
    pub disabled: Option<&'a StateCell<bool>>,
    pub invalid: Option<&'a StateCell<bool>>,
    pub expanded: Option<&'a StateCell<bool>>,
    pub leading_icon: Option<&'a str>,
    pub trailing_icon: Option<&'a str>,
    pub accessible_name: Option<&'a str>,
    pub has_popup: bool,
    pub form: ButtonFormProps<'a>,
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
            style: None,
            activation_keys: gfx_ui::interaction::ActivationKeys::default(),
            size: ButtonSize::default(),
            disabled: None,
            invalid: None,
            expanded: None,
            leading_icon: None,
            trailing_icon: None,
            accessible_name: None,
            has_popup: false,
            form: ButtonFormProps::default(),
            native_button: true,
            focusable_when_disabled: false,
        }
    }
}

pub(crate) type ButtonPalette = fn(Tokens, Interaction, bool, ControlColors) -> ControlColors;

#[derive(Clone, Copy)]
enum Appearance {
    Recipe,
    Toolbar { focusable_when_disabled: bool },
    Composed(ButtonPalette),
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
    #[default(None)]
    skin: Option<skin::Skin>,
    #[default(None)]
    group: Option<ButtonGroupItem>,
}
impl Button {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.skin = Some(skin::Skin::new(ctx, &self.root, &mut self.ring)?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.skin.as_mut().unwrap().prepare(ctx)
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ButtonProps<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_appearance(
            ctx,
            theme,
            props,
            skin::Action::Button(events),
            Appearance::Recipe,
        )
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
        self.configure(
            ctx,
            theme,
            ButtonProps {
                style: Some(&ButtonStyleHandle::new(style)),
                ..props
            },
            events,
        )
    }

    pub(crate) fn configure_anchor(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        mut props: ButtonProps<'_>,
        link: Option<&ButtonRenderLink<'_>>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        props.native_button = false;
        let action = match link {
            Some(link) => skin::Action::RenderLink { link, events },
            None => skin::Action::Button(events),
        };
        self.configure_appearance(ctx, theme, props, action, Appearance::Recipe)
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
            skin::Action::Button(events),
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
            skin::Action::Button(events),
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
        action: skin::Action<'_>,
        appearance: Appearance,
    ) -> gfx_ui::errors::Result<Control> {
        let skin = self.skin.as_mut().unwrap();
        let applied = skin.configure(
            ctx,
            skin::Surfaces {
                root: &mut self.root,
                body: Some(&mut self.surface),
                ring: &mut self.ring,
            },
            theme,
            skin::Setup {
                props,
                appearance,
                group: self.group.as_ref(),
                authored: None,
            },
            action,
        )?;
        let scope = &skin.bindings;
        let metric = |pick: fn(ButtonLayout) -> f32| {
            let metrics = applied.metrics.clone();
            scope.cell([metrics.dependency()], move || pick(metrics.get_val()))
        };
        let ink = applied.ink.clone();
        self.label
            .text(props.label.to_owned())
            .font_size(&metric(|m| m.font))
            .line_height(&metric(|m| m.line))
            .weight(TextWeight::MEDIUM)
            .family(FONT_FAMILY)
            .align(TextAlign::Center)
            .min_width(px(0.0))
            .color(scope.value([ink.dependency()], move || Brush::Solid(ink.get_val())))
            .underline(&applied.underline);
        self.label.wrap(TextWrap::None);
        self.label.visible(!props.label.is_empty());
        let metrics = applied.metrics.clone();
        let icon_size = scope.cell([metrics.dependency()], move || {
            gfx_ui::lib::taffy::Dimension::length(metrics.get_val().icon)
        });
        for (icon, document) in [
            (&mut self.leading, applied.leading),
            (&mut self.trailing, applied.trailing),
        ] {
            icon.visible(document.is_some())
                .width(&icon_size)
                .height(&icon_size)
                .flex_shrink(0.0)
                .current_color(&applied.ink);
            if let Some(document) = document {
                icon.document(document);
            }
        }
        Ok(skin.control.clone())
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

#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::build::Widget;

    #[test]
    fn button_source_tag_tracks_the_authored_native_button_choice() {
        gfx_ui::testing::with_build_context(|ctx| {
            let mut button = Button::build(ctx).unwrap();
            let theme = Theme::default();
            let redraw = button.get_base().get_redraw_signal();
            let data = crate::data::Reading::new(ctx, Rc::downgrade(&redraw));
            for native_button in [false, true] {
                button
                    .configure(
                        ctx,
                        &theme,
                        ButtonProps {
                            label: "Action",
                            native_button,
                            ..Default::default()
                        },
                        ButtonEvents::default(),
                    )
                    .unwrap();
                let expected = if native_button {
                    crate::data::SourceElement::Button
                } else {
                    crate::data::SourceElement::Other
                };
                assert!(
                    data.element(ctx, button.id()) == Some(expected),
                    "the authored Button tag follows native_button={native_button}"
                );
            }
        });
    }
}
