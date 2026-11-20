//! The failed image owns the marker and the text wrapping around its inline edge.
use super::marker::{FailureMarker, SIZE};
use crate::layout_direction::{LayoutDirectionReading, use_layout_direction};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{Rect, Text},
    layout::StyleExt,
    macros::component,
    prelude::{absolute, flex_column, pct, px},
    props::BorderWidths,
    text::{TextAlign, TextAlignDirection, TextEllipsize, TextWrap, TextWrapExclusion},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Alt {
    #[default]
    Absent,
    Empty,
    Text,
}

#[component(hierarchy:root {outline marker label},initialize:initialize,prepare:prepare)]
pub(super) struct ImageFallback {
    #[child]
    root: Rect,
    #[child]
    outline: Rect,
    #[child]
    marker: FailureMarker,
    #[child]
    label: Text,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
    #[default(Alt::Absent)]
    alt: Alt,
    #[default(false)]
    cover: bool,
    #[default(None)]
    applied: Option<(Alt, bool, TextAlignDirection)>,
}

impl ImageFallback {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        self.root
            .width(pct(100.))
            .flex_direction(flex_column())
            .exclude_from_semantics();
        self.root.visible(false);
        self.outline
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .width(pct(100.))
            .height(px(SIZE + 4.))
            .border_widths(BorderWidths::all(1.))
            .border_color(Color {
                r: 192,
                g: 192,
                b: 192,
                a: 255,
            })
            .exclude_from_semantics();
        self.label
            .width(pct(100.))
            .min_width(px(0.))
            .align(TextAlign::Start)
            .ellipsize(TextEllipsize::None)
            .exclude_from_semantics();
        self.label.wrap(TextWrap::Word);
        Ok(())
    }

    pub(super) fn set_cover(&mut self, cover: bool) {
        self.cover = cover;
    }

    pub(super) fn set_alt(&mut self, alt: Option<&str>) {
        self.alt = match alt {
            None => Alt::Absent,
            Some("") => Alt::Empty,
            Some(_) => Alt::Text,
        };
        // HTML renders the fallback in normal inline whitespace. The accessible
        // name is assigned separately from the caller's original alt attribute.
        self.label.text(
            alt.unwrap_or_default()
                .split_ascii_whitespace()
                .collect::<Vec<_>>()
                .join(" "),
        );
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let direction = self.direction.as_ref().unwrap();
        direction.prepare(ctx)?;
        let inline = if direction.source().get_val().unwrap_or_default().is_rtl() {
            TextAlignDirection::Rtl
        } else {
            TextAlignDirection::Ltr
        };
        let next = Some((self.alt, self.cover, inline));
        if !self.root.is_visible() || self.applied == next {
            return Ok(());
        }
        let show_text = self.alt == Alt::Text;
        let show_outline = self.cover && !show_text;
        let show_marker = show_outline || self.alt != Alt::Empty;
        self.root.min_height(px(if show_outline {
            SIZE + 4.
        } else if show_marker {
            SIZE
        } else {
            0.
        }));
        self.outline.visible(show_outline);
        self.marker
            .place(inline, if show_outline { 2. } else { 0. });
        self.marker.visible(show_marker);
        self.label
            .align_direction(inline)
            .wrap_around_start(show_text.then_some(TextWrapExclusion {
                width: SIZE,
                height: SIZE,
                direction: inline,
            }));
        self.label.visible(show_text);
        self.applied = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
