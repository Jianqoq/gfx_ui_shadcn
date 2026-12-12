//! Options retain virtual highlight while the editable input owns actual native focus.
use super::{ComboboxContext, model::Node, row::RowOwner};
use crate::{bindings::Bindings, data::Provider, scoped, style::Style, theme::Theme};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget, WidgetEventBindings, WidgetTraceNode},
    elements::{Rect, Svg, Text},
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::BorderRadius,
    semantics::SemanticRole,
    text::TextStyle,
    var::StateCell,
};
mod rendered;
#[cfg(test)]
mod tests;
use rendered::bind_source;
pub use rendered::{
    ComboboxItemContent, ComboboxItemRootProps, ComboboxItemState, ComboboxItemStyleContext,
    ComboboxItemSurface, ComboboxItemWithRoot,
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
pub struct ComboboxItem<
    T: Clone + PartialEq + 'static = String,
    R: ComboboxItemSurface = Rect,
    W: Widget + StyleExt + WidgetTraceNode + 'static = Text,
> {
    #[child]
    #[opacity]
    pub root: R,
    #[child]
    pub label: W,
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
    #[default(None)]
    data: Option<Provider>,
    #[default(WidgetEventBindings::default())]
    events: WidgetEventBindings,
}
impl<
    T: Clone + PartialEq + 'static,
    R: ComboboxItemSurface,
    W: Widget + StyleExt + WidgetTraceNode + 'static,
> ComboboxItem<T, R, W>
{
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let id = self.root.id();
        let surface = self.root.combobox_item_surface_mut();
        ctx.validate_widget_owner(surface)?;
        if surface.id() != id {
            return Err(anyhow::anyhow!(
                "ComboboxItemSurface must expose a Rect on its authored root"
            )
            .into());
        }
        self.owner = Some(crate::owner::Owner::new(
            ctx,
            self.root.as_ref(),
            "Combobox Item",
        )?);
        self.row = Some(scoped::Reading::new(ctx, self.root.as_ref())?);
        self.data = Some(Provider::new(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.row.as_ref().unwrap().prepare(ctx)
    }
}

impl<T: Clone + PartialEq + 'static> ComboboxItem<T> {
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
        let label = props.label;
        self.configure_part(
            ctx,
            theme,
            context,
            props,
            ComboboxItemRootProps::default(),
            false,
        )?;
        self.label.text(label.to_owned());
        Ok(())
    }
}

impl<
    T: Clone + PartialEq + 'static,
    R: ComboboxItemSurface,
    W: Widget + StyleExt + WidgetTraceNode + 'static,
> ComboboxItem<T, R, W>
{
    fn configure_part(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &ComboboxContext<T>,
        props: ComboboxItemProps<'_, T>,
        presentation: ComboboxItemRootProps<'_>,
        authored: bool,
    ) -> gfx_ui::errors::Result<()> {
        // An equal numeric ID in another window is not ownership of this option.
        self.owner.as_ref().unwrap().validate(ctx)?;
        let m = context.model()?;
        m.validate(ctx)?;
        self.bindings.clear();
        if let Some(old) = self.node.take() {
            old.retire();
        }
        let disabled = props.disabled.cloned().unwrap_or_default();
        let root = self.root.combobox_item_surface_mut();
        let n = Node::new(ctx, root, &m, props.value, props.label, disabled.clone())?;
        let b = &self.bindings;
        bind_source(ctx, self.data.as_ref().unwrap(), b, &n, presentation)?;
        let row = self.row.as_ref().unwrap().value();
        n.bind_row(&row);
        let semantics = root.semantics_handle();
        b.watch(&row, move |row| {
            semantics.set_role(if row.is_some() {
                SemanticRole::GridCell
            } else {
                SemanticRole::ListBoxOption
            });
        });
        root.width(pct(100.))
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.))
            .pad_right(px(32.))
            .accessible_name(props.label.to_owned())
            .semantic_selected(&n.selected())
            .semantic_disabled(&disabled)
            .activation_keys(gfx_ui::interaction::ActivationKeys::None);
        let interaction = root.interaction_handle();
        interaction.set_focus_target(false);
        interaction.set_tab_stop(false);
        interaction.set_activation_target(true);
        interaction.set_descendant_click_activation(authored);
        root.preserve_focus_on_pointer();
        let v = n.visible();
        root.display(&b.cell([v.dependency()], move || {
            if v.get_val() {
                flex()
            } else {
                gfx_ui::lib::taffy::Display::None
            }
        }));
        root.visible(&n.visible());
        let semantics = root.semantics_handle();
        b.watch(&n.visible(), move |visible| {
            semantics.set_excluded(!visible)
        });
        let d = disabled.clone();
        root.opacity(&b.cell([d.dependency()], move || if d.get_val() { 0.5 } else { 1. }));
        let style = theme.style.clone();
        root.pad_left(&b.cell([style.dependency()], move || {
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
        root.pad_top(&padding).pad_bottom(&padding);
        let t = theme.tokens.clone();
        let s = theme.style.clone();
        root.border_radius(&b.cell([t.dependency(), s.dependency()], move || {
            BorderRadius::all(
                t.get_val().radius * if s.get_val() == Style::Nova { 0.8 } else { 0.4 },
            )
        }));
        let t = theme.tokens.clone();
        let h = n.highlighted();
        root.color(b.value([t.dependency(), h.dependency()], move || {
            Brush::Solid(if h.get_val() {
                t.get_val().accent
            } else {
                Color::TRANSPARENT
            })
        }));
        let t = theme.tokens.clone();
        let h = n.highlighted();
        ctx.provide_default_text_style(
            root.id(),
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
        self.label.flex_grow(1.);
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
        self.indicator
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        self.indicator.exclude_from_semantics();
        // Reconfiguration retires just the option's callbacks. Authored activation
        // handlers can decline the component action without moving editor focus.
        let mut events = ctx.replace_widget_event_bindings(root, &mut self.events)?;
        let option = n.clone();
        events.set_component_action(move |e| {
            let source = e.event.source;
            option.choose(&e.build_context()?, Some(source))?;
            Ok(())
        });
        let option = n.clone();
        root.on_accessibility_focus_requested(&mut events, move |e| {
            if let Some(input) = option.accessibility_focus()? {
                e.request_focus(input);
            }
            Ok(())
        });
        root.semantics_handle()
            .set_accessibility_activation_focus(m.input_target());
        let option = n.clone();
        // Source highlights on actual pointer movement, not layout-generated enter events
        // when opening or filtering places a new option under a stationary pointer.
        root.on_mouse_move(&mut events, move |_| option.hover(true));
        let option = n.clone();
        root.on_hovered_out(&mut events, move |_| option.hover(false));
        self.node = Some(n);
        Ok(())
    }
}
