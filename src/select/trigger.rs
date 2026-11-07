//! Open on primary press; owner-delivered release can select a dragged-to popup item.
use super::SelectContext;
use crate::{bindings::Bindings, interaction::Control, owner::Owner, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynChildren, Rect, Svg},
    input::{ElementState, Key, MouseButton, NamedKey},
    interaction::{ActivationKeys, component_event::ActivationSource},
    layout::StyleExt,
    macros::{WidgetTrace, component},
    prelude::*,
    scene::scene_ctx::SceneCtx,
    semantics::{SemanticPopup, SemanticRole},
    var::StateCell,
};
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectSize {
    #[default]
    Default,
    Sm,
}
#[derive(Clone, Copy)]
pub struct SelectTriggerProps<'a> {
    pub size: SelectSize,
    pub accessible_name: Option<&'a str>,
    pub disabled: Option<&'a StateCell<bool>>,
    /// The default button inherits HTML FieldSet disability; custom nonnative roots do not.
    pub native_button: bool,
}
impl Default for SelectTriggerProps<'_> {
    fn default() -> Self {
        Self {
            size: SelectSize::Default,
            accessible_name: None,
            disabled: None,
            native_button: true,
        }
    }
}
#[component(hierarchy:root {surface {content arrow} ring})]
pub(super) struct Surface<W: Widget + StyleExt + 'static> {
    #[child]
    #[opacity]
    pub root: Rect,
    #[child]
    pub surface: Rect,
    #[child]
    pub content: W,
    #[child]
    pub arrow: Svg,
    #[child]
    #[overlay]
    pub ring: Rect,
}
#[derive(WidgetTrace)]
pub struct SelectTrigger<
    T: Clone + PartialEq + 'static = String,
    W: Widget + StyleExt + 'static = DynChildren,
