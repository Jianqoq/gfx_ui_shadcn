//! Native associated labels reuse the target's focus and activation transactions.
use super::{
    FieldContext,
    labelable::{Member, Role},
};
use crate::label::{LabelLink, Typography, caption_text, set_label_name};
use crate::{
    bindings::Bindings,
    data,
    style::Style,
    theme::{Mode, Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text, TextSelectionHost},
    ids::ElementId,
    layout::StyleExt,
    lib::taffy::{Dimension, Display, Position},
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::SemanticRole,
    var::StateCell,
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LabelPlacement {
    #[default]
    Direct,
    Content,
    WrappedField,
}
/// Click behavior and semantic host for a Base Field label.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldLabelMode {
    /// A native label focuses and activates its control.
    #[default]
    Native,
    /// A custom host moves focus on click without activating the control.
    FocusOnly,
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
#[component(hierarchy:root {surface {text content} ring},initialize:initialize,prepare:prepare)]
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
    #[default(None)]
    typography: Option<Typography>,
    #[default(None)]
    source_hosts: Option<[data::Provider; 4]>,
    #[default(None)]
    _slot: Option<data::Provider>,
    #[default(LabelLink::default())]
    link: LabelLink,
    #[default(None)]
    labelable: Option<Member>,
    #[default(StateCell::default())]
    descendant_focus: StateCell<bool>,
}
impl FieldLabel {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self._slot = Some(data::Provider::slot(
            ctx,
            self.root.as_ref(),
            "field-label",
        )?);
        self.link.attach(ctx, self.root.as_ref())?;
        self.labelable = Some(Member::attach(ctx, self.root.as_ref(), Role::Label, false)?);
        self.source_hosts = Some([
            data::Provider::children_host(ctx, self.surface.as_ref())?,
            data::Provider::children_host(ctx, self.text.as_ref())?,
            data::Provider::children_host(ctx, self.content.as_ref())?,
            data::Provider::children_host(ctx, self.ring.as_ref())?,
        ]);
        self.typography = Some(Typography::new(ctx, self.id())?);
        // A painted focus ring is decoration, never a hit layer above the wrapped native control.
        self.ring.set_enabled(false);
        let id = self.id();
        let source = data::Reading::new(
            ctx,
            Rc::downgrade(&self.root.get_base().get_redraw_signal()),
        );
        let descendant_focus = self.descendant_focus.clone();
        let previous = Cell::new(None);
        ctx.on_layout_inputs_prepared(id, move |ctx| {
            let focused = ctx.focus_visible_element();
            let key = (
                focused,
                ctx.tree.structure_generation(),
                source.presence_revision(),
            );
            if previous.get() != Some(key) {
                // :has(:focus-visible) uses the committed source subtree, independently
                // of LabelLink and its activation target. Detached portal roots end the walk.
                let within = if let Some(target) = focused.filter(|id| ctx.tree.has_node(*id)) {
                    source
                        .source_ancestors(ctx, target)?
                        .skip(1)
                        .any(|ancestor| ancestor == id)
                } else {
                    false
                };
                previous.set(Some(key));
                descendant_focus.set_if_changed(within);
            }
            Ok(false)
        })?;
        self.bindings.attach(ctx, self.id())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.typography.as_ref().unwrap().prepare(ctx)
    }
    pub fn link(&self) -> LabelLink {
        self.link.clone()
    }
    /// Render Base Field.Label and associate it with the nearest Field scope.
    pub fn configure_base(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        field: &FieldContext,
        props: FieldLabelProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_base_with_mode(ctx, theme, field, props, FieldLabelMode::Native)
    }

    /// Configure Base Field.Label with an explicit native or focus-only host.
    pub fn configure_base_with_mode(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        field: &FieldContext,
        props: FieldLabelProps<'_>,
        mode: FieldLabelMode,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_with_mode(ctx, theme, field, props, mode)?;
        let member = self.labelable.as_ref().unwrap();
        member.set_active(true);
        let link = self.link.clone();
        self.bindings.watch(member.control(), move |control| {
            link.set_scope_target(control)
        });
        let link = self.link.clone();
        self.bindings.on_retire(move || link.set_scope_target(None));
        Ok(())
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        field: &FieldContext,
        props: FieldLabelProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_with_mode(ctx, theme, field, props, FieldLabelMode::Native)
    }

    fn configure_with_mode(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        field: &FieldContext,
        props: FieldLabelProps<'_>,
        mode: FieldLabelMode,
    ) -> gfx_ui::errors::Result<()> {
        if props.target == Some(self.id()) {
            return Err(anyhow::anyhow!("A label cannot target itself").into());
        }
        self.typography.as_ref().unwrap().prepare(ctx)?;
        // Rebinding owns this label's events, not the caller's retained custom controls.
        self.root.drop_events(ctx)?;
        self.bindings.clear();
        self.labelable.as_ref().unwrap().set_active(false);
        // Field's leading-snug overrides standalone Label's leading-none on the same host.
        self.typography.as_ref().unwrap().configure(
            ctx,
            &self.bindings,
            theme,
            gfx_ui::text::TextLineHeight::Multiple(1.375),
            Some(&field.invalid),
        )?;
        let native = mode == FieldLabelMode::Native;
        ctx.provide_text_selection_host(self.id(), native.then_some(TextSelectionHost::Label))?;
        self.link
            .rebind(props.target, native && props.has_custom_content);
        let wrapped = props.placement == LabelPlacement::WrappedField;
        let direct = props.placement == LabelPlacement::Direct;
        let horizontal = field.horizontal.clone();
        self.root
            .color(Color::TRANSPARENT)
            .flex_direction(flex_row())
            .align_items(align_stretch())
            .semantic_role(if native {
                SemanticRole::Label
            } else {
                SemanticRole::Generic
            })
            .default_width(&self.bindings.cell([horizontal.dependency()], move || {
                if wrapped || direct && !horizontal.get_val() {
                    Dimension::percent(1.0)
                } else {
                    Dimension::fit_content()
                }
            }));
        let caption = caption_text(props.text);
        set_label_name(self.root.as_mut(), props.accessible_name, &caption);
        let h = field.horizontal.clone();
        self.root
            .flex_grow(&self.bindings.cell([h.dependency()], move || {
                if direct && h.get_val() { 1.0 } else { 0.0 }
            }));
        // Source paint is on the Label itself. Stretch its opacity surface over the
        // authored height, and keep native implementation hosts out of positioning ancestry.
        self.surface
            .position(Position::Static)
            .width(pct(100.0))
            .flex_grow(1.0)
            .flex_direction(if wrapped { flex_column() } else { flex_row() })
            .align_items(align_center())
            .gap(px(8.0));
        self.surface
            .border_widths(BorderWidths::all(if wrapped { 1.0 } else { 0.0 }));
        // Hidden placeholders must also leave the flex layout, as omitted source children do.
        let has_caption = !caption.is_empty();
        self.text
            .text(caption.into_owned())
            .visible(has_caption)
            .display(if !has_caption {
                Display::None
            } else {
                Display::Flex
            });
        self.content
            .position(Position::Static)
            .visible(props.has_custom_content)
            .display(if props.has_custom_content {
                Display::Flex
            } else {
                Display::None
            })
            .width(if wrapped {
                Dimension::percent(1.0)
            } else {
                Dimension::auto()
            })
            .flex_direction(if wrapped { flex_column() } else { flex_row() })
            // This host holds the source Label's direct children, so its gap belongs here too.
            .align_items(align_center())
            .gap(px(8.0));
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
        if native {
            self.link.install(ctx, self.root.as_mut());
        } else {
            self.link
                .install_focus_only(ctx, self.root.as_mut(), &self.bindings);
        }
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
        let focus = self.descendant_focus.clone();
        // Associated editors keep the browser's text-entry focus policy for pointer focus.
        let linked_focus = self.link.focus_visible().clone();
        let hover = hovered.clone();
        let off = disabled.clone();
        let palette = self.bindings.cell(
            [
                t.dependency(),
                checked.dependency(),
                focus.dependency(),
                linked_focus.dependency(),
                hover.dependency(),
                off.dependency(),
            ],
            move || {
                let tokens = t.get_val();
                let dark = tokens.mode == Mode::Dark;
                // The source's has-[:focus-visible] rule is independent of Field metadata.
                // An enabled descendant still owns its focus border/ring in a faded field.
                let focused = focus.get_val() || linked_focus.get_val();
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
