//! Install the source recipe once; reconfiguration replaces only incoming theme ownership.
use crate::{
    bindings::Bindings,
    data::{self, Attributes, Provider, source::SourceTag},
    input_group_context::{self, Kind},
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    part_index::{Entries, Family, Part},
    theme::{FONT_FAMILY, Mode, Theme, Tokens, alpha},
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{DynChildren, SvgDescendantStyle},
    ids::ElementId,
    interaction::PointerEvents,
    layout::StyleExt,
    lib::taffy::Dimension,
    prelude::*,
    props::BorderRadius,
    text::{TextStyle, TextWeight},
    var::{State, StateCell},
};
use std::collections::HashMap;

struct Hints;
impl Family for Hints {
    const NAME: &'static str = "Kbd";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = ();
    type Scope = ();
    type Facts = bool;

    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, bool>> {
        live.keys()
            .map(|&id| {
                let tooltip = data
                    .source_ancestors(ctx, id)?
                    .skip(1)
                    .any(|ancestor| data.matches(ctx, ancestor, "slot", "tooltip-content"));
                Ok((id, tooltip))
            })
            .collect()
    }
}

pub(super) struct Skin {
    part: Part<Hints>,
    addon: input_group_context::Part,
    _slot: Provider,
    incoming: Bindings,
    tokens: StateCell<Tokens>,
    direction: LayoutDirectionReading,
}
impl Skin {
    pub(super) fn new(
        ctx: &mut BuildContext,
        root: &mut DynChildren,
    ) -> gfx_ui::errors::Result<Self> {
        let owner = root.id();
        let part = Part::<Hints>::new(ctx, root, ())?;
        let slot = Provider::new(ctx, root)?;
        slot.set_source_tag(Some(SourceTag::Kbd));
        slot.bind(ctx, &State::new(Attributes::default().with("slot", "kbd")))?;
        let addon = input_group_context::Part::new(ctx, root, Kind::Kbd)?;
        let incoming = Bindings::default();
        let retire = incoming.clone();
        part.bindings.on_retire(move || retire.clear());
        let tokens = StateCell::new(Tokens::default());
        let direction = use_layout_direction(ctx, root)?;
        let flow = direction.source();
        root.height(px(20.))
            .min_width(px(20.))
            .width(Dimension::fit_content())
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center())
            .gap(px(4.))
            .pad_left(px(4.))
            .pad_right(px(4.))
            .layout_direction(&part.bindings.cell([flow.dependency()], move || {
                flow.get_val().unwrap_or_default()
            }))
            .set_pointer_events(PointerEvents::None);
        let source = tokens.clone();
        let corners = addon.facts();
        root.surface_mut().border_radius(&part.bindings.cell(
            [source.dependency(), corners.dependency()],
            move || {
                BorderRadius::all(
                    corners
                        .get_val()
                        .key_radius
                        .unwrap_or_else(|| source.get_val().radius * 0.6),
                )
            },
        ));
        let source = tokens.clone();
        let tooltip = part.facts();
        let colors = part
            .bindings
            .cell([source.dependency(), tooltip.dependency()], move || {
                let t = source.get_val();
                if tooltip.get_val() {
                    (
                        alpha(t.background, if t.mode == Mode::Dark { 0.1 } else { 0.2 }),
                        t.background,
                    )
                } else {
                    (t.muted, t.muted_foreground)
                }
            });
        let source = colors.clone();
        root.surface_mut()
            .color(part.bindings.value([source.dependency()], move || {
                Brush::Solid(source.get_val().0)
            }));
        ctx.provide_default_text_style(
            owner,
            part.bindings
                .value([colors.dependency()], move || TextStyle {
                    family: Some(FONT_FAMILY),
                    font_size: Some(12.),
                    line_height: Some(16.0.into()),
                    weight: Some(TextWeight::MEDIUM),
                    color: Some(Brush::Solid(colors.get_val().1)),
                    ..Default::default()
                }),
        )?;
        // Source targets every SVG descendant. A size explicitly authored on a native SVG
        // is the equivalent of the caller's CSS override and retains its per-axis binding.
        ctx.provide_svg_descendant_size(owner, Some([12., 12.]))?;
        ctx.provide_svg_descendant_style(
            owner,
            SvgDescendantStyle {
                inherit_current_color: true,
                ..Default::default()
            },
        )?;
        Ok(Self {
            part,
            addon,
            _slot: slot,
            incoming,
            tokens,
            direction,
        })
    }
    pub(super) fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.prepare(ctx)?;
        self.addon.prepare(ctx)?;
        self.direction.prepare(ctx)
    }
    pub(super) fn configure(&self, theme: &Theme) -> gfx_ui::errors::Result<()> {
        if !self.part.is_alive() {
            return Err(anyhow::anyhow!("Kbd has retired").into());
        }
        self.incoming.clear();
        let tokens = self.tokens.clone();
        self.incoming
            .watch(&theme.tokens, move |value| tokens.set_if_changed(value));
        Ok(())
    }
}