> {
    #[widget_trace]
    inner: Box<Surface<W>>,
    owner: Owner,
    fieldset: crate::fieldset::Reading,
    bindings: Bindings,
    control: Control,
    context: Option<SelectContext<T>>,
    published: bool,
    geometry: StateCell<Option<crate::anchored::AnchorRect>>,
    visible: bool,
}
impl<T: Clone + PartialEq + 'static, W: Widget + StyleExt + WidgetTraceNode + 'static>
    SelectTrigger<T, W>
{
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let inner = Surface::build(ctx)?;
        inner
            .ring
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        let owner = Owner::new(ctx, inner.root.as_ref(), "Select Trigger")?;
        let fieldset = crate::fieldset::Reading::new(ctx, inner.root.as_ref())?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        Ok(Box::new(Self {
            inner,
            owner,
            fieldset,
            bindings,
            control: Control::default(),
            context: None,
            published: false,
            geometry: StateCell::new(None),
            visible: true,
        }))
    }
    fn prepare_trigger(
        &mut self,
        ctx: &mut BuildContext,
        visible: bool,
    ) -> gfx_ui::errors::Result<bool> {
        self.fieldset.prepare(ctx)?;
        if !self.published
            && let Some(context) = &self.context
        {
            // A rejected dynamic Trigger must not replace the committed anchor or move observer.
            context
                .model()?
                .register_trigger(ctx, self.id(), &self.geometry, &self.bindings)?;
            self.published = true;
        }
        let visible = self.inner.before_compute_layout(ctx, visible)?;
        self.visible = visible;
        if !visible {
            self.geometry.set_if_changed(None);
        }
        Ok(visible)
    }
    fn measured(&mut self, _: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
        if !self.visible {
            self.geometry.set_if_changed(None);
            return Ok(false);
        }
        let b = self.inner.root.get_base().world_bounds();
        self.geometry
            .set_if_changed(Some(crate::anchored::AnchorRect {
                x: b.x0,
                y: b.y0,
                width: b.width(),
                height: b.height(),
            }));
        Ok(false)
    }
    fn hit(
        &self,
        out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        p: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.hit_test(out, p, clip)
    }
    pub fn content(&self) -> &W {
        &self.inner.content
    }
    pub fn content_mut(&mut self) -> &mut W {
        &mut self.inner.content
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &SelectContext<T>,
        props: SelectTriggerProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        let model = context.model()?;
        model.validate(ctx)?;
        let document = gfx_ui::elements::SvgDocument::parse(
            super::skin::DOWN,
            theme.tokens.get_val().muted_foreground,
        )?;
        self.inner.root.drop_events(ctx)?;
        self.bindings.clear();
        let view = model.view();
        let own = props.disabled.cloned().unwrap_or_default();
        let root_disabled = view.disabled.clone();
        let base = self
            .bindings
            .cell([own.dependency(), root_disabled.dependency()], move || {
                own.get_val() || root_disabled.get_val()
            })
            .as_state()
            .clone();
        let disabled = if props.native_button {
            self.fieldset.bind_disabled(&self.bindings, &base)
        } else {
            base
        };
        self.control.install_with_keys(
            self.inner.root.as_mut(),
            ctx,
            &self.bindings,
            &disabled,
            ActivationKeys::None,
        );
        let (text, empty) = (view.text.clone(), view.empty.clone());
        let semantic_value =
            self.bindings
                .value([text.dependency(), empty.dependency()], move || {
                    if empty.get_val() {
                        String::new()
                    } else {
                        text.get_ref().clone()
                    }
                });
        self.inner
            .root
            .semantic_role(SemanticRole::ComboBox)
            .semantic_expandable(&view.open)
            .semantic_has_popup(SemanticPopup::ListBox)
            .semantic_controls(model.controlled_list())
            .semantic_value(&semantic_value)
            .semantic_invalid(&view.invalid)
            .semantic_required(&view.required)
            .semantic_read_only(&view.read_only);
        let semantics = self.inner.root.semantics_handle();
        self.bindings.watch(&view.read_only, move |read_only| {
            semantics.set_expansion_action(!read_only)
        });
        if let Some(name) = props.accessible_name {
            self.inner.root.accessible_name(name);
        } else {
            self.inner.root.semantics_handle().clear_name();
        }
        self.published = false;
        let c = context.clone();
        self.inner.root.on_focused(ctx, move |e| {
            if let Ok(m) = c.model() {
                let event = e.event;
                m.trigger_focused(&e.build_context()?, event)?;
            }
            Ok(())
        });
        let c = context.clone();
        self.inner.root.on_blurred(ctx, move |e| {
            if let Ok(m) = c.model() {
                let next = e.focused_element();
                m.blur_to(&e.build_context()?, next);
            }
            Ok(())
        });
        let c = context.clone();
        self.inner
            .root
            .on_mouse_down(ctx, MouseButton::Left, move |e| {
                if let Ok(m) = c.model() {
                    let open = m.state()?.open.get_val();
                    let generation = m.generation();
                    let accepted = m.toggle_trigger(Some(ActivationSource::Pointer {
                        x: e.event.x,
                        y: e.event.y,
                        button: MouseButton::Left,
                        modifiers: e.event.modifiers,
                    }))?;
                    if accepted && !open && m.generation() == generation {
                        m.begin_pointer(e.event.id, true, e.event.y)?;
                    }
                }
                Ok(())
            });
        let c = context.clone();
        self.inner
            .root
            .on_mouse_up(ctx, MouseButton::Left, move |e| {
                if let Ok(m) = c.model() {
                    m.release_pointer(e.pointer(), e.event)?;
                }
                Ok(())
            });
        let c = context.clone();
        self.inner.root.on_activated(ctx, move |e| {
            if !matches!(e.event.source, ActivationSource::Pointer { .. })
                && let Ok(m) = c.model()
            {
                m.toggle_trigger(Some(e.event.source))?;
            }
            Ok(())
        });
        let c = context.clone();
        self.inner.root.on_keyboard_input(ctx, move |e, modifiers| {
            if e.event.state != ElementState::Pressed {
                return Ok(());
            }
            let Ok(m) = c.model() else { return Ok(()) };
            let state = m.state()?;
            if !state.available() {
                return Ok(());
            }
            if let Some(c) = m.character(&e.event.logical_key, modifiers) {
                if let Some(id) = m.typeahead(c)? {
                    e.request_focus(id);
                }
                return Ok(());
            }
            match &e.event.logical_key {
                Key::Named(
                    key
                    @ (NamedKey::ArrowUp | NamedKey::ArrowDown | NamedKey::Home | NamedKey::End),
                ) => {
                    if let Some(id) = m.navigate_trigger(*key)? {
                        e.request_focus(id);
                    }
                }
                Key::Named(NamedKey::Enter | NamedKey::Space) => {
                    m.toggle_trigger(Some(ActivationSource::Keyboard))?;
                }

                _ => {}
            }
            Ok(())
        });
        self.inner
            .arrow
            .document(document)
            .pixel_snap(false)
            .width(px(16.))
            .height(px(16.))
            .flex_shrink(0.);
        // CSS :disabled opacity covers the whole button, including its overflowing ring.
        // A custom span's authored aria-disabled state does not match that pseudo-class.
        let mut paint = view;
        paint.disabled = if props.native_button {
            disabled
        } else {
            StateCell::new(false)
        };
        super::skin::trigger(
            ctx,
            &mut self.inner,
            &self.bindings,
            theme,
            paint,
            self.control.state.clone(),
            props.size,
        )?;
        self.context = Some(context.clone());
        Ok(())
    }
}
crate::native_alias::native_alias!([<T:Clone+PartialEq+'static,W:Widget+StyleExt+WidgetTraceNode+'static>]SelectTrigger<T,W> => Surface<W>,build:Self::construct,before:Self::prepare_trigger,hit:Self::hit,after:Self::measured);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_hidden_trigger_withdraws_its_last_world_geometry() {
        gfx_ui::testing::with_build_context(|ctx| {
            let mut trigger = SelectTrigger::<String>::build(ctx).unwrap();
            trigger.geometry.set(Some(crate::anchored::AnchorRect {
                x: 12.,
                y: 20.,
                width: 220.,
                height: 32.,
            }));
            trigger.before_compute_layout(ctx, false).unwrap();
            assert!(trigger.geometry.get_val().is_none());
        });
    }
}
