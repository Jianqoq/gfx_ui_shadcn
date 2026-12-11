//! Disabled options suppress pointer activation while retaining composite keyboard focus.
use super::{SelectChangeReason, SelectContext, model::Node};
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider, SourceElement},
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    owner::Owner,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget, WidgetEventBindings},
    elements::{DynChildren, Rect, Svg, SvgDescendantDefaults, SvgDescendantStyle, Text},
    input::{ElementState, Key, MouseButton, NamedKey},
    interaction::{PointerDevice, component_event::ActivationSource},
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    text::{TextStyle, TextWrap},
    var::StateCell,
};
#[derive(Clone)]
pub struct SelectItemProps<'a, T: Clone + PartialEq + 'static = String> {
    pub value: T,
    pub label: &'a str,
    pub disabled: Option<&'a StateCell<bool>>,
}
impl<T: Clone + PartialEq + 'static> SelectItemProps<'_, T> {
    pub fn new(value: T, label: &str) -> SelectItemProps<'_, T> {
        SelectItemProps {
            value,
            label,
            disabled: None,
        }
    }
}
#[component(hierarchy:root {label indicator},initialize:initialize,prepare:prepare)]
struct Surface<T: Clone + PartialEq + 'static, W: Widget + StyleExt + 'static> {
    #[child]
    #[opacity]
    pub root: Rect,
    #[child]
    pub label: W,
    #[child]
    pub indicator: Svg,
    #[default(None)]
    owner: Option<Owner>,
    #[default(None)]
    node: Option<Node<T>>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(WidgetEventBindings::default())]
    events: WidgetEventBindings,
    #[default(None)]
    data: Option<Provider>,
    #[default(None)]
    layout_direction: Option<LayoutDirectionReading>,
}
impl<T: Clone + PartialEq + 'static, W: Widget + StyleExt + 'static> Surface<T, W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Select Item")?);
        self.bindings.attach(ctx, self.id())?;
        self.data = Some(Provider::new(ctx, self.root.as_ref())?);
        self.layout_direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.layout_direction.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &SelectContext<T>,
        props: SelectItemProps<'_, T>,
        content: ItemPresentation,
    ) -> gfx_ui::errors::Result<StateCell<gfx_ui::Color>> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let model = context.model()?;
        model.validate(ctx)?;
        self.bindings.clear();
        let flow = self.layout_direction.as_ref().unwrap().flow(&self.bindings);
        self.root.layout_direction(&flow);
        self.label.layout_direction(&flow);
        if let Some(node) = self.node.take() {
            node.retire()
        }
        let disabled = props
            .disabled
            .cloned()
            .unwrap_or_else(|| StateCell::new(false));
        self.root
            .activation_keys(gfx_ui::interaction::ActivationKeys::None);
        let node = Node::new(
            ctx,
            self.root.as_mut(),
            &model,
            props.value,
            props.label.to_owned(),
            disabled.clone(),
        )?;
        self.root
            .semantic_role(SemanticRole::ListBoxOption)
            .accessible_name(props.label.to_owned())
            .flex_direction(flex_row())
            .align_items(align_center())
            .width(pct(100.))
            .gap(px(6.))
            .pad_top(px(4.))
            .pad_bottom(px(4.))
            .pad_left(px(6.))
            .pad_right(px(32.));
        let interaction = self.root.interaction_handle();
        interaction.set_focus_target(true);
        interaction.set_activation_target(true);
        interaction.set_descendant_click_activation(content.authored);
        let data = self.data.as_ref().unwrap();
        data.set_source_element(Some(match content.render {
            SelectItemRender::Default => SourceElement::Other,
            SelectItemRender::Button => SourceElement::Button,
        }));
        let selected = node.selected();
        let highlighted = node.highlighted();
        let unavailable = disabled.clone();
        let attrs = self.bindings.value(
            [
                selected.dependency(),
                highlighted.dependency(),
                unavailable.dependency(),
            ],
            move || {
                let mut attrs = Attributes::default().with("slot", "select-item");
                for (name, present) in [
                    ("selected", selected.get_val()),
                    ("highlighted", highlighted.get_val()),
                    ("disabled", unavailable.get_val()),
                ] {
                    if present {
                        attrs = attrs.with(name, "");
                    }
                }
                attrs
            },
        );
        data.bind(ctx, attrs.as_state())?;
        self.indicator.data(super::skin::CHECK)?;
        self.indicator
            .width(px(16.))
            .height(px(16.))
            .position(absolute())
            .inset_right(px(8.))
            .visible(&node.selected());
        self.indicator
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        let mut events = ctx.replace_widget_event_bindings(self.root.as_ref(), &mut self.events)?;
        let n = node.clone();
        events.set_component_action(move |e| {
            if let Ok(m) = n.model() {
                if let ActivationSource::Pointer { button, .. } = e.event.source {
                    let eligible = e.is_pointer_release_click()
                        || (button == MouseButton::Left
                            && (e.pointer_device() == Some(PointerDevice::Touch)
                                || m.accepts_native_item_click(&n)));
                    if !eligible || !m.view().open.get_val() {
                        return Ok(());
                    }
                }
                m.choose(&n, SelectChangeReason::ItemPress, Some(e.event.source))?;
            }
            Ok(())
        });
        let n = node.clone();
        self.root.on_focused(&mut events, move |e| {
            n.focused().set_if_changed(true);
            if let Ok(m) = n.model()
                && e.event.related_target != Some(e.event.id)
            {
                m.focus_received(&n, e.event.focus_visible);
            }
            Ok(())
        });
        let n = node.clone();
        self.root.on_blurred(&mut events, move |e| {
            n.focused().set_if_changed(false);
            if let Ok(m) = n.model() {
                let next = e.focused_element();
                m.blur_to(&e.build_context()?, next);
            }
            Ok(())
        });
        let n = node.clone();
        self.root.on_hovered(&mut events, move |e| {
            if e.pointer().device() != PointerDevice::Touch
                && !n.disabled()
                && let Ok(m) = n.model()
                && m.state()?.available()
                && m.state()?.highlight_item_on_hover.get_val()
            {
                m.highlight(&n);
                e.request_focus_with_visibility(n.id(), false);
            }
            Ok(())
        });
        let n = node.clone();
        let native_button = content.render == SelectItemRender::Button;
        self.root
            .on_keyboard_input(&mut events, move |e, modifiers| {
                if e.event.state != ElementState::Pressed {
                    return Ok(());
                }
                if let Ok(m) = n.model() {
                    if m.handle_list_key(e, modifiers, Some(n.id()))? {
                        return Ok(());
                    }
                    match &e.event.logical_key {
                        Key::Named(key @ (NamedKey::Enter | NamedKey::Space))
                            if *key == NamedKey::Space
                                || super::accepts_enter(native_button, modifiers) =>
                        {
                            m.choose(
                                &n,
                                SelectChangeReason::ItemPress,
                                Some(ActivationSource::Keyboard),
                            )?;
                        }
                        _ => {}
                    }
                }
                Ok(())
            });
        drop(events);
        let fg = super::skin::item(
            ctx,
            self.root.as_mut(),
            self.indicator.as_mut(),
            &self.bindings,
            theme,
            super::skin::ItemPaint {
                disabled: &disabled,
                focused: &node.focused(),
            },
        )?;
        self.node = Some(node);
        Ok(fg)
    }

    fn measured(&self) {
        if let Some(node) = &self.node {
            node.set_visibility(self.root.is_visible() && self.root.get_base().is_paint_visible());
            let bounds = self.label.get_base().world_bounds();
            node.text_measured(
                self.label.id(),
                crate::anchored::AnchorRect {
                    x: bounds.x0,
                    y: bounds.y0,
                    width: bounds.width(),
                    height: bounds.height(),
                },
            );
        }
    }

    fn hit(
        &self,
        out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        if self.node.as_ref().is_some_and(Node::disabled) {
            Ok(false)
        } else {
            self.hit_test(out, point, clip)
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SelectItemRender {
    /// The ordinary source option element.
    #[default]
    Default,
    /// A button source element with the same option role and keyboard behavior.
    Button,
}

#[derive(Clone, Copy, Default)]
struct ItemPresentation {
    render: SelectItemRender,
    authored: bool,
}

#[derive(gfx_ui::macros::WidgetTrace)]
pub struct SelectItem<T: Clone + PartialEq + 'static = String> {
    #[widget_trace]
    inner: Box<Surface<T, Text>>,
}
impl<T: Clone + PartialEq + 'static> SelectItem<T> {
    fn build_item(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        Ok(Box::new(Self {
            inner: Surface::build(ctx)?,
        }))
    }
    fn prepare_item(
        &mut self,
        ctx: &mut BuildContext,
        visible: bool,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.before_compute_layout(ctx, visible)
    }
    fn measured(
        &mut self,
        _: &mut gfx_ui::scene::scene_ctx::SceneCtx,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.measured();
        Ok(false)
    }
    fn hit_item(
        &self,
        out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        p: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.hit(out, p, clip)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &crate::theme::Theme,
        context: &SelectContext<T>,
        props: SelectItemProps<'_, T>,
    ) -> gfx_ui::errors::Result<()> {
        let label = props.label;
        let fg = self
            .inner
            .configure(ctx, theme, context, props, ItemPresentation::default())?;
        self.inner.label.text(label.to_owned()).flex_grow(1.);
        self.inner
            .label
            .family(FONT_FAMILY)
            .font_size(14.)
            .line_height(20.)
            .color(
                self.inner
                    .bindings
                    .value([fg.dependency()], move || Brush::Solid(fg.get_val())),
            );
        self.inner.label.wrap(TextWrap::None);
        Ok(())
    }
    pub fn label(&self) -> &Text {
        &self.inner.label
    }
    pub fn label_mut(&mut self) -> &mut Text {
        &mut self.inner.label
    }
}
crate::native_alias::native_alias!([<T:Clone+PartialEq+'static>]SelectItem<T> => Surface<T,Text>,build:Self::build_item,before:Self::prepare_item,hit:Self::hit_item,after:Self::measured);

/// A Select option with caller-owned widgets inside its measured ItemText surface.
///
/// Set the text used by typeahead and accessibility through SelectItemProps::label.
/// The same option owns selection and keyboard focus for both source element choices.
#[derive(gfx_ui::macros::WidgetTrace)]
pub struct SelectItemContent<T: Clone + PartialEq + 'static = String> {
    #[widget_trace]
    inner: Box<Surface<T, DynChildren>>,
}

impl<T: Clone + PartialEq + 'static> SelectItemContent<T> {
    fn build_item(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let mut inner = Surface::<T, DynChildren>::build(ctx)?;
        inner
            .label
            .flex_direction(flex_row())
            .flex_grow(1.)
            .flex_shrink(0.)
            .gap(px(8.));
        let id = inner.id();
        ctx.provide_svg_descendant_style(
            id,
            SvgDescendantStyle {
                inherit_current_color: true,
                ..Default::default()
            },
        )?;
        ctx.provide_svg_descendant_defaults(
            id,
            SvgDescendantDefaults {
                size: Some([16.; 2]),
                flex_shrink: Some(0.),
                pointer_events: Some(gfx_ui::interaction::PointerEvents::None),
            },
        )?;
        Ok(Box::new(Self { inner }))
    }

    fn prepare_item(
        &mut self,
        ctx: &mut BuildContext,
        visible: bool,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.before_compute_layout(ctx, visible)
    }

    fn measured(
        &mut self,
        _: &mut gfx_ui::scene::scene_ctx::SceneCtx,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.measured();
        Ok(false)
    }

    fn hit_item(
        &self,
        out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.hit(out, point, clip)
    }

    /// Change the source kind or value while retaining the measured content and its children.
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &SelectContext<T>,
        props: SelectItemProps<'_, T>,
        render: SelectItemRender,
    ) -> gfx_ui::errors::Result<()> {
        let fg = self.inner.configure(
            ctx,
            theme,
            context,
            props,
            ItemPresentation {
                render,
                authored: true,
            },
        )?;
        let text = self
            .inner
            .bindings
            .value([fg.dependency()], move || TextStyle {
                font_size: Some(14.),
                line_height: Some(20.0.into()),
                color: Some(Brush::Solid(fg.get_val())),
                wrap: Some(TextWrap::None),
                ..Default::default()
            });
        ctx.provide_default_text_style(self.inner.id(), text)?;
        Ok(())
    }

    pub fn content(&self) -> &DynChildren {
        &self.inner.label
    }

    pub fn content_mut(&mut self) -> &mut DynChildren {
        &mut self.inner.label
    }
}
crate::native_alias::native_alias!([<T:Clone+PartialEq+'static>]SelectItemContent<T> => Surface<T,DynChildren>,build:Self::build_item,before:Self::prepare_item,hit:Self::hit_item,after:Self::measured);

#[cfg(test)]
mod tests;
