//! Options retain virtual highlight while the editable input owns actual native focus.
use super::{ComboboxContext, model::Node, row::RowOwner};
use crate::{bindings::Bindings, scoped, style::Style, theme::Theme};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{Rect, Svg, Text},
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::BorderRadius,
    semantics::SemanticRole,
    text::TextStyle,
    var::StateCell,
};
#[derive(Clone)]
pub struct ComboboxItemProps<'a, T: Clone + PartialEq + 'static = String> {
    pub value: T,
    pub label: &'a str,
    pub disabled: Option<&'a StateCell<bool>>,
}
impl<T: Clone + PartialEq + 'static> ComboboxItemProps<'_, T> {
    pub fn new(value: T, label: &str) -> ComboboxItemProps<'_, T> {
        ComboboxItemProps {
            value,
            label,
            disabled: None,
        }
    }
}
#[component(hierarchy:root {label indicator},initialize:initialize,prepare:prepare)]
pub struct ComboboxItem<T: Clone + PartialEq + 'static = String> {
    #[child]
    #[opacity]
    pub root: Rect,
    #[child]
    pub label: Text,
    #[child]
    pub indicator: Svg,
    #[default(None)]
    node: Option<Node<T>>,
    #[default(None)]
    owner: Option<crate::owner::Owner>,
    #[default(None)]
    row: Option<scoped::Reading<Option<RowOwner>>>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<T: Clone + PartialEq + 'static> ComboboxItem<T> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(crate::owner::Owner::new(
            ctx,
            self.root.as_ref(),
            "Combobox Item",
        )?);
        self.row = Some(scoped::Reading::new(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.row.as_ref().unwrap().prepare(ctx)
    }
    /// Bind a function-child Collection row, retaining current payloads after keyed updates.
    pub fn configure_collection_item(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &ComboboxContext<T>,
        item: super::ComboboxCollectionItem<T>,
        disabled: Option<&StateCell<bool>>,
    ) -> gfx_ui::errors::Result<()> {
        // Reject foreign parts before invoking application serializers.
        self.owner.as_ref().unwrap().validate(ctx)?;
        context.model()?.validate(ctx)?;
        let value = item.value.get_ref().clone();
        let label = (context.state()?.label)(&value);
        self.configure(
            ctx,
            theme,
            context,
            ComboboxItemProps {
                value,
                label: &label,
                disabled,
            },
        )?;
        self.node.as_ref().unwrap().bind_value(&item.value);
        let value = item.value.clone();
        let c = context.clone();
        let label = self.bindings.value([value.dependency()], move || {
            let value = value.get_ref().clone();
            c.state()
                .map_or_else(|_| String::new(), |state| (state.label)(&value))
        });
        self.node.as_ref().unwrap().bind_text(label.as_state());
        self.root.accessible_name(&label);
        self.label.text(label);
        Ok(())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &ComboboxContext<T>,
        props: ComboboxItemProps<'_, T>,
    ) -> gfx_ui::errors::Result<()> {
        // An equal numeric ID in another window is not ownership of this option.
        self.owner.as_ref().unwrap().validate(ctx)?;
        let m = context.model()?;
        m.validate(ctx)?;
        ctx.remove_events(self.id())?;
        self.bindings.clear();
        if let Some(old) = self.node.take() {
            old.retire();
        }
        let disabled = props.disabled.cloned().unwrap_or_default();
        let n = Node::new(
            ctx,
            self.root.as_ref(),
            &m,
            props.value,
            props.label,
            disabled.clone(),
        )?;
        let b = &self.bindings;
        let row = self.row.as_ref().unwrap().value();
        n.bind_row(&row);
        let semantics = self.root.semantics_handle();
        b.watch(&row, move |row| {
            semantics.set_role(if row.is_some() {
                SemanticRole::GridCell
            } else {
                SemanticRole::ListBoxOption
            });
        });
        self.root
            .width(pct(100.))
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.))
            .pad_right(px(32.))
            .accessible_name(props.label.to_owned())
            .semantic_selected(&n.selected())
            .semantic_disabled(&disabled)
            .activation_keys(gfx_ui::interaction::ActivationKeys::None);
        self.root.interaction_handle().set_focus_target(false);
        self.root.interaction_handle().set_tab_stop(false);
        let v = n.visible();
        self.root.display(&b.cell([v.dependency()], move || {
            if v.get_val() {
                flex()
            } else {
                gfx_ui::lib::taffy::Display::None
            }
        }));
        self.root.visible(&n.visible());
        let semantics = self.root.semantics_handle();
        b.watch(&n.visible(), move |visible| {
            semantics.set_excluded(!visible)
        });
        let d = disabled.clone();
        self.root
            .opacity(&b.cell([d.dependency()], move || if d.get_val() { 0.5 } else { 1. }));
        let style = theme.style.clone();
        self.root.pad_left(&b.cell([style.dependency()], move || {
            gfx_ui::lib::taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                6.
            } else {
                8.
            })
        }));
        let style = theme.style.clone();
        let padding = b.cell([style.dependency()], move || {
            gfx_ui::lib::taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                4.
            } else {
                6.
            })
        });
        self.root.pad_top(&padding).pad_bottom(&padding);
        let t = theme.tokens.clone();
        let s = theme.style.clone();
        self.root
            .border_radius(&b.cell([t.dependency(), s.dependency()], move || {
                BorderRadius::all(
                    t.get_val().radius * if s.get_val() == Style::Nova { 0.8 } else { 0.4 },
                )
            }));
        let t = theme.tokens.clone();
        let h = n.highlighted();
        self.root
            .color(b.value([t.dependency(), h.dependency()], move || {
                Brush::Solid(if h.get_val() {
                    t.get_val().accent
                } else {
                    Color::TRANSPARENT
                })
            }));
        let t = theme.tokens.clone();
        let h = n.highlighted();
        ctx.provide_default_text_style(
            self.id(),
            b.value([t.dependency(), h.dependency()], move || TextStyle {
                font_size: Some(14.),
                line_height: Some(20.0.into()),
                color: Some(Brush::Solid(if h.get_val() {
                    t.get_val().accent_foreground
                } else {
                    t.get_val().popover_foreground
                })),
                ..Default::default()
            }),
        )?;
        self.label.text(props.label.to_owned()).flex_grow(1.);
        self.indicator.data(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m20 6-11 11-5-5"/></svg>"#)?;
        self.indicator
            .width(px(16.))
            .height(px(16.))
            .position(absolute())
            .inset_right(px(8.))
            .visible(&n.selected());
        let t = theme.tokens.clone();
        let highlighted = n.highlighted();
        self.indicator.current_color(&b.cell(
            [t.dependency(), highlighted.dependency()],
            move || {
                if highlighted.get_val() {
                    t.get_val().accent_foreground
                } else {
                    t.get_val().popover_foreground
                }
            },
        ));
        self.indicator.exclude_from_semantics();
        let option = n.clone();
        self.root.on_activated_preserving_focus(ctx, move |e| {
            let source = e.event.source;
            option.choose(&e.build_context()?, Some(source))?;
            Ok(())
        });
        let option = n.clone();
        self.root.on_accessibility_focus_requested(ctx, move |e| {
            if let Some(input) = option.accessibility_focus()? {
                e.request_focus(input);
            }
            Ok(())
        });
        self.root
            .semantics_handle()
            .set_accessibility_activation_focus(m.input_target());
        let option = n.clone();
        // Source highlights on actual pointer movement, not layout-generated enter events
        // when opening or filtering places a new option under a stationary pointer.
        self.root.on_mouse_move(ctx, move |_| option.hover(true));
        let option = n.clone();
        self.root.on_hovered_out(ctx, move |_| option.hover(false));
        self.node = Some(n);
        Ok(())
    }
}
