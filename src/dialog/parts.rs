use crate::{
    bindings::Bindings,
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    data::Provider,
    style::Style,
    theme::{FONT_FAMILY, Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text},
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::BorderRadius,
    semantics::SemanticRole,
    text::TextWeight,
    var::StateCell,
};

#[component(hierarchy:root,initialize:initialize)]
pub struct DialogTitle {
    #[child]
    pub root: Text,
    #[default(None)]
    slot: Option<Provider>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl DialogTitle {
    pub fn configure_in<P: Clone + 'static>(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        text: &str,
        context: &super::DialogContext<P>,
    ) -> anyhow::Result<()> {
        let model = context.validate(ctx)?;
        self.configure(theme, text);
        model.register_label(self.id(), true, &self.bindings);
        Ok(())
    }
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.slot = Some(Provider::slot(ctx, self.root.as_ref(), "dialog-title")?);
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(&mut self, theme: &Theme, text: &str) {
        self.bindings.clear();
        let style = theme.style.clone();
        let size = self.bindings.cell([style.dependency()], move || {
            if style.get_val() == Style::Nova {
                16.0
            } else {
                14.0
            }
        });
        let tokens = theme.tokens.clone();
        self.root
            .semantic_role(SemanticRole::Heading)
            .semantic_heading_level(std::num::NonZeroUsize::new(2).unwrap())
            .accessible_name(text.to_owned())
            .text(text.to_owned())
            .family(FONT_FAMILY)
            .font_size(&size)
            .line_height(&size)
            .weight(TextWeight::MEDIUM)
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().popover_foreground)
            }));
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct PopupDescription<const SHEET: bool> {
    #[child]
    pub root: Text,
    #[default(None)]
    slot: Option<Provider>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
pub type DialogDescription = PopupDescription<false>;
impl<const SHEET: bool> PopupDescription<SHEET> {
    pub fn configure_in<P: Clone + 'static>(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        text: &str,
        context: &super::DialogContext<P>,
    ) -> anyhow::Result<()> {
        let model = context.validate(ctx)?;
        self.configure(theme, text);
        model.register_label(self.id(), false, &self.bindings);
        Ok(())
    }
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let slot = if SHEET {
            "sheet-description"
        } else {
            "dialog-description"
        };
        self.slot = Some(Provider::slot(ctx, self.root.as_ref(), slot)?);
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(&mut self, theme: &Theme, text: &str) {
        self.bindings.clear();
        let tokens = theme.tokens.clone();
        self.root
            .semantic_role(SemanticRole::Label)
            .accessible_name(text.to_owned())
            .text(text.to_owned())
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().muted_foreground)
            }));
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct DialogHeader<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: W,
    #[default(None)]
    slot: Option<Provider>,
}
impl<W: Widget + StyleExt + 'static> DialogHeader<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.slot = Some(Provider::slot(ctx, self.root.as_ref(), "dialog-header")?);
        Ok(())
    }
    pub fn configure(&mut self) {
        self.root
            .width(pct(100.0))
            .flex_direction(flex_column())
            .gap(px(8.0));
    }
}

