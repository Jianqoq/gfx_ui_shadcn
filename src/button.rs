//! Base Button: semantic activation, all six variants and all eight official sizes.
pub use crate::style::{Size as ButtonSize, Variant as ButtonVariant};
use crate::{
    bindings::Bindings,
    interaction::Control,
    style::button_colors,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{Rect, Svg, Text},
    interaction::component_event::Activated,
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    scene::event_ctx::EventCtx,
    semantics::SemanticRole,
    text::{TextAlign, TextWeight, TextWrap},
    var::StateCell,
};
use std::rc::Rc;

#[derive(Clone, Copy, Default)]
pub struct ButtonProps<'a> {
    pub label: &'a str,
    pub variant: ButtonVariant,
    pub size: ButtonSize,
    pub disabled: Option<&'a StateCell<bool>>,
    pub leading_icon: Option<&'a str>,
    pub trailing_icon: Option<&'a str>,
    pub accessible_name: Option<&'a str>,
    pub has_popup: bool,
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

#[component(hierarchy:root {leading label trailing ring},initialize:initialize)]
pub struct Button {
    // Opacity is a subtree operation, so icons, thumb and text fade with the control.
    #[child]
    #[opacity]
    pub root: Rect,
    #[child]
    pub leading: Svg,
    #[child]
    pub label: Text,
    #[child]
    pub trailing: Svg,
    #[child]
    #[overlay]
    ring: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(Control::default())]
    control: Control,
}
impl Button {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ButtonProps<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        if props.label.trim().is_empty()
            && props.accessible_name.is_none_or(|s| s.trim().is_empty())
        {
            return Err(anyhow::anyhow!("An icon-only Button requires an accessible name").into());
        }
        self.drop_events(ctx)?;
        self.bindings.clear();
        let disabled = props
            .disabled
            .cloned()
            .unwrap_or_else(|| StateCell::new(false));
        self.control
            .install(self.root.as_mut(), ctx, &self.bindings, &disabled);
        let state = self.control.state.clone();
        let tokens = theme.tokens.clone();
        let variant = props.variant;
        let colors = self
            .bindings
            .cell([tokens.dependency(), state.dependency()], move || {
                button_colors(tokens.get_val(), variant, state.get_val())
            });
        let paint = |pick: fn(crate::style::ControlColors) -> gfx_ui::Color| {
            let colors = colors.clone();
            self.bindings.value([colors.dependency()], move || {
                Brush::Solid(pick(colors.get_val()))
            })
        };
        self.root
            .color(paint(|p| p.background))
            .border_color(paint(|p| p.border));
        self.label.color(paint(|p| p.foreground));
        let fg = colors.clone();
        let fg = self
            .bindings
            .cell([fg.dependency()], move || fg.get_val().foreground);
        self.leading.current_color(&fg);
        self.trailing.current_color(&fg);
        self.ring
            .color(gfx_ui::Color::TRANSPARENT)
            .border_color(paint(|p| p.ring));
        let tokens = theme.tokens.clone();
        let style = theme.style.clone();
        let size = props.size;
        let metrics = self
            .bindings
            .cell([tokens.dependency(), style.dependency()], move || {
                style.get_val().button(size, tokens.get_val().radius)
            });
        let metric = |pick: fn(crate::style::ButtonMetrics) -> f32| {
            let m = metrics.clone();
            self.bindings
                .cell([m.dependency()], move || pick(m.get_val()))
        };
        self.root
            .height(&self.bindings.cell([metrics.dependency()], {
                let m = metrics.clone();
                move || gfx_ui::lib::taffy::Dimension::length(m.get_val().height)
            }))
            .flex_shrink(0.0)
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center())
            .gap(&self.bindings.cell([metrics.dependency()], {
                let m = metrics.clone();
                move || gfx_ui::lib::taffy::LengthPercentage::length(m.get_val().gap)
            }))
            .pad_left(&self.bindings.cell([metrics.dependency()], {
                let m = metrics.clone();
                move || gfx_ui::lib::taffy::LengthPercentage::length(m.get_val().padding)
            }))
            .pad_right(&self.bindings.cell([metrics.dependency()], {
                let m = metrics.clone();
                move || gfx_ui::lib::taffy::LengthPercentage::length(m.get_val().padding)
            }))
            .border_widths(BorderWidths::all(1.0));
        let m = metrics.clone();
        let radius = self.bindings.cell([m.dependency()], move || {
            BorderRadius::all(m.get_val().radius)
        });
        self.root.border_radius(&radius);
        if matches!(
            props.size,
            ButtonSize::Icon | ButtonSize::IconXs | ButtonSize::IconSm | ButtonSize::IconLg
        ) {
            self.root
                .width(&self.bindings.cell([metrics.dependency()], {
                    let m = metrics.clone();
                    move || gfx_ui::lib::taffy::Dimension::length(m.get_val().height)
                }));
        } else {
            self.root.width(gfx_ui::lib::taffy::Dimension::auto());
        }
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
        for (icon, svg) in [
            (&mut self.leading, props.leading_icon),
            (&mut self.trailing, props.trailing_icon),
        ] {
            icon.visible(svg.is_some())
                .width(&self.bindings.cell([metrics.dependency()], {
                    let m = metrics.clone();
                    move || gfx_ui::lib::taffy::Dimension::length(m.get_val().icon)
                }))
                .height(&self.bindings.cell([metrics.dependency()], {
                    let m = metrics.clone();
                    move || gfx_ui::lib::taffy::Dimension::length(m.get_val().icon)
                }))
                .flex_shrink(0.0);
            if let Some(svg) = svg {
                icon.data(svg)?;
            }
        }
        self.ring
            .position(absolute())
            .inset_left(px(-3.0))
            .inset_right(px(-3.0))
            .inset_top(px(-3.0))
            .inset_bottom(px(-3.0))
            .border_widths(BorderWidths::all(3.0));
        let m = metrics.clone();
        self.ring
            .border_radius(&self.bindings.cell([m.dependency()], move || {
                BorderRadius::all(m.get_val().radius + 3.0)
            }));
        let state = self.control.state.clone();
        self.root
            .opacity(&self.bindings.cell([state.dependency()], move || {
                if state.get_val().disabled { 0.5 } else { 1.0 }
            }));
        self.root
            .semantic_role(SemanticRole::Button)
            .accessible_name(props.accessible_name.unwrap_or(props.label));
        let callback = events.on_activate;
        self.root.on_activated(ctx, move |e| {
            if let Some(callback) = &callback {
                callback(e)?;
            }
            Ok(())
        });
        Ok(())
    }
}
