//! Mouse press opens the popup for drag selection. Touch opens after a completed tap.
use super::{SelectContext, SelectTriggerStyle};
use crate::{
    bindings::Bindings,
    button_group::{ButtonGroupItem, ButtonGroupMember},
    data::{Attributes, Provider, SourceElement},
    interaction::{ButtonAvailability, Control},
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    owner::Owner,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetEventBindings, WidgetTraceNode},
    elements::{DynChildren, Rect, Svg},
    input::{ElementState, Key, MouseButton, NamedKey},
    interaction::{ActivationKeys, PointerDevice, component_event::ActivationSource},
    layout::StyleExt,
    macros::{WidgetTrace, component},
    prelude::*,
    scene::scene_ctx::SceneCtx,
    semantics::{SemanticPopup, SemanticRole},
    var::{State, StateCell},
};
use std::{any::TypeId, rc::Rc};

mod rendered;
pub(super) use rendered::popup_side_data;
pub use rendered::{
    SelectTriggerRenderContext, SelectTriggerRootProps, SelectTriggerState, SelectTriggerSurface,
};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
pub(super) struct Surface<W: Widget + StyleExt + 'static, R: SelectTriggerSurface = Rect> {
    #[child]
    pub root: R,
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
pub type SelectTrigger<T = String, W = DynChildren> = SelectTriggerWithRoot<Rect, T, W>;

/// A Select Trigger whose source, focus target and application callbacks share the authored root.
#[derive(WidgetTrace)]
pub struct SelectTriggerWithRoot<
    R: SelectTriggerSurface,
    T: Clone + PartialEq + 'static = String,
    W: Widget + StyleExt + 'static = DynChildren,
> {
    #[widget_trace]
    inner: Box<Surface<W, R>>,
    owner: Owner,
    fieldset: crate::fieldset::Reading,
    layout_direction: LayoutDirectionReading,
    data: Provider,
    _assembly: [Provider; 2],
    _content_host: Option<Provider>,
    bindings: Bindings,
    events: WidgetEventBindings,
    control: Control,
    context: Option<SelectContext<T>>,
    group: Option<ButtonGroupItem>,
    published: bool,
    geometry: StateCell<Option<crate::anchored::AnchorRect>>,
    visible: bool,
}
impl<
    R: SelectTriggerSurface,
    T: Clone + PartialEq + 'static,
    W: Widget + StyleExt + WidgetTraceNode + 'static,
