mod render;
pub use render::{
    CollapsibleTriggerRender, CollapsibleTriggerRenderLink, CollapsibleTriggerRenderProps,
};

use super::{
    CollapsibleContext,
    attributes::{Part, StateAttributes},
};
use crate::{
    authored_link::AuthoredLink,
    bindings::Bindings,
    data::SourceElement,
    fieldset,
    form::{ButtonFormProps, ButtonType, FormButton},
    interaction::ButtonAvailability,
    label::LabelLink,
    native_alias::native_alias,
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetEventBindings, WidgetTraceNode},
    elements::DynChildren,
    input::{ElementState, Key, NamedKey},
    interaction::{ActivationKeys, component_event::Activated},
    layout::StyleExt,
    lib::taffy::{Dimension, Display},
    macros::{WidgetTrace, component},
    scene::event_ctx::EventCtx,
    semantics::{AssociatedLabelPolicy, SemanticRole},
    var::StateCell,
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, Default)]
pub struct CollapsibleTriggerProps<'a> {
    pub accessible_name: Option<&'a str>,
    /// None inherits Root; Some(false) overrides a disabled Root, as in the source primitive.
    pub disabled: Option<bool>,
    pub disabled_source: Option<&'a StateCell<bool>>,
}

#[derive(Clone, Copy)]
enum Source<'a> {
    Button(ButtonFormProps<'a>),
    Other,
    Link(&'a AuthoredLink<'a>),
}

impl Source<'_> {
    fn element(self) -> SourceElement {
        match self {
            Self::Button(_) => SourceElement::Button,
            Self::Other => SourceElement::Other,
            Self::Link(_) => SourceElement::Link,
        }
    }

    fn keys(self) -> ActivationKeys {
        match self {
            Self::Button(_) => ActivationKeys::EnterAndSpace,
            Self::Other => ActivationKeys::None,
            Self::Link(_) => ActivationKeys::Enter,
        }
    }
}

enum TriggerRoot<'a> {
    Default { name: Option<&'a str> },
    Authored,
}

#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
struct TriggerView<W: Widget + StyleExt + WidgetTraceNode + 'static> {
    #[child]
    root: W,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(WidgetEventBindings::default())]
    events: WidgetEventBindings,
    #[default(StateCell::new(false))]
    disabled: StateCell<bool>,
    #[default(StateCell::new(false))]
    native_disabled: StateCell<bool>,
    #[default(StateCell::new(false))]
    focus: StateCell<bool>,
    #[default(false)]
    authored: bool,
    #[default(None)]
    availability: Option<fieldset::Reading>,
    #[default(None)]
    attributes: Option<Rc<StateAttributes>>,
}

