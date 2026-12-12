//! Editable input retains the shared native editor; list navigation intercepts only its defaults.
use super::{ComboboxChangeReason, ComboboxContext};
use crate::{
    bindings::Bindings,
    input_group::{
        InputGroup, InputGroupAddon, InputGroupAddonEvents, InputGroupAddonProps, InputGroupAlign,
        InputGroupButton, InputGroupButtonProps, InputGroupButtonSize, InputGroupInput,
    },
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    input::{ElementState, Key, MouseButton, NamedKey},
    interaction::component_event::ActivationSource,
    layout::StyleExt,
    macros::{WidgetTrace, component},
    prelude::*,
    scene::{event_ctx::EventCtx, scene_ctx::SceneCtx},
};
#[derive(Clone, Copy)]
pub struct ComboboxInputProps<'a> {
    pub accessible_name: &'a str,
    pub placeholder: &'a str,
    pub show_trigger: bool,
    pub show_clear: bool,
    /// Like the pinned styled render, native disabled defaults to false rather than Root disabled.
    pub disabled: Option<&'a gfx_ui::var::StateCell<bool>>,
}
impl Default for ComboboxInputProps<'_> {
    fn default() -> Self {
        Self {
            accessible_name: "Choose an option",
            placeholder: "",
            show_trigger: true,
            show_clear: false,
            disabled: None,
        }
    }
}
#[component(hierarchy:root {input addon {trigger clear}})]
pub(super) struct InputSurface {
    #[child]
    pub root: InputGroup,
    #[child]
    pub input: InputGroupInput,
    #[child]
    pub addon: InputGroupAddon,
    #[child]
    pub trigger: InputGroupButton,
    #[child]
    pub clear: InputGroupButton,
}
#[derive(WidgetTrace)]
pub struct ComboboxInput<T: Clone + PartialEq + 'static = String> {
    #[widget_trace]
    inner: Box<InputSurface>,
    source: crate::data::Provider,
    bindings: Bindings,
    chips: super::chips::reading::Reading<T>,
    owner: crate::owner::Owner,
    context: Option<ComboboxContext<T>>,
    disclosure: Option<ElementId>,
    published: bool,
    visible: bool,
}
pub(super) const DOWN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#;
pub(super) const CLOSE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="m18 6-12 12M6 6l12 12"/></svg>"#;
impl<T: Clone + PartialEq + 'static> ComboboxInput<T> {
    pub fn editor_mut(&mut self) -> &mut InputGroupInput {
        self.inner.input.as_mut()
    }
    pub fn clear_button_mut(&mut self) -> &mut InputGroupButton {
        self.inner.clear.as_mut()
    }
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let inner = InputSurface::build(ctx)?;
        let source = crate::data::Provider::new(ctx, inner.input.root.as_ref())?;
        let owner = crate::owner::Owner::new(ctx, inner.root.as_ref(), "Combobox Input")?;
        let chips = super::chips::reading::Reading::new(ctx, inner.input.as_ref())?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        Ok(Box::new(Self {
            inner,
            source,
            bindings,
            chips,
            owner,
            context: None,
            disclosure: None,
            published: false,
            visible: true,
        }))
    }
    fn prepare_input(
        &mut self,
        ctx: &mut BuildContext,
        visible: bool,
    ) -> gfx_ui::errors::Result<bool> {
        if let Some(c) = &self.context
            && let Ok(m) = c.model()
        {
            m.validate(ctx)?;
            self.chips.prepare(ctx, c)?;
            if !self.published {
                super::editor::register(
                    ctx,
                    c,
                    self.inner.input.root.as_ref(),
                    self.disclosure,
                    &self.bindings,
                )?;
                self.published = true;
            }
            m.prepare_keyboard_targets(ctx)?;
        }
        self.visible = self.inner.before_compute_layout(ctx, visible)?;
        if !self.visible
            && let Some(c) = &self.context
            && let Ok(m) = c.model()
        {
            m.0.input_anchor.set_if_changed(None);
            m.publish_anchor();
        }
        Ok(self.visible)
    }
    fn measured(&mut self, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
        super::editor::measure(
            ctx,
            self.context.as_ref(),
            self.inner.input.as_ref(),
            self.visible,
        );
        Ok(false)
    }
    fn hit(
        &self,
        out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.hit_test(out, point, clip)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &ComboboxContext<T>,
        props: ComboboxInputProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        // Reject foreign windows before retiring the still-live editor bindings.
        self.owner.validate(ctx)?;
        let model = context.model()?;
        model.validate(ctx)?;
        let state = model.config()?.state;
        self.bindings.clear();
        self.inner.root.configure(ctx, theme)?;
        self.inner.root.width(gfx_ui::lib::taffy::Dimension::auto());
        super::editor::configure(
            ctx,
            &mut self.inner.input.root,
            theme,
            context,
            super::editor::EditorProps {
                input: crate::input::InputProps {
                    accessible_name: props.accessible_name,
                    placeholder: props.placeholder,
                },
                disabled: Some(&props.disabled.cloned().unwrap_or_default()),
            },
            &self.bindings,
            &self.chips,
        )?;
        self.source.bind_source_expanded(Some(&model.0.view.open));
        self.inner.addon.configure(
            ctx,
            theme,
            InputGroupAddonProps {
                align: InputGroupAlign::InlineEnd,
                ..Default::default()
            },
            InputGroupAddonEvents::default(),
        )?;
        let disabled = self.bindings.cell(
            [
                state.disabled.dependency(),
                model.0.view.disabled.dependency(),
            ],
            {
                let s = state.disabled.clone();
                let retired = model.0.view.disabled.clone();
                move || s.get_val() || retired.get_val()
            },
        );
        let c = context.clone();
        let input_id = self.inner.input.id();
        self.inner.trigger.configure(
            ctx,
            theme,
            InputGroupButtonProps {
                size: InputGroupButtonSize::IconXs,
                leading_icon: Some(DOWN),
                accessible_name: Some("Show options"),
                disabled: Some(disabled.as_state()),
                ..Default::default()
            },
            crate::button::ButtonEvents::new(move |e| {
                // The source toggles a mouse interaction on down. Keyboard and
                // accessibility activation still use the ordinary button route.
                let source = e.event.source;
                if !matches!(source, ActivationSource::Pointer { .. }) {
                    toggle_disclosure(e, &c, input_id, source)?;
                }
                Ok(())
            }),
        )?;
        let trigger = &mut self.inner.trigger.root.root;
        let c = context.clone();
        trigger.on_mouse_down(ctx, MouseButton::Left, move |event| {
            let source = ActivationSource::Pointer {
                x: event.event.x,
                y: event.event.y,
                button: event.event.button,
                modifiers: event.event.modifiers,
            };
            toggle_disclosure(event, &c, input_id, source)
        });
        super::trigger::bind_trigger_semantics(
            trigger,
            &self.bindings,
            &model,
            &state.required,
            true,
        );
        let c = context.clone();
        trigger.on_keyboard_input(ctx, move |event, _| {
            if event.event.state == ElementState::Pressed
                && matches!(
                    event.event.logical_key,
                    Key::Named(NamedKey::ArrowDown | NamedKey::ArrowUp)
                )
            {
                let model = c.model()?;
                if model.config()?.state.available() {
                    model.request_open(
                        true,
                        ComboboxChangeReason::Keyboard,
                        Some(ActivationSource::Keyboard),
                    )?;
                    event.request_focus_with_visibility(input_id, true);
                }
            }
            Ok(())
        });
        let t = theme.tokens.clone();
        self.inner
            .trigger
            .root
            .leading
            .width(px(16.))
            .height(px(16.))
            .current_color(
                &self
                    .bindings
                    .cell([t.dependency()], move || t.get_val().muted_foreground),
            );
        let c = context.clone();
        self.inner.clear.configure(
            ctx,
            theme,
            InputGroupButtonProps {
                size: InputGroupButtonSize::IconXs,
                leading_icon: Some(CLOSE),
                accessible_name: Some("Clear"),
                disabled: Some(disabled.as_state()),
                ..Default::default()
            },
            crate::button::ButtonEvents::new(move |e| {
                c.model()?
                    .clear(ComboboxChangeReason::ClearPress, Some(e.event.source))?;
                e.request_focus_with_visibility(input_id, false);
                Ok(())
            }),
        )?;
        self.inner
            .clear
            .root
            .root
            .interaction_handle()
            .set_tab_stop(false);
        // Source conditionals omit these elements entirely. CSS hiding alone would leave
        // an absent button in the addon's direct-child selector and retain its negative margin.
        let trigger_presence = crate::data::Presence::new(
            ctx,
            self.inner.trigger.as_ref(),
            &gfx_ui::var::StateCell::new(props.show_trigger),
        )?;
        self.bindings.on_retire(move || drop(trigger_presence));
        let has = model.0.view.has_value.clone();
        let clear_present = self.bindings.cell([has.dependency()], move || {
            props.show_clear && has.get_val()
        });
        let clear_presence =
            crate::data::Presence::new(ctx, self.inner.clear.as_ref(), clear_present.as_state())?;
        self.bindings.on_retire(move || drop(clear_presence));
        let clear_state = clear_present.as_state().clone();
        let trigger_visible = self.bindings.cell([clear_state.dependency()], move || {
            props.show_trigger && !clear_state.get_val()
        });
        for (button, visible) in [
            (&mut self.inner.trigger, trigger_visible),
            (&mut self.inner.clear, clear_present),
        ] {
            // Display::None removes the layout box. Scene visibility also retires the
            // retained button from keyboard traversal, hit testing, and accessibility.
            button.root.root.visible(visible.as_state());
            button.display(&self.bindings.cell([visible.dependency()], move || {
                if visible.get_val() {
                    flex()
                } else {
                    gfx_ui::lib::taffy::Display::None
                }
            }));
        }
        self.context = Some(context.clone());
        self.disclosure = props.show_trigger.then_some(self.inner.trigger.id());
        self.published = false;
        Ok(())
    }
}
fn toggle_disclosure<T: Clone + PartialEq + 'static, E>(
    event: &mut EventCtx<E>,
    context: &ComboboxContext<T>,
    input: ElementId,
    source: ActivationSource,
) -> anyhow::Result<()> {
    let model = context.model()?;
    let state = model.config()?.state;
    if !state.available() {
        return Ok(());
    }
    let open = state.open.get_val();
    let generation = model.generation();
    let changed = model.request_open(!open, ComboboxChangeReason::TriggerPress, Some(source))?;
    if !model.valid(generation) {
        return Ok(());
    }
    if open && model.0.input_inside_popup.get_val() {
        if changed && !state.open.get_val() {
            model.queue_focus(
                false,
                event.focused_element(),
                !matches!(source, ActivationSource::Pointer { .. }),
            );
        }
    } else {
        event.request_focus_with_visibility(input, false);
    }
    Ok(())
}
crate::native_alias::native_alias!([<T:Clone+PartialEq+'static>]ComboboxInput<T> => InputSurface,build:Self::construct,before:Self::prepare_input,hit:Self::hit,after:Self::measured);

#[cfg(test)]
mod tests;
