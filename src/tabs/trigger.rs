//! One native tab hit/focus root. Disabled tabs still accept composite keyboard focus.
mod skin;
use super::{
    TabsListContext,
    model::{Kind, Node},
};
use crate::owner::Owner;
use crate::{bindings::Bindings, interaction::Control, native_alias::native_alias, theme::Theme};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{Rect, Text},
    input::{ElementState, Key, NamedKey},
    layout::StyleExt,
    macros::{WidgetTrace, component},
    prelude::*,
    semantics::SemanticRole,
    text::TextWrap,
    var::StateCell,
};
#[derive(Clone)]
pub struct TabsTriggerProps<'a, T: Clone + PartialEq + 'static = usize> {
    pub value: T,
    pub label: &'a str,
    pub accessible_name: Option<&'a str>,
    pub disabled: Option<&'a StateCell<bool>>,
}
impl<T: Clone + PartialEq + 'static> TabsTriggerProps<'_, T> {
    pub fn new(value: T, label: &str) -> TabsTriggerProps<'_, T> {
        TabsTriggerProps {
            value,
            label,
            accessible_name: None,
            disabled: None,
        }
    }
}
#[component(hierarchy:root {surface {content} line ring})]
struct Surface<W: Widget + StyleExt + 'static> {
    #[child]
    root: Rect,
    #[child]
    #[opacity]
    surface: Rect,
    #[child]
    content: W,
    #[child]
    #[overlay]
    #[opacity]
    line: Rect,
    #[child]
    #[overlay]
    ring: Rect,
}
#[derive(WidgetTrace)]
pub struct TabsTrigger<
    T: Clone + PartialEq + 'static = usize,
    W: Widget + StyleExt + 'static = Text,
> {
    #[widget_trace]
    inner: Box<Surface<W>>,
    bindings: Bindings,
    control: Control,
    node: Option<Node<T>>,
    disabled: StateCell<bool>,
    owner: Owner,
    _source_element: crate::data::Provider,
}
impl<T: Clone + PartialEq + 'static, W: Widget + StyleExt + WidgetTraceNode + 'static>
    TabsTrigger<T, W>
{
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let inner = Surface::build(ctx)?;
        inner
            .ring
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        let owner = Owner::new(ctx, inner.root.as_ref(), "Tabs Trigger")?;
        let source_element = crate::data::Provider::button(ctx, inner.root.as_ref())?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        Ok(Box::new(Self {
            inner,
            bindings,
            control: Control::default(),
            node: None,
            disabled: StateCell::new(false),
            owner,
            _source_element: source_element,
        }))
    }
    fn before_scope(&mut self, ctx: &mut BuildContext, v: bool) -> gfx_ui::errors::Result<bool> {
        self.owner.validate(ctx)?;
        if let Some(n) = &self.node
            && let Ok(model) = n.model()
        {
            model.prepare(ctx)?;
        }
        self.inner.before_compute_layout(ctx, v)
    }
    fn hit_scope(
        &self,
        r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        p: (f32, f32),
        c: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        if self.disabled.get_val() {
            Ok(false)
        } else {
            self.inner.hit_test(r, p, c)
        }
    }
    pub fn content(&self) -> &W {
        &self.inner.content
    }
    pub fn content_mut(&mut self) -> &mut W {
        &mut self.inner.content
    }
    pub fn configure_custom(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        list: &TabsListContext<T>,
        value: T,
        disabled: Option<&StateCell<bool>>,
        name: Option<&str>,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_part(
            ctx,
            theme,
            list,
            TabsTriggerProps {
                value,
                label: "",
                accessible_name: name,
                disabled,
            },
        )
    }

    fn configure_part(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        list: &TabsListContext<T>,
        props: TabsTriggerProps<'_, T>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        let model = list.validate(ctx)?;
        let orientation = model.state()?.orientation;
        self.inner.root.drop_events(ctx)?;
        self.bindings.clear();
        if let Some(old) = self.node.take() {
            old.retire();
        }
        self.disabled = props.disabled.cloned().unwrap_or_default();
        let node = Node::new(
            ctx,
            self.inner.root.as_mut(),
            &model,
            Kind::Tab,
            Some(list.id),
            props.value,
            self.disabled.clone(),
        )?;
        self.control.install(
            self.inner.root.as_mut(),
            ctx,
            &self.bindings,
            &StateCell::new(false),
        );
        let authored_name = props.accessible_name.filter(|name| !name.trim().is_empty());
        crate::label::LabelLink::use_native_reference(
            ctx,
            self.inner.root.as_mut(),
            true,
            authored_name.is_some(),
        )?;
        self.inner
            .root
            .semantics_handle()
            .set_name_from_descendant_text(props.label.is_empty());
        self.inner
            .root
            .semantic_role(SemanticRole::Tab)
            .semantic_selected(&node.selected())
            .semantic_disabled(&self.disabled)
            .accessible_name(authored_name.unwrap_or(props.label))
            .color(Color::TRANSPARENT)
            .flex_grow(1.0)
            .flex_direction(flex_row());
        skin::bind(
            ctx,
            self.inner.as_mut(),
            &self.bindings,
            theme,
            skin::Inputs {
                selected: node.selected(),
                disabled: self.disabled.clone(),
                orientation,
                variant: list.state.variant.clone(),
                interaction: self.control.state.clone(),
            },
        )?;
        let n = node.clone();
        self.inner.root.on_activated(ctx, move |e| {
            if let Ok(model) = n.model() {
                model.request(&n, Some(e.event.source))?;
            }
            Ok(())
        });
        let n = node.clone();
        let state = list.state.clone();
        self.inner.root.on_focused(ctx, move |e| {
            if let Ok(model) = n.model() {
                model.focus(&n);
                if !n.disabled() && state.activate_on_focus.get_val() {
                    e.request_activation(n.id());
                }
            }
            Ok(())
        });
        let n = node.clone();
        self.inner.root.on_blurred(ctx, move |_| {
            if let Ok(model) = n.model() {
                model.blur(&n);
            }
            Ok(())
        });
        let n = node.clone();
        let state = list.state.clone();
        self.inner.root.on_keyboard_input(ctx, move |e, _| {
            if e.event.state == ElementState::Pressed
                && let Key::Named(
                    key @ (NamedKey::ArrowLeft
                    | NamedKey::ArrowRight
                    | NamedKey::ArrowUp
                    | NamedKey::ArrowDown
                    | NamedKey::Home
                    | NamedKey::End),
                ) = e.event.logical_key
                && let Ok(model) = n.model()
                && let Some(id) = model.target(&n, key, &state)
            {
                e.request_focus(id);
            }
            Ok(())
        });
        let n = node.clone();
        self.inner.root.on_pos_update(ctx, move |e| {
            if let Some(position) = e.global_pos(n.id()) {
                n.set_position(position);
            }
            Ok(())
        });
        self.node = Some(node);
        Ok(())
    }
}
impl<T: Clone + PartialEq + 'static> TabsTrigger<T, Text> {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        list: &TabsListContext<T>,
        props: TabsTriggerProps<'_, T>,
    ) -> gfx_ui::errors::Result<()> {
        let label = props.label;
        self.configure_part(ctx, theme, list, props)?;
        self.inner
            .content
            .text(label.to_owned())
            .wrap(TextWrap::None);
        Ok(())
    }
}
native_alias!([<T:Clone+PartialEq+'static,W:Widget+StyleExt+WidgetTraceNode+'static>] TabsTrigger<T,W> =>Surface<W>,build:Self::construct,before:Self::before_scope,hit:Self::hit_scope);
