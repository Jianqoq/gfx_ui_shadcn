//! Disabled options suppress pointer activation while retaining composite keyboard focus.
use super::{SelectChangeReason, SelectContext, model::Node};
use crate::{bindings::Bindings, owner::Owner};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{Rect, Svg, Text},
    input::{ElementState, Key, MouseButton, NamedKey},
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    text::TextWrap,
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
#[component(hierarchy:root {label indicator},initialize:initialize)]
struct Surface<T: Clone + PartialEq + 'static = String> {
    #[child]
    #[opacity]
    pub root: Rect,
    #[child]
    pub label: Text,
    #[child]
    pub indicator: Svg,
    #[default(None)]
    owner: Option<Owner>,
    #[default(None)]
    node: Option<Node<T>>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<T: Clone + PartialEq + 'static> Surface<T> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Select Item")?);
        self.bindings.attach(ctx, self.id())?;
        Ok(())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &crate::theme::Theme,
        context: &SelectContext<T>,
        props: SelectItemProps<'_, T>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let model = context.model()?;
        model.validate(ctx)?;
        self.root.drop_events(ctx)?;
        self.bindings.clear();
        if let Some(node) = self.node.take() {
            node.retire()
        }
        let disabled = props
            .disabled
            .cloned()
            .unwrap_or_else(|| StateCell::new(false));
        let inherited = model.view().disabled;
        let local = disabled;
        let disabled = self
            .bindings
            .cell([inherited.dependency(), local.dependency()], move || {
                inherited.get_val() || local.get_val()
            })
            .as_state()
            .clone();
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
        self.label.text(props.label.to_owned()).flex_grow(1.);
        self.label.wrap(TextWrap::None);
        self.indicator.data(super::skin::CHECK)?;
        self.indicator
            .width(px(16.))
            .height(px(16.))
            .position(absolute())
            .inset_right(px(8.))
            .visible(&node.selected());
        let n = node.clone();
        self.root.on_mouse_down(ctx, MouseButton::Left, move |e| {
            if let Ok(m) = n.model() {
                m.begin_pointer(n.id(), false, e.event.y)?;
            }
            Ok(())
        });
        let n = node.clone();
        self.root.on_mouse_up(ctx, MouseButton::Left, move |e| {
            if let Ok(m) = n.model() {
                m.release_pointer(e.pointer(), e.event)?;
            }
            Ok(())
        });
        let n = node.clone();
        self.root.on_activated(ctx, move |e| {
            if let Ok(m) = n.model()
                && (!matches!(
                    e.event.source,
                    gfx_ui::interaction::component_event::ActivationSource::Pointer { .. }
                ) || m.take_item_click(n.id()))
            {
                m.choose(&n, SelectChangeReason::ItemPress, Some(e.event.source))?;
            }
            Ok(())
        });
        let n = node.clone();
        self.root.on_focused(ctx, move |e| {
            n.focused().set_if_changed(true);
            if let Ok(m) = n.model()
                && e.event.related_target != Some(e.event.id)
            {
                m.focus_received(&n, e.event.focus_visible);
            }
            Ok(())
        });
        let n = node.clone();
        self.root.on_blurred(ctx, move |e| {
            n.focused().set_if_changed(false);
            if let Ok(m) = n.model() {
                let next = e.focused_element();
                m.blur_to(&e.build_context()?, next);
            }
            Ok(())
        });
        let n = node.clone();
        self.root.on_hovered(ctx, move |e| {
            if !n.disabled()
                && let Ok(m) = n.model()
                && m.state()?.highlight_item_on_hover.get_val()
            {
                m.highlight(&n);
                e.request_focus_with_visibility(n.id(), false);
            }
            Ok(())
        });
        let n = node.clone();
        self.root.on_keyboard_input(ctx, move |e, modifiers| {
            if e.event.state != ElementState::Pressed {
                return Ok(());
            }
            if let Ok(m) = n.model() {
                if let Some(c) = m.character(&e.event.logical_key, modifiers) {
                    if let Some(id) = m.typeahead(c)? {
                        e.request_focus(id);
                    }
                    return Ok(());
                }
                match &e.event.logical_key {
                    Key::Named(
                        key @ (NamedKey::ArrowUp
                        | NamedKey::ArrowDown
                        | NamedKey::Home
                        | NamedKey::End),
                    ) => {
                        if let Some(id) = m.navigate(Some(n.id()), *key) {
                            e.request_focus(id);
                        }
                    }
                    Key::Named(NamedKey::Enter | NamedKey::Space) => {
                        m.choose(
                            &n,
                            SelectChangeReason::ItemPress,
                            Some(gfx_ui::interaction::component_event::ActivationSource::Keyboard),
                        )?;
                    }
                    _ => {}
                }
            }
            Ok(())
        });
        super::skin::item(
            ctx,
            self.root.as_mut(),
            self.label.as_mut(),
            self.indicator.as_mut(),
            &self.bindings,
            theme,
            super::skin::ItemPaint {
                disabled: &disabled,
                focused: &node.focused(),
            },
        )?;
        self.node = Some(node);
        Ok(())
    }
}

#[derive(gfx_ui::macros::WidgetTrace)]
pub struct SelectItem<T: Clone + PartialEq + 'static = String> {
    #[widget_trace]
    inner: Box<Surface<T>>,
}
impl<T: Clone + PartialEq + 'static> SelectItem<T> {
    fn build_item(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        Ok(Box::new(Self {
            inner: Surface::build(ctx)?,
        }))
    }
    fn prepare_item(&mut self, ctx: &mut BuildContext, v: bool) -> gfx_ui::errors::Result<bool> {
        self.inner.before_compute_layout(ctx, v)
    }
    fn measured(
        &mut self,
        _: &mut gfx_ui::scene::scene_ctx::SceneCtx,
    ) -> gfx_ui::errors::Result<bool> {
        let rect = |b: gfx_ui::lib::peniko::kurbo::Rect| crate::anchored::AnchorRect {
            x: b.x0,
            y: b.y0,
            width: b.width(),
            height: b.height(),
        };
        if let Some(n) = &self.inner.node {
            n.text_measured(rect(self.inner.label.get_base().world_bounds()));
        }
        Ok(false)
    }
    fn hit_item(
        &self,
        out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        p: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        if self.inner.node.as_ref().is_some_and(|n| n.disabled()) {
            Ok(false)
        } else {
            self.inner.hit_test(out, p, clip)
        }
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &crate::theme::Theme,
        context: &SelectContext<T>,
        props: SelectItemProps<'_, T>,
    ) -> gfx_ui::errors::Result<()> {
        self.inner.configure(ctx, theme, context, props)
    }
    pub fn label(&self) -> &Text {
        &self.inner.label
    }
    pub fn label_mut(&mut self) -> &mut Text {
        &mut self.inner.label
    }
}
crate::native_alias::native_alias!([<T:Clone+PartialEq+'static>]SelectItem<T> => Surface<T>,build:Self::build_item,before:Self::prepare_item,hit:Self::hit_item,after:Self::measured);
