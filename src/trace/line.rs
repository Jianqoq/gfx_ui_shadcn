use super::{
    TraceStatus,
    family::{self, Hover, Kind, TracePart},
};
use crate::{
    bindings::Bindings,
    data,
    direction::{DirectionReading, use_direction},
    scoped,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Svg, SvgDocument, Text},
    interaction::PointerEvents,
    layout::{LayoutSlot, StyleExt},
    lib::taffy::{Dimension, LengthPercentageAuto},
    macros::component,
    prelude::*,
    text::{FontFeatures, TextWrap},
    var::{StateCell, VarArg},
};

#[derive(Clone, Copy, Default)]
pub struct TraceLineProps<'a> {
    pub status: TraceStatus,
    pub status_source: Option<&'a StateCell<TraceStatus>>,
}
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct TraceLine {
    #[child]
    #[opacity]
    pub root: DynChildren,
    #[default(None)]
    part: Option<TracePart>,
    #[default(None)]
    hover: Option<scoped::Reading<Hover>>,
    #[default(None)]
    direction: Option<DirectionReading>,
}
impl TraceLine {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let root = self.root.as_mut();
        self.part = Some(TracePart::new(ctx, root, Kind::Line, "trace-line")?);
        self.hover = Some(scoped::Reading::new(ctx, root)?);
        self.direction = Some(use_direction(ctx, root)?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.hover.as_ref().unwrap().prepare(ctx)?;
        self.direction.as_ref().unwrap().prepare(ctx)?;
        self.part.as_ref().unwrap().prepare(ctx)
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: TraceLineProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        let b = &part.bindings;
        b.clear();
        let status = props
            .status_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.status));
        part.bind_status(&status);
        let root = self.root.as_mut();
        family::row(root, b, self.direction.as_ref().unwrap());
        root.gap(px(8.0));
        let opacity = status.clone();
        root.surface_mut()
            .opacity(&b.cell([opacity.dependency()], move || {
                if opacity.get_val() == TraceStatus::Pending {
                    0.6
                } else {
                    1.0
                }
            }));
        let hover = self.hover.as_ref().unwrap().value();
        let hovered = b.cell([hover.dependency()], move || hover.get_val().0);
        let error = b.cell([status.dependency()], move || {
            status.get_val() == TraceStatus::Error
        });
        family::foreground(
            ctx,
            root.id(),
            b,
            theme,
            hovered.as_state().clone(),
            error.as_state().clone(),
            true,
        )
    }
}

/// Decorative icon slot. Use the optional SVG or supply native children.
#[component(hierarchy:root {glyph},initialize:initialize,prepare:prepare)]
pub struct TraceIcon {
    #[child]
    pub root: DynChildren,
    #[child]
    pub glyph: Svg,
    #[default(None)]
    part: Option<TracePart>,
}
impl TraceIcon {
    pub(super) fn append_after_content(&mut self) {
        // Generated chrome publishes its slot with the widget style. A transient tree order
        // would be overwritten when a new dynamic child triggers the next style commit.
        self.layout_slot(LayoutSlot::After);
        self.part
            .as_ref()
            .unwrap()
            .bind_scope_source(&StateCell::new(true));
    }

    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let part = TracePart::new(ctx, self.root.as_ref(), Kind::Icon, "trace-icon")?;
        let facts = part.facts();
        self.root
            .width(px(16.0))
            .height(px(16.0))
            .flex_shrink(0.0)
            .align_items(align_center())
            .justify_content(justify_center())
            .margin_left(&part.bindings.cell([facts.dependency()], move || {
                LengthPercentageAuto::length(if facts.get_val().after_title {
                    -4.0
                } else {
                    0.0
                })
            }));
        self.root.exclude_from_semantics();
        self.glyph.exclude_from_semantics();
        self.root.set_pointer_events(PointerEvents::None);
        self.glyph.width(px(16.0)).height(px(16.0)).visible(false);
        self.glyph.set_pointer_events(PointerEvents::None);
        self.glyph.inherit_current_color(ctx)?;
        self.part = Some(part);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)
    }

    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        svg: Option<&str>,
    ) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().validate(ctx)?;
        let document = svg
            .map(|s| SvgDocument::parse(s, Color::BLACK))
            .transpose()?;
        self.glyph.visible(document.is_some());
        if let Some(document) = document {
            self.glyph.document(document);
        }
        Ok(())
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct TraceDescription {
    #[child]
    pub root: Text,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    metadata: Option<data::Provider>,
}
impl TraceDescription {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.metadata = Some(family::metadata(
            ctx,
            self.root.as_ref(),
            "trace-description",
        )?);
        self.bindings.attach(ctx, self.id())?;
        self.root.flex_shrink(0.0).width(Dimension::max_content());
        self.root.wrap(TextWrap::None);
        self.root.font_features(FontFeatures::tabular_numbers());
        Ok(())
    }

    pub fn configure<'a>(&mut self, theme: &Theme, text: impl Into<VarArg<'a, String>>) {
        self.bindings.clear();
        let tokens = theme.tokens.clone();
        self.root
            .text(text)
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(alpha(tokens.get_val().muted_foreground, 0.7))
            }));
    }
}
