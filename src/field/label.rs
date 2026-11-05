//! Native associated labels reuse the target's focus and activation transactions.
use super::FieldContext;
use crate::label::LabelLink;
use crate::{
    bindings::Bindings,
    style::Style,
    theme::{FONT_FAMILY, Mode, Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text},
    ids::ElementId,
    layout::StyleExt,
    lib::taffy::Dimension,
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::SemanticRole,
    text::TextWeight,
    var::StateCell,
};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LabelPlacement {
    #[default]
    Direct,
    Content,
    WrappedField,
}
#[derive(Clone, Copy, Default)]
pub struct FieldLabelProps<'a> {
    pub text: &'a str,
    pub accessible_name: Option<&'a str>,
    pub target: Option<ElementId>,
    pub placement: LabelPlacement,
    pub checked: Option<&'a StateCell<bool>>,
    pub has_custom_content: bool,
}
#[component(hierarchy:root {surface {text content} ring},initialize:initialize)]
pub struct FieldLabel {
    #[child]
    pub root: Rect,
    #[child]
    #[opacity]
    pub surface: Rect,
    #[child]
    pub text: Text,
    #[child]
    pub content: DynChildren,
    #[child]
    #[overlay]
    ring: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(LabelLink::default())]
    link: LabelLink,
}
impl FieldLabel {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.link.attach(ctx, self.id())?;
        // A painted focus ring is decoration, never a hit layer above the wrapped native control.
        self.ring.set_enabled(false);
        self.bindings.attach(ctx, self.id())
    }
    pub fn link(&self) -> LabelLink {
        self.link.clone()
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        field: &FieldContext,
        props: FieldLabelProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        if props.target == Some(self.id()) {
            return Err(anyhow::anyhow!("A label cannot target itself").into());
        }
        // Rebinding owns this label's events, not the caller's retained custom controls.
        self.root.drop_events(ctx)?;
        self.bindings.clear();
        self.link.rebind(props.target, props.has_custom_content);
        let wrapped = props.placement == LabelPlacement::WrappedField;
        let direct = props.placement == LabelPlacement::Direct;
        let horizontal = field.horizontal.clone();
        self.root
            .color(Color::TRANSPARENT)
            .flex_direction(flex_row())
            .align_items(align_center())
            .semantic_role(SemanticRole::Label)
            .accessible_name(props.accessible_name.unwrap_or(props.text))
            .width(&self.bindings.cell([horizontal.dependency()], move || {
                if wrapped || direct && !horizontal.get_val() {
                    Dimension::percent(1.0)
                } else {
                    Dimension::fit_content()
                }
            }));
        let h = field.horizontal.clone();
        self.root
            .flex_grow(&self.bindings.cell([h.dependency()], move || {
                if direct && h.get_val() { 1.0 } else { 0.0 }
            }));
        self.surface
            .width(pct(100.0))
            .flex_grow(1.0)
            .flex_direction(if wrapped { flex_column() } else { flex_row() })
            .align_items(align_center())
            .gap(px(8.0));
        self.surface
            .border_widths(BorderWidths::all(if wrapped { 1.0 } else { 0.0 }));
        self.text
            .text(props.text.to_owned())
            .visible(!props.text.is_empty())
            .family(FONT_FAMILY)
            .font_size(14.0)
            // The installed Field recipe overrides standalone Label leading-none with leading-snug.
            // Keeping 14px here copied the old reference cascade bug and compressed every form row.
            .line_height(19.25)
            .weight(TextWeight::MEDIUM);
        let t = theme.tokens.clone();
        let invalid = field.invalid.clone();
        self.text.color(
            self.bindings
                .value([t.dependency(), invalid.dependency()], move || {
                    Brush::Solid(if invalid.get_val() {
                        t.get_val().destructive
                    } else {
                        t.get_val().foreground
                    })
                }),
        );
        self.content
            .visible(props.has_custom_content)
            .width(if wrapped {
                Dimension::percent(1.0)
            } else {
                Dimension::auto()
            })
            .flex_direction(if wrapped { flex_column() } else { flex_row() })
            .align_items(align_center());
        let disabled = field.disabled.clone();
        let alpha_disabled = field.disabled.clone();
        self.surface
            .opacity(&self.bindings.cell([alpha_disabled.dependency()], move || {
                if !wrapped && alpha_disabled.get_val() {
                    0.5
                } else {
                    1.0
                }
            }));
        let hovered = StateCell::new(false);
        let hover = hovered.clone();
        self.root.on_hovered(ctx, move |_| {
            hover.set_if_changed(true);
            Ok(())
        });
        let hover = hovered.clone();
        self.root.on_hovered_out(ctx, move |_| {
            hover.set_if_changed(false);
            Ok(())
        });
        // The named Field disabled selector changes opacity, not pointer or keyboard
        // availability. Keep physical hover/focus and caller-owned root state intact;
        // actual native controls resolve their own disabled flags and FieldSet scope.
        self.link.install(ctx, self.root.as_mut());
        let t = theme.tokens.clone();
        let s = theme.style.clone();
        let radius = self
            .bindings
            .cell([t.dependency(), s.dependency()], move || {
                BorderRadius::all(if wrapped {
                    t.get_val().radius * if s.get_val() == Style::Nova { 1.0 } else { 0.8 }
                } else {
                    0.0
                })
            });
        self.root.border_radius(&radius);
        self.surface.border_radius(&radius);
        let checked = props.checked.cloned().unwrap_or_default();
        let t = theme.tokens.clone();
        let focus = self.link.focus_visible().clone();
        let hover = hovered.clone();
        let off = disabled.clone();
        let palette = self.bindings.cell(
            [
                t.dependency(),
                checked.dependency(),
                focus.dependency(),
                hover.dependency(),
                off.dependency(),
            ],
            move || {
                let tokens = t.get_val();
                let dark = tokens.mode == Mode::Dark;
                // The source's has-[:focus-visible] rule is independent of Field metadata.
                // An enabled descendant still owns its focus border/ring in a faded field.
                let focused = focus.get_val();
                let background = if !wrapped {
                    Color::TRANSPARENT
                } else if hover.get_val() && !off.get_val() {
                    alpha(tokens.muted, 0.5)
                } else if checked.get_val() {
                    alpha(tokens.primary, if dark { 0.1 } else { 0.05 })
                } else {
                    Color::TRANSPARENT
                };
                let border = if !wrapped {
                    Color::TRANSPARENT
                } else if focused {
                    tokens.ring
                } else if checked.get_val() {
                    alpha(tokens.primary, if dark { 0.2 } else { 0.3 })
                } else {
                    tokens.border
                };
                (
                    background,
                    border,
                    if wrapped && focused {
                        alpha(tokens.ring, 0.5)
                    } else {
                        Color::TRANSPARENT
                    },
                )
            },
        );
        let p = palette.clone();
        self.surface.color(
            self.bindings
                .value([p.dependency()], move || Brush::Solid(p.get_val().0)),
        );
        let p = palette.clone();
        self.surface.border_color(
            self.bindings
                .value([p.dependency()], move || Brush::Solid(p.get_val().1)),
        );
        self.ring
            .color(Color::TRANSPARENT)
            .visible(wrapped)
            .position(absolute())
            .inset_left(px(-3.0))
            .inset_top(px(-3.0))
            .inset_right(px(-3.0))
            .inset_bottom(px(-3.0))
            .border_widths(BorderWidths::all(3.0));
        let r = radius.clone();
        self.ring
            .border_radius(&self.bindings.cell([r.dependency()], move || {
                BorderRadius::all(r.get_val().top_left + 3.0)
            }));
        let p = palette.clone();
        self.ring.border_color(
            self.bindings
                .value([p.dependency()], move || Brush::Solid(p.get_val().2)),
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests;