impl<W: Widget + StyleExt + WidgetTraceNode + 'static> TriggerView<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability = Some(fieldset::Reading::new(ctx, self.root.as_ref())?);
        self.attributes = Some(Rc::new(StateAttributes::new(
            ctx,
            self.root.as_ref(),
            Part::Trigger,
        )?));
        self.bindings.attach(ctx, self.id())?;
        self.root.semantic_role(SemanticRole::Button);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability.as_ref().unwrap().prepare(ctx)
    }

    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        root: &CollapsibleContext,
        own_disabled: Option<StateCell<bool>>,
        source: Source<'_>,
        target: TriggerRoot<'_>,
    ) -> gfx_ui::errors::Result<()> {
        ctx.validate_widget_owner(self.root.as_ref())?;
        root.validate(ctx)?;
        let form = match source {
            Source::Button(form) if form.button_type != ButtonType::Button => {
                form.validate(ctx)?;
                Some(form)
            }
            _ => None,
        };
        let reading = root.changes()?;
        self.bindings.clear();
        let native_button = matches!(source, Source::Button(_));
        let authored = matches!(target, TriggerRoot::Authored);
        self.authored = authored;
        let attributes = self.attributes.as_ref().unwrap().clone();
        attributes.set_source_element(source.element());
        // The source data attributes describe Root even when Trigger overrides its disabled state.
        self.bindings.watch(&reading, move |root| {
            attributes.publish(root.snapshot.open, root.snapshot.disabled, root.phase);
        });
        let disabled = own_disabled.unwrap_or_else(|| {
            let r = reading.clone();
            self.bindings
                .cell([reading.dependency()], move || {
                    r.get_val().snapshot.disabled
                })
                .as_state()
                .clone()
        });
        let fieldset = self.availability.as_ref().unwrap();
        let availability =
            ButtonAvailability::new(&self.bindings, fieldset, &disabled, native_button, true);
        fieldset.publish_disabled(&self.bindings, &availability.native_disabled);
        self.disabled = availability.disabled.clone();
        self.native_disabled = availability.native_disabled.clone();
        let form = form.map(|form| FormButton::new(ctx, self.id(), form, self.disabled.clone()));
        let mut writer = ctx.replace_widget_event_bindings(self.root.as_ref(), &mut self.events)?;
        let id = self.id();
        let focus = self.focus.clone();
        self.root.on_focused(&mut writer, move |event| {
            focus.set_if_changed(event.event.focus_visible);
            Ok(())
        });
        let focus = self.focus.clone();
        self.root.on_blurred(&mut writer, move |_| {
            focus.set_if_changed(false);
            Ok(())
        });
        let active = Rc::new(Cell::new(true));
        let retire = active.clone();
        self.bindings.on_retire(move || retire.set(false));
        let root = root.clone();
        let disabled = self.disabled.clone();
        let activate = move |event: &mut EventCtx<Activated>| {
            if disabled.get_val() {
                event.prevent_default();
            } else if active.get() {
                root.activate(id, event.event.source, || active.get())?;
            }
            Ok(())
        };
        writer.set_component_action(activate.clone());
        let keys = source.keys();
        if !native_button {
            writer.set_keyboard_default(move |event, _| {
                // Like Base UI's simulated button, a custom root's Space activates the
                // disclosure on release without invoking an anchor's native default.
                let activates = match (&event.event.logical_key, event.event.state) {
                    (Key::Named(NamedKey::Enter), ElementState::Pressed) => {
                        keys == ActivationKeys::None
                    }
                    (Key::Named(NamedKey::Space), ElementState::Released) => true,
                    _ => false,
                };
                if activates {
                    event.run_keyboard_component_action(id, &activate)?;
                }
                Ok(())
            });
        }
        if let Source::Link(link) = source {
            let destination = link.href.to_owned();
            let navigate = link.navigate.clone();
            let disabled = self.disabled.clone();
            writer.set_activation_default(move |event| {
                if !disabled.get_val() {
                    navigate(&destination, event)?;
                }
                Ok(())
            });
        } else if let Some(form) = form {
            writer.set_activation_default(move |event| form.activate(event));
        }
        drop(writer);

        let handle = self.root.interaction_handle();
        handle.set_focus_target(true);
        self.bindings
            .watch(&availability.native_disabled, move |disabled| {
                handle.set_enabled(!disabled);
            });
        let handle = self.root.interaction_handle();
        handle.set_space_activation_on_press(false);
        handle.set_space_capture_repeats(native_button);
        handle.set_space_activation_on_focused_release(false);
        handle.set_enter_activation_repeats(native_button || matches!(source, Source::Link(_)));
        // An ARIA-disabled authored root can still receive its authored pointer click.
        // That does not give it keyboard activation or an enabled disclosure action.
        self.bindings.watch(&self.disabled, move |disabled| {
            handle.set_activation_keys(if disabled { ActivationKeys::None } else { keys });
        });
        self.root.semantic_role(SemanticRole::Button);
        availability.install_with_disabled_clicks(&mut *self.root, &self.bindings, authored);
        // UIA expand/collapse uses the same guarded activation as the source button.
        let r = reading.clone();
        let expanded = self
            .bindings
            .cell([r.dependency()], move || r.get_val().snapshot.open);
        self.attributes
            .as_ref()
            .unwrap()
            .bind_source_expanded(expanded.as_state());
        self.root.semantic_expandable(&expanded);
        let r = reading.clone();
        self.root
            .semantic_controls(&self.bindings.value([r.dependency()], move || {
                let r = r.get_val().snapshot;
                if r.open {
                    r.panel.into_iter().collect::<Vec<_>>()
                } else {
                    Vec::new()
                }
            }));
        let supplied_name = matches!(target, TriggerRoot::Default { name: Some(_) });
        LabelLink::use_native_reference(ctx, self.root.as_mut(), native_button, supplied_name)?;
        let semantics = self.root.semantics_handle();
        semantics.set_name_from_descendant_text(true);
        match target {
            TriggerRoot::Default { name: Some(name) } => semantics.set_name(name),
            TriggerRoot::Default { name: None } => semantics.clear_name(),
            TriggerRoot::Authored => {
                semantics.set_associated_label_policy(AssociatedLabelPolicy::NativeFallback)
            }
        }
        Ok(())
    }

    fn trigger_hit(
        &self,
        result: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        if self.native_disabled.get_val() || (!self.authored && self.disabled.get_val()) {
            Ok(false)
        } else {
            self.hit_test(result, point, clip)
        }
    }
}

#[derive(WidgetTrace)]
pub struct CollapsibleTrigger {
    #[widget_trace]
    inner: Box<TriggerView<DynChildren>>,
}

impl CollapsibleTrigger {
    pub(crate) fn focus_visible_state(&self) -> StateCell<bool> {
        self.inner.focus.clone()
    }

    pub fn content_mut(&mut self) -> &mut DynChildren {
        self.inner.root.as_mut()
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        root: &CollapsibleContext,
        props: CollapsibleTriggerProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let name = props.accessible_name.filter(|name| !name.trim().is_empty());
        self.inner.configure(
            ctx,
            root,
            props
                .disabled_source
                .cloned()
                .or_else(|| props.disabled.map(StateCell::new)),
            Source::Button(ButtonFormProps::default()),
            TriggerRoot::Default { name },
        )?;
        let focus = self.inner.focus.clone();
        self.inner.root.surface_mut().ring(
            &self.inner.bindings.cell([focus.dependency()], move || {
                if focus.get_val() { 2.0 } else { 0.0 }
            }),
            gfx_ui::Color::rgb(16, 16, 16),
        );
        Ok(())
    }

    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let mut inner = TriggerView::<DynChildren>::build(ctx)?;
        inner
            .root
            .display(Display::Block)
            .width(Dimension::fit_content());
        Ok(Box::new(Self { inner }))
    }

    fn before_scope(
        &mut self,
        ctx: &mut BuildContext,
        visible: bool,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.before_compute_layout(ctx, visible)
    }

    fn hit_scope(
        &self,
        result: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.trigger_hit(result, point, clip)
    }
}

native_alias!([] CollapsibleTrigger => TriggerView<DynChildren>,build:Self::construct,before:Self::before_scope,hit:Self::hit_scope);