> SelectTriggerWithRoot<R, T, W>
{
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let mut inner = Surface::<W, R>::build(ctx)?;
        let id = inner.root.id();
        let rect = inner.root.select_trigger_surface_mut();
        ctx.validate_widget_owner(rect)?;
        if rect.id() != id {
            return Err(
                anyhow::anyhow!("Select Trigger surface must be on its authored root").into(),
            );
        }
        inner
            .ring
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        let owner = Owner::new(ctx, inner.root.as_ref(), "Select Trigger")?;
        let fieldset = crate::fieldset::Reading::new(ctx, inner.root.as_ref())?;
        let layout_direction = use_layout_direction(ctx, inner.root.as_ref())?;
        let data = Provider::button(ctx, inner.root.as_ref())?;
        let assembly = [
            Provider::children_host(ctx, inner.surface.as_ref())?,
            Provider::children_host(ctx, inner.ring.as_ref())?,
        ];
        let content_host = (TypeId::of::<W>() == TypeId::of::<DynChildren>())
            .then(|| Provider::children_host(ctx, inner.content.as_ref()))
            .transpose()?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        let control = Control::default();
        control.observe_space_cancellation(ctx, inner.id())?;
        Ok(Box::new(Self {
            inner,
            owner,
            fieldset,
            layout_direction,
            data,
            _assembly: assembly,
            _content_host: content_host,
            bindings,
            events: WidgetEventBindings::default(),
            control,
            context: None,
            group: None,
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
        self.layout_direction.prepare(ctx)?;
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
    pub fn rendered_root(&self) -> &R {
        self.inner.root.as_ref()
    }

    pub fn rendered_root_mut(&mut self) -> &mut R {
        self.inner.root.as_mut()
    }

    pub fn content(&self) -> &W {
        &self.inner.content
    }
    pub fn content_mut(&mut self) -> &mut W {
        &mut self.inner.content
    }
    /// Style the visible trigger surface after `configure`.
    pub fn surface_mut(&mut self) -> &mut Rect {
        &mut self.inner.surface
    }
    /// Style the decorative chevron after `configure`.
    pub fn chevron_mut(&mut self) -> &mut Svg {
        &mut self.inner.arrow
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &SelectContext<T>,
        props: SelectTriggerProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_inner(ctx, theme, context, props, None, None)
            .map(|_| ())
    }
    /// Apply an instance-local color policy after the pinned source recipe.
    /// Color dependencies retarget motion without resolving layout or changing selection behavior.
    pub fn configure_with_style<S: SelectTriggerStyle>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &SelectContext<T>,
        props: SelectTriggerProps<'_>,
        style: S,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_inner(ctx, theme, context, props, None, Some(Rc::new(style)))
            .map(|_| ())
    }
    /// Install the Select recipe and behavior on the caller's root, then bind its authored state.
    pub fn configure_rendered(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &SelectContext<T>,
        props: SelectTriggerProps<'_>,
        root: SelectTriggerRootProps<'_>,
        render: impl FnOnce(&mut R, &SelectTriggerRenderContext<'_, T>),
    ) -> gfx_ui::errors::Result<()> {
        let disabled = self.configure_inner(ctx, theme, context, props, Some(root), None)?;
        let model = context.model()?;
        render(
            self.inner.root.as_mut(),
            &SelectTriggerRenderContext {
                bindings: &self.bindings,
                value: model.value_state(),
                disabled,
                view: model.view(),
            },
        );
        Ok(())
    }

    fn configure_inner(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &SelectContext<T>,
        props: SelectTriggerProps<'_>,
        authored: Option<SelectTriggerRootProps<'_>>,
        style: Option<Rc<dyn SelectTriggerStyle>>,
    ) -> gfx_ui::errors::Result<StateCell<bool>> {
        self.owner.validate(ctx)?;
        let model = context.model()?;
        model.validate(ctx)?;
        let document = gfx_ui::elements::SvgDocument::parse(
            super::skin::DOWN,
            theme.tokens.get_val().muted_foreground,
        )?;
        self.bindings.clear();
        let view = model.view();
        self.data.bind_source_expanded(Some(&view.open));
        let has_authored_root = authored.is_some();
        let root_props = authored.unwrap_or(SelectTriggerRootProps {
            source_element: if props.native_button {
                SourceElement::Button
            } else {
                SourceElement::Other
            },
            attributes: None,
        });
        let extra = root_props.attributes.cloned();
        self.data
            .set_source_element(Some(root_props.source_element));
        let own = props.disabled.cloned().unwrap_or_default();
        let root_disabled = view.disabled.clone();
        let base = self
            .bindings
            .cell([own.dependency(), root_disabled.dependency()], move || {
                own.get_val() || root_disabled.get_val()
            })
            .as_state()
            .clone();
        let availability = ButtonAvailability::new(
            &self.bindings,
            &self.fieldset,
            &base,
            props.native_button,
            false,
        );
        let size = match props.size {
            SelectSize::Default => "default",
            SelectSize::Sm => "sm",
        };
        let (empty, open, read_only) = (
            view.empty.clone(),
            view.open.clone(),
            view.read_only.clone(),
        );
        // HTML Fieldset's native disability is already carried separately from Base's data flag.
        let popup_side = view.popup_side.clone();
        let dependencies = [
            empty.dependency(),
            open.dependency(),
            read_only.dependency(),
            base.dependency(),
            popup_side.dependency(),
        ]
        .into_iter()
        .chain(extra.as_ref().map(State::dependency));
        let source_disabled = base.clone();
        let attributes = self.bindings.value(dependencies, move || {
            let mut attrs = Attributes::default()
                .with("slot", "select-trigger")
                .with("size", size);
            for (name, present) in [
                ("placeholder", empty.get_val()),
                ("popup-open", open.get_val()),
                ("pressed", open.get_val()),
                ("readonly", read_only.get_val()),
                ("disabled", source_disabled.get_val()),
            ] {
                if present {
                    attrs = attrs.with(name, "");
                }
            }
            if let Some(side) = popup_side.get_val() {
                attrs = attrs.with("popup-side", rendered::popup_side_data(side));
            }
            if let Some(extra) = &extra {
                attrs.overlay(&extra.get_ref());
            }
            attrs
        });
        self.data.bind(ctx, attributes.as_state())?;
        let native_button = props.native_button;
        let interaction = self.inner.root.interaction_handle();
        interaction.set_enter_activation_repeats(true);
        interaction.set_descendant_click_activation(has_authored_root);
        interaction.set_space_capture_repeats(native_button);
        interaction.set_space_activation_on_focused_release(!native_button);
        let (text, placeholder, authored) = (
            view.text.clone(),
            view.show_placeholder.clone(),
            view.authored_value.clone(),
        );
        let semantic_value = self.bindings.value(
            [
                text.dependency(),
                placeholder.dependency(),
                authored.dependency(),
            ],
            move || {
                if let Some(value) = authored.get_ref().as_ref() {
                    value.clone()
                } else if placeholder.get_val() {
                    String::new()
                } else {
                    text.get_ref().clone()
                }
            },
        );
        self.inner
            .root
            .select_trigger_surface_mut()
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
        let authored_name = props.accessible_name.filter(|name| !name.trim().is_empty());
        crate::label::LabelLink::use_native_reference(
            ctx,
            self.inner.root.as_mut(),
            props.native_button,
            authored_name.is_some(),
        )?;
        if let Some(name) = authored_name {
            self.inner
                .root
                .select_trigger_surface_mut()
                .accessible_name(name);
        } else {
            self.inner.root.semantics_handle().clear_name();
        }
        self.published = false;
        let root = self.inner.root.select_trigger_surface_mut();
        let mut events = ctx.replace_widget_event_bindings(root, &mut self.events)?;
        // The component's callbacks have their own lease. Reconfiguration leaves the
        // application handlers on the actual root in place.
        self.control.install_with_keys(
            root,
            &mut events,
            &self.bindings,
            &availability.native_disabled,
            ActivationKeys::None,
        );
        let c = context.clone();
        root.on_focused(&mut events, move |e| {
            if let Ok(m) = c.model() {
                let event = e.event;
                m.trigger_focused(&e.build_context()?, event)?;
            }
            Ok(())
        });
        let c = context.clone();
        root.on_blurred(&mut events, move |e| {
            if let Ok(m) = c.model() {
                let next = e.focused_element();
                m.blur_to(&e.build_context()?, next);
            }
            Ok(())
        });
        let c = context.clone();
        let disabled = availability.disabled.clone();
        root.on_mouse_down(&mut events, MouseButton::Left, move |e| {
            // Custom aria-disabled roots still receive raw pointer input and paint hover.
            if e.pointer().device() != PointerDevice::Touch
                && !disabled.get_val()
                && let Ok(m) = c.model()
            {
                let state = m.state()?;
                let open = state.open.get_val();
                if !open && state.available() {
                    m.schedule_opening_release(e.event.id);
                }
                let generation = m.generation();
                let accepted = m.toggle_pointer_trigger(
                    ActivationSource::Pointer {
                        x: e.event.x,
                        y: e.event.y,
                        button: MouseButton::Left,
                        modifiers: e.event.modifiers,
                    },
                    e.pointer().device(),
                )?;
                if accepted && !open && m.generation() == generation {
                    m.begin_pointer(None, e.event.y)?;
                }
            }
            Ok(())
        });
        let c = context.clone();
        let disabled = availability.disabled.clone();
        events.set_component_action(move |e| {
            if !disabled.get_val()
                && let Ok(m) = c.model()
            {
                if e.pointer_device() == Some(PointerDevice::Touch) {
                    m.toggle_touch_trigger(e.event.source)?;
                } else if !matches!(e.event.source, ActivationSource::Pointer { .. }) {
                    m.toggle_trigger(Some(e.event.source))?;
                }
            }
            Ok(())
        });
        let c = context.clone();
        let disabled = availability.disabled.clone();
        let control = self.control.clone();
        // Select owns horizontal-arrow handling while this root has focus.
        root.on_keyboard_input(&mut events, |_, _| Ok(()));
        events.set_keyboard_default(move |e, modifiers| {
            let space = e.event.logical_key == Key::Named(NamedKey::Space);
            if e.event.state == ElementState::Released {
                if space && native_button {
                    control.space_changed(false);
                }
                return Ok(());
            }
            if disabled.get_val() {
                return Ok(());
            }
            let Ok(m) = c.model() else { return Ok(()) };
            let available = m.state()?.available();
            if available {
                m.use_keyboard_navigation();
            }
            let character = available
                .then(|| m.character(&e.event.logical_key, modifiers))
                .flatten();
            if space && native_button {
                if character.is_some() {
                    e.prevent_keyboard_activation();
                } else {
                    control.space_changed(true);
                }
            }
            if !available {
                return Ok(());
            }
            if let Some(c) = character {
                e.prevent_keyboard_activation();
                if let Some(id) = m.typeahead(c)?
                    && m.is_item_visible(e.build_context()?.tree, id)
                {
                    e.request_focus(id);
                }
                return Ok(());
            }
            match &e.event.logical_key {
                Key::Named(
                    key
                    @ (NamedKey::ArrowUp | NamedKey::ArrowDown | NamedKey::Home | NamedKey::End),
                ) => {
                    let key = *key;
                    if let Some(id) = m.navigate_trigger(e.build_context()?.tree, key)? {
                        e.request_focus(id);
                    }
                }
                Key::Named(NamedKey::Enter) if !super::accepts_enter(native_button, modifiers) => {
                    e.prevent_keyboard_activation();
                }
                _ => {}
            }
            Ok(())
        });
        drop(events);
        self.inner
            .arrow
            .document(document)
            .pixel_snap(false)
            .width(px(16.))
            .height(px(16.))
            .flex_shrink(0.);
        self.fieldset
            .publish_disabled(&self.bindings, &availability.native_disabled);
        self.bindings
            .watch(&availability.disabled, move |disabled| {
                interaction.set_activation_keys(if disabled {
                    ActivationKeys::None
                } else {
                    ActivationKeys::EnterAndSpace
                });
            });
        availability.install_with_disabled_clicks(
            self.inner.root.as_mut(),
            &self.bindings,
            has_authored_root && !native_button,
        );
        let mut paint = view;
        paint.disabled = availability.disabled;
        super::skin::trigger(
            ctx,
            &mut self.inner,
            &self.bindings,
            theme,
            super::skin::TriggerPaint {
                view: paint,
                native_disabled: availability.native_disabled,
                interaction: self.control.state.clone(),
                size: props.size,
                style,
                group: self.group.as_ref(),
            },
        )?;
        if let Some(group) = &self.group {
            group.watch_focus(&self.bindings, &self.control.state, |state| state.focused);
        }
        // Select has a combobox role even when its source element is a button.
        // Structural selectors must use the authored element independently of that role.
        self.inner
            .surface
            .layout_direction(&self.layout_direction.flow(&self.bindings));
        self.context = Some(context.clone());
        Ok(base)
    }
}
impl<
    R: SelectTriggerSurface,
    T: Clone + PartialEq + 'static,
    W: Widget + StyleExt + WidgetTraceNode + 'static,
> ButtonGroupMember for SelectTriggerWithRoot<R, T, W>
{
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        // The source trigger has w-fit. Install the default before caller setup so an
        // authored width can win, and keep the trigger fit-sized on a vertical group's cross axis.
        self.inner
            .root
            .default_width(gfx_ui::lib::taffy::Dimension::fit_content());
        self.group = Some(item);
    }

    fn manages_group_focus() -> bool {
        true
    }
}
crate::native_alias::native_alias!([<R:SelectTriggerSurface,T:Clone+PartialEq+'static,W:Widget+StyleExt+WidgetTraceNode+'static>]SelectTriggerWithRoot<R,T,W> => Surface<W,R>,build:Self::construct,before:Self::prepare_trigger,hit:Self::hit,after:Self::measured);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        select::{Select, SelectEvents, SelectState},
        style::Style,
        theme::Mode,
    };
    use gfx_ui::testing::{settled_semantic_snapshot, with_build_context};

    #[component(hierarchy: root { select trigger })]
    struct TriggerFixture {
        #[child]
        root: Rect,
        #[child]
        select: Select,
        #[child]
        trigger: SelectTrigger<String, Rect>,
    }

    #[component(hierarchy: root { select trigger })]
    struct NullTriggerFixture {
        #[child]
        root: Rect,
        #[child]
        select: Select<Option<&'static str>>,
        #[child]
        trigger: SelectTrigger<Option<&'static str>, crate::select::SelectValue>,
    }

    #[test]
    fn authored_trigger_preserves_source_identity_and_live_state_on_the_actual_root() {
        use crate::select::SelectSelection;

        with_build_context(|ctx| {
            let mut host = TriggerFixture::build(ctx).unwrap();
            let state = SelectState::<String>::new(None);
            host.select
                .configure(ctx, &state, SelectEvents::default())
                .unwrap();
            let owner = host.select.context();
            let theme = Theme::default();
            let disabled = StateCell::new(false);
            let authored = State::new(Attributes::default().with("test-id", "first"));
            let mut projection = None;
            host.trigger
                .configure_rendered(
                    ctx,
                    &theme,
                    &owner,
                    SelectTriggerProps {
                        disabled: Some(&disabled),
                        native_button: false,
                        ..Default::default()
                    },
                    SelectTriggerRootProps {
                        source_element: SourceElement::Link,
                        attributes: Some(&authored),
                    },
                    |root, state| {
                        root.automation_id("authored");
                        projection = Some(state.bind_value(|state| {
                            (
                                state.value.clone(),
                                state.placeholder,
                                state.disabled,
                                state.invalid,
                                state.required,
                            )
                        }));
                    },
                )
                .unwrap();
            let id = host.trigger.id();
            assert_eq!(host.trigger.rendered_root().id(), id);
            let read = crate::data::Reading::new(
                ctx,
                Rc::downgrade(&host.root.get_base().get_redraw_signal()),
            );
            settled_semantic_snapshot(host.as_mut(), ctx, (260., 140.)).unwrap();
            assert!(matches!(read.element(ctx, id), Some(SourceElement::Link)));
            assert!(read.matches(ctx, id, "test-id", "first"));
            assert!(read.matches(ctx, id, "slot", "select-trigger"));
            let projection = projection.unwrap();
            assert_eq!(
                *projection.get_ref(),
                (SelectSelection::Single(None), true, false, false, false)
            );

            let next = SelectSelection::Single(Some("UTC".into()));
            state.value.set(next.clone());
            disabled.set(true);
            state.invalid.set(true);
            state.required.set(true);
            authored.set(Attributes::default().with("test-id", "updated"));
            let snapshot = settled_semantic_snapshot(host.as_mut(), ctx, (260., 140.)).unwrap();
            assert!(read.matches(ctx, id, "test-id", "updated"));
            assert!(read.contains(ctx, id, "disabled"));
            assert!(!read.contains(ctx, id, "placeholder"));
            let semantic = snapshot.unique_node_by_automation_id("authored").unwrap();
            assert_eq!(semantic.role, SemanticRole::ComboBox);
            assert!(semantic.disabled);
            assert!(
                host.trigger
                    .rendered_root()
                    .interaction_handle()
                    .is_enabled()
            );
            assert_eq!(*projection.get_ref(), (next, false, true, true, true));

            host.trigger
                .configure(ctx, &theme, &owner, SelectTriggerProps::default())
                .unwrap();
            settled_semantic_snapshot(host.as_mut(), ctx, (260., 140.)).unwrap();
            assert_eq!(host.trigger.id(), id);
            assert!(matches!(read.element(ctx, id), Some(SourceElement::Button)));
            assert!(!read.contains(ctx, id, "test-id"));
            assert!(!read.contains(ctx, id, "disabled"));
        });
    }

    #[test]
    fn null_label_replaces_placeholder_paint_but_preserves_source_attributes() {
        with_build_context(|ctx| {
            let mut host = NullTriggerFixture::build(ctx).unwrap();
            let state = SelectState::with_serializers(
                crate::select::SelectSelection::Single(None),
                |value: &Option<&'static str>| value.unwrap().into(),
                |value| value.unwrap().into(),
            );
            let redraw = host.root.get_base().get_redraw_signal();
            let attributes = crate::data::Reading::new(ctx, Rc::downgrade(&redraw));
            let select = host.select.context();
            let theme = Theme::new(Mode::Light, Style::Nova);
            host.trigger
                .configure(ctx, &theme, &select, SelectTriggerProps::default())
                .unwrap();
            host.trigger
                .content_mut()
                .configure(ctx, &select, "Choose")
                .unwrap();
            for label in [Some("No preference"), None, Some("")] {
                host.select
                    .configure(
                        ctx,
                        &state.clone().with_null_item(None, label),
                        SelectEvents::default(),
                    )
                    .unwrap();
                settled_semantic_snapshot(host.as_mut(), ctx, (220., 100.)).unwrap();
                assert!(attributes.contains(ctx, host.trigger.id(), "placeholder"));
                assert!(attributes.contains(ctx, host.trigger.content().id(), "placeholder"));
                let view = select.model().unwrap().view();
                assert_eq!(view.show_placeholder.get_val(), label.is_none());
                assert_eq!(view.text.get_ref().as_str(), label.unwrap_or_default());
            }
        });
    }

    #[test]
    fn customized_trigger_parts_keep_the_chevron_centered_and_anchor_intact() {
        with_build_context(|ctx| {
            let mut host = TriggerFixture::build(ctx).unwrap();
            host.root.flex_direction(flex_column());
            host.select
                .configure(
                    ctx,
                    &SelectState::new(Some("UTC".into())),
                    SelectEvents::default(),
                )
                .unwrap();
            let select = host.select.context();
            let props = SelectTriggerProps {
                size: SelectSize::Sm,
                ..Default::default()
            };
            for style in [Style::Nova, Style::Vega] {
                let theme = Theme::new(Mode::Light, style);
                host.trigger.configure(ctx, &theme, &select, props).unwrap();
                host.trigger.width(px(113.));
                host.trigger.content_mut().height(px(18.));
                settled_semantic_snapshot(host.as_mut(), ctx, (200., 100.)).unwrap();
                let trigger = host.trigger.get_base().world_bounds();
                let chevron = host.trigger.inner.arrow.get_base().world_bounds();
                assert_eq!(
                    trigger.height(),
                    if style == Style::Nova { 28. } else { 32. }
                );
                assert_eq!((chevron.width(), chevron.height()), (16., 16.));
                assert_eq!(trigger.x1 - chevron.x1, 9.);

                host.trigger.height(px(26.));
                host.trigger
                    .surface_mut()
                    .pad_left(px(7.))
                    .pad_right(px(8.));
                host.trigger
                    .chevron_mut()
                    .width(px(14.))
                    .height(px(14.))
                    .pixel_snap(true);
                settled_semantic_snapshot(host.as_mut(), ctx, (200., 100.)).unwrap();
                let trigger = host.trigger.get_base().world_bounds();
                let content = host.trigger.content().get_base().world_bounds();
                let chevron = host.trigger.chevron_mut().get_base().world_bounds();
                assert_eq!(content.x0 - trigger.x0, 8.);
                assert_eq!(trigger.x1 - chevron.x1, 9.);
                assert_eq!((chevron.width(), chevron.height()), (14., 14.));
                assert_eq!(chevron.center().y, trigger.center().y);
                assert_eq!(content.center().y, trigger.center().y);
                assert_eq!(
                    select.model().unwrap().anchor(),
                    Some(crate::anchored::AnchorRect {
                        x: trigger.x0,
                        y: trigger.y0,
                        width: 113.,
                        height: 26.,
                    }),
                );
            }
        });
    }

    #[test]
    fn custom_color_style_tracks_extra_state_theme_and_visual_states_without_relayout() {
        use crate::select::{ControlColors, SelectTriggerStyle, SelectTriggerVisualState};
        use gfx_ui::{Color, var::Dependency};
        use std::{cell::RefCell, rc::Rc};
        struct AppStyle {
            color: StateCell<Color>,
            seen: Rc<RefCell<Vec<(SelectTriggerVisualState, ControlColors)>>>,
        }
        impl SelectTriggerStyle for AppStyle {
            fn color_dependencies(&self) -> Vec<Dependency> {
                vec![self.color.dependency()]
            }
            fn colors(
                &self,
                tokens: crate::theme::Tokens,
                state: SelectTriggerVisualState,
                mut base: ControlColors,
            ) -> ControlColors {
                self.seen.borrow_mut().push((state, base));
                if !state.disabled && !state.invalid && !state.focus_visible {
                    base.border = tokens.border;
                    if state.hovered {
                        base.background = self.color.get_val();
                    }
                }
                base
            }
        }
        with_build_context(|ctx| {
            let mut host = TriggerFixture::build(ctx).unwrap();
            host.root.width(px(260.)).height(px(140.));
            let state = SelectState::new(Some("UTC".to_owned()));
            host.select
                .configure(ctx, &state, SelectEvents::default())
                .unwrap();
            let theme = Theme::default();
            let color = StateCell::new(Color::rgb(12, 34, 56));
            let seen = Rc::new(RefCell::new(Vec::new()));
            host.trigger
                .configure_with_style(
                    ctx,
                    &theme,
                    &host.select.context(),
                    SelectTriggerProps::default(),
                    AppStyle {
                        color: color.clone(),
                        seen: seen.clone(),
                    },
                )
                .unwrap();
            host.trigger.width(px(160.));
            settled_semantic_snapshot(host.as_mut(), ctx, (260., 140.)).unwrap();
            let bounds = host.trigger.get_base().world_bounds();
            let mut interaction = host.trigger.control.state.get_val();
            interaction.hovered = true;
            host.trigger.control.state.set(interaction);
            color.set(Color::rgb(98, 76, 54));
            settled_semantic_snapshot(host.as_mut(), ctx, (260., 140.)).unwrap();
            assert!(seen.borrow().last().unwrap().0.hovered);
            assert_eq!(host.trigger.get_base().world_bounds(), bounds);
            state.invalid.set(true);
            settled_semantic_snapshot(host.as_mut(), ctx, (260., 140.)).unwrap();
            assert!(seen.borrow().last().unwrap().0.invalid);
            theme.tokens.set(crate::theme::Tokens::neutral(Mode::Dark));
            settled_semantic_snapshot(host.as_mut(), ctx, (260., 140.)).unwrap();
            assert_eq!(seen.borrow().last().unwrap().0.mode, Mode::Dark);
            state.read_only.set(true);
            settled_semantic_snapshot(host.as_mut(), ctx, (260., 140.)).unwrap();
            assert!(seen.borrow().last().unwrap().0.read_only);
            state.read_only.set(false);
            state.open.set(true);
            settled_semantic_snapshot(host.as_mut(), ctx, (260., 140.)).unwrap();
            assert!(seen.borrow().last().unwrap().0.expanded);
            state.disabled.set(true);
            settled_semantic_snapshot(host.as_mut(), ctx, (260., 140.)).unwrap();
            assert!(seen.borrow().last().unwrap().0.disabled);
            let count = seen.borrow().len();
            host.trigger
                .configure(
                    ctx,
                    &theme,
                    &host.select.context(),
                    SelectTriggerProps::default(),
                )
                .unwrap();
            color.set(Color::WHITE);
            settled_semantic_snapshot(host.as_mut(), ctx, (260., 140.)).unwrap();
            assert_eq!(
                seen.borrow().len(),
                count,
                "reconfiguring default must retire the old style"
            );
        });
    }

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