#[derive(Clone, Copy, Default)]
pub struct DialogFooterProps<'a> {
    pub show_close_button: bool,
    /// An explicit logical viewport for embedding/testing; otherwise follows the owning window.
    pub viewport_width: Option<&'a StateCell<f32>>,
}
/// Static native rows are present by default. Dynamic hosts expose their committed child order,
/// so an empty internal group does not reserve an extra source-level flex gap.
pub trait DialogFooterBody: Widget + StyleExt + 'static {
    fn committed_order(&mut self) -> Option<gfx_ui::elements::DynChildOrder> {
        None
    }
}
impl DialogFooterBody for DynChildren {
    fn committed_order(&mut self) -> Option<gfx_ui::elements::DynChildOrder> {
        Some(self.child_order_snapshot())
    }
}
#[component(hierarchy:root {body close},initialize:initialize)]
pub struct DialogFooter<W: DialogFooterBody = DynChildren> {
    #[child]
    pub root: Rect,
    #[default(None)]
    slot: Option<Provider>,
    #[child]
    pub body: W,
    #[child]
    pub close: Button,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(StateCell::new(960.0))]
    viewport: StateCell<f32>,
}
impl<W: DialogFooterBody> DialogFooter<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.slot = Some(Provider::slot(ctx, self.root.as_ref(), "dialog-footer")?);
        self.bindings.attach(ctx, self.id())?;
        let viewport = self.viewport.clone();
        self.root.on_mounted(ctx, move |e| {
            viewport.set_if_changed(e.window_size()?.0);
            Ok(())
        });
        let viewport = self.viewport.clone();
        self.root.on_viewport_resize_before_layout(ctx, move |e| {
            viewport.set_if_changed(e.window_size()?.0);
            Ok(())
        });
        Ok(())
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: DialogFooterProps<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.bindings.clear();
        // The committed-order projection publishes before the host prepares its own root.
        // Hiding an empty group in after_prepare was too late for that frame's Taffy style:
        // it left an extra flex gap on first display and on add/clear transitions.
        if let Some(order) = self.body.committed_order() {
            let present = StateCell::new(!order.get().is_empty());
            let value = present.clone();
            let watcher = order.watch(move |ids| {
                value.set_if_changed(!ids.is_empty());
            });
            self.bindings.on_retire(move || drop(watcher));
            self.body.visible(&present);
        } else {
            self.body.visible(true);
        }
        self.close.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Close",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            events,
        )?;
        self.close.visible(props.show_close_button);
        let viewport = props
            .viewport_width
            .cloned()
            .unwrap_or_else(|| self.viewport.clone());
        let wide = self
            .bindings
            .cell([viewport.dependency()], move || viewport.get_val() >= 640.0);
        let alignment = wide.clone();
        let direction = self.bindings.cell([wide.dependency()], move || {
            if wide.get_val() {
                gfx_ui::lib::taffy::FlexDirection::Row
            } else {
                gfx_ui::lib::taffy::FlexDirection::ColumnReverse
            }
        });
        // sm:justify-end does not apply to the reversed narrow column. With a custom height,
        // always using flex-end packed actions at the wrong physical end.
        let justification = self.bindings.cell([alignment.dependency()], move || {
            if alignment.get_val() {
                gfx_ui::lib::taffy::JustifyContent::FLEX_END
            } else {
                gfx_ui::lib::taffy::JustifyContent::NORMAL
            }
        });
        self.root
            .flex_direction(&direction)
            .justify_content(&justification)
            .gap(px(8.0));
        self.body
            .flex_direction(&direction)
            .justify_content(gfx_ui::lib::taffy::JustifyContent::NORMAL)
            .gap(px(8.0));
        let style = theme.style.clone();
        let padding = self.bindings.cell([style.dependency()], move || {
            gfx_ui::lib::taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                16.0
            } else {
                0.0
            })
        });
        let style = theme.style.clone();
        let margin = self.bindings.cell([style.dependency()], move || {
            gfx_ui::lib::taffy::LengthPercentageAuto::length(if style.get_val() == Style::Nova {
                -16.0
            } else {
                0.0
            })
        });
        let style = theme.style.clone();
        let border = self.bindings.cell([style.dependency()], move || {
            gfx_ui::lib::taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                1.0
            } else {
                0.0
            })
        });
        let style = theme.style.clone();
        let tokens = theme.tokens.clone();
        self.root
            .pad(&padding)
            .margin_left(&margin)
            .margin_right(&margin)
            .margin_bottom(&margin)
            .border_top(&border)
            .color(
                self.bindings
                    .value([style.dependency(), tokens.dependency()], move || {
                        Brush::Solid(if style.get_val() == Style::Nova {
                            alpha(tokens.get_val().muted, 0.5)
                        } else {
                            Color::TRANSPARENT
                        })
                    }),
            );
        let tokens = theme.tokens.clone();
        self.root
            .border_color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().border)
            }));
        let tokens = theme.tokens.clone();
        let style = theme.style.clone();
        self.root.border_radius(&self.bindings.cell(
            [tokens.dependency(), style.dependency()],
            move || {
                let radius = if style.get_val() == Style::Nova {
                    tokens.get_val().radius * 1.4
                } else {
                    0.0
                };
                BorderRadius {
                    top_left: 0.0,
                    top_right: 0.0,
                    bottom_left: radius,
                    bottom_right: radius,
                }
            },
        ));
        Ok(())
    }
}
