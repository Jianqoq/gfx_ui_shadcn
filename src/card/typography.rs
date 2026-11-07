//! Text recipes apply only their own declarations and preserve authored ancestor alignment.
use super::context::{CardPart, Kind};
use crate::{
    layout_direction::LayoutDirection,
    style::Style,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::DynChildren,
    text::{TextAlign, TextAlignDirection, TextLineHeight, TextStyle, TextWeight},
};
pub(super) fn install(
    ctx: &mut BuildContext,
    root: &mut DynChildren,
    node: &CardPart,
    theme: &Theme,
) -> gfx_ui::errors::Result<()> {
    let part = &node.part;
    let kind = part.kind();
    let bindings = &part.bindings;
    let flow = node.layout_direction();
    match kind {
        Kind::Card | Kind::Description => {
            let t = theme.tokens.clone();
            let inherited = node.inherited_text();
            let source = bindings.value(
                [t.dependency(), flow.dependency(), inherited.dependency()],
                move || TextStyle {
                    font_size: Some(14.0),
                    line_height: Some(TextLineHeight::Multiple(20.0 / 14.0)),
                    // Keep logical start inheritable; a nested direction resolves at the native
                    // Text leaf. A physical fallback freezes the outer RTL/LTR edge.
                    align: inherited.get_ref().align.or(Some(TextAlign::Start)),
                    align_direction: Some(alignment_direction(flow.get_val())),
                    color: Some(Brush::Solid(if kind == Kind::Card {
                        t.get_val().card_foreground
                    } else {
                        t.get_val().muted_foreground
                    })),
                    ..Default::default()
                },
            );
            ctx.provide_default_text_style(root.id(), source)?;
        }
        Kind::Title => {
            let style = theme.style.clone();
            let facts = part.facts();
            let inherited = node.inherited_text();
            let source = bindings.value(
                [
                    style.dependency(),
                    facts.dependency(),
                    flow.dependency(),
                    inherited.dependency(),
                ],
                move || {
                    let size = if facts.get_val().small { 14.0 } else { 16.0 };
                    TextStyle {
                        family: Some(FONT_FAMILY),
                        font_size: Some(size),
                        line_height: Some(TextLineHeight::Multiple(
                            if style.get_val() == Style::Nova {
                                1.375
                            } else {
                                1.5
                            },
                        )),
                        weight: Some(TextWeight::MEDIUM),
                        // Authored physical/center alignment still wins over the logical default.
                        align: inherited.get_ref().align.or(Some(TextAlign::Start)),
                        align_direction: Some(alignment_direction(flow.get_val())),
                        ..Default::default()
                    }
                },
            );
            ctx.provide_default_text_style(root.id(), source)?;
        }
        // These parts have no local text recipe; inherit the Card and preserve the
        // caller's own declarations. Defaults and authored fields have separate ownership.
        _ => {}
    }
    Ok(())
}

fn alignment_direction(direction: Option<LayoutDirection>) -> TextAlignDirection {
    match direction.unwrap_or_default() {
        LayoutDirection::Ltr => TextAlignDirection::Ltr,
        LayoutDirection::Rtl => TextAlignDirection::Rtl,
    }
}
