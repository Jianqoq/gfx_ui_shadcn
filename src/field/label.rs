//! Native associated labels reuse the target's focus and activation transactions.
use super::{ControlKind, FieldContext};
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
    input::MouseButton,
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
/// Connect a static or dynamically built native control to its parent label after commit.
#[derive(Clone, Default)]
pub struct FieldLabelLink {
    label: StateCell<Option<ElementId>>,
    target: StateCell<Option<ElementId>>,
    explicit_target: StateCell<bool>,
    focus_visible: StateCell<bool>,
    active: StateCell<bool>,
}
impl FieldLabelLink {
    /// Current native focus-visible fact, shared with controls inside this label.
    pub fn focus_visible(&self) -> &StateCell<bool> {
        &self.focus_visible
    }

    pub fn connect<W: Widget>(
        &self,
        ctx: &mut BuildContext,
        control: &mut W,
        kind: ControlKind,
    ) -> gfx_ui::errors::Result<()> {
        let id = control.id();
        let link = self.clone();
        // Actual unmount, rather than deferred Blur, owns connection retirement. Handler teardown
        // may already have removed Blur callbacks; an old control cannot clear its replacement.
        ctx.on_unmount(id, move |_| {
            if link.target.get_val() == Some(id) {
                link.target.set(None);
                link.focus_visible.set(false);
            }
            Ok(())
        })?;
        let link = self.clone();
        if let Some(label) = self.label.get_val() {
            control.semantic_labelled_by([label]);
        }
        control.on_mounted(ctx, move |_| {
            if link.active.get_val()
                && (!link.explicit_target.get_val() || link.target.get_val() == Some(id))
            {
                if link.target.get_val() != Some(id) {
                    link.focus_visible.set_if_changed(false);
                }
                link.target.set_if_changed(Some(id));
            }
            Ok(())
        });
        let link = self.clone();
        control.on_focused(ctx, move |e| {
            if link.active.get_val() && link.target.get_val() == Some(id) {
                link.focus_visible
                    .set_if_changed(e.event.focus_visible || kind == ControlKind::Text);
            }
            Ok(())
        });
        let link = self.clone();
        control.on_blurred(ctx, move |_| {
            if link.active.get_val() && link.target.get_val() == Some(id) {
                link.focus_visible.set_if_changed(false);
            }
            Ok(())
        });
        Ok(())
    }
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
    #[default(FieldLabelLink::default())]
    link: FieldLabelLink,
}
impl FieldLabel {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.link.label.set(Some(self.id()));
        // A painted focus ring is decoration, never a hit layer above the wrapped native control.
        self.ring.set_enabled(false);
        let link = self.link.clone();
        ctx.on_unmount(self.id(), move |_| {
            link.active.set(false);
            Ok(())
        })?;
        self.bindings.attach(ctx, self.id())
    }
    pub fn link(&self) -> FieldLabelLink {
        self.link.clone()
    }
    /// Associate the visible label with a native control; explicit multi-label lists may use the renderer API.
    pub fn associate<W: Widget>(&self, control: &mut W) {
        control.semantic_labelled_by([self.id()]);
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
        self.drop_events(ctx)?;
        self.bindings.clear();
        self.link.active.set(true);
        self.link.explicit_target.set(props.target.is_some());
        if let Some(id) = props.target {
            if self.link.target.get_val() != Some(id) {
                self.link.focus_visible.set(false);
            }
            self.link.target.set(Some(id));
        } else if !props.has_custom_content {
            // Removing htmlFor from a plain label must not leave its old activation target.
            self.link.target.set(None);
            self.link.focus_visible.set(false);
        }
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
            .line_height(14.0)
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
        let available = self.root.interaction_handle();
        let hover = hovered.clone();
        self.bindings.watch(&disabled, move |value| {
            available.set_enabled(!value);
            if value {
                hover.set_if_changed(false);
            }
        });
        self.root.preserve_focus_on_pointer();
        let target = self.link.target.clone();
        let active = self.link.active.clone();
        self.root.on_clicked(ctx, MouseButton::Left, move |e| {
            if active.get_val()
                && let Some(target) = target.get_val()
            {
                e.request_focus_with_visibility(target, false);
                e.request_activation(target);
            }
            Ok(())
        });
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
        let focus = self.link.focus_visible.clone();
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
                let focused = focus.get_val() && !off.get_val();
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
mod tests {
    use super::*;
    #[test]
    fn wrapped_label_decoration_does_not_occlude_its_native_control() {
        gfx_ui::testing::with_build_context(|ctx| {
            let mut label = FieldLabel::build(ctx).unwrap();
            label
                .configure(
                    ctx,
                    &Theme::default(),
                    &FieldContext::default(),
                    FieldLabelProps {
                        accessible_name: Some("Wrapped"),
                        placement: LabelPlacement::WrappedField,
                        has_custom_content: true,
                        ..Default::default()
                    },
                )
                .unwrap();
            label.width(px(160.0)).height(px(60.0));
            let target = StateCell::new(None);
            let output = target.clone();
            label
                .content
                .handle()
                .push_with::<Rect, _>(move |control, ctx| {
                    control
                        .width(px(16.0))
                        .height(px(16.0))
                        .automation_id("nested-control");
                    control.on_activated(ctx, |_| Ok(()));
                    output.set(Some(control.id()));
                    Ok(())
                })
                .unwrap();
            let snapshot =
                gfx_ui::testing::semantic_snapshot(label.as_mut(), ctx, (160.0, 60.0)).unwrap();
            let id = target.get_val().unwrap();
            let node = snapshot
                .unique_node_by_automation_id("nested-control")
                .unwrap();
            let mut hit = gfx_ui::hit_test::result::BoxHitTestResult::default();
            assert!(
                Widget::hit_test(
                    label.as_ref(),
                    &mut hit,
                    (node.bounds.x + 8.0, node.bounds.y + 8.0),
                    None
                )
                .unwrap()
            );
            assert!(
                hit.entries().iter().any(|entry| entry.target == id),
                "label decoration intercepted the control hit path"
            );
        });
    }
    #[test]
    fn removing_an_explicit_target_disconnects_a_plain_label() {
        gfx_ui::testing::with_build_context(|ctx| {
            let mut target = Rect::build(ctx).unwrap();
            target.width(px(40.0)).height(px(20.0));
            let mut label = FieldLabel::build(ctx).unwrap();
            let theme = Theme::default();
            let field = FieldContext::default();
            label
                .configure(
                    ctx,
                    &theme,
                    &field,
                    FieldLabelProps {
                        text: "Connected",
                        target: Some(target.id()),
                        ..Default::default()
                    },
                )
                .unwrap();
            label
                .configure(
                    ctx,
                    &theme,
                    &field,
                    FieldLabelProps {
                        text: "Plain",
                        ..Default::default()
                    },
                )
                .unwrap();
            assert_eq!(label.link.target.get_val(), None);
        });
    }
}
