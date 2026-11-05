//! Editable input retains the shared native editor; list navigation intercepts only its defaults.
use super::{ComboboxChangeReason, ComboboxContext};
use crate::{
    bindings::Bindings,
    input::{InputEvents, InputProps, InputState},
    input_group::{
        InputGroup, InputGroupAddon, InputGroupAddonEvents, InputGroupAddonProps, InputGroupAlign,
        InputGroupButton, InputGroupButtonProps, InputGroupButtonSize, InputGroupInput,
    },
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    layout::StyleExt,
    macros::{WidgetTrace, component},
    prelude::*,
    scene::scene_ctx::SceneCtx,
    semantics::{SemanticPopup, SemanticRole},
};
use std::rc::Rc;
#[derive(Clone, Copy)]
pub struct ComboboxInputProps<'a> {
    pub accessible_name: &'a str,
    pub placeholder: &'a str,
    pub show_trigger: bool,
    pub show_clear: bool,
}
impl Default for ComboboxInputProps<'_> {
    fn default() -> Self {
        Self {
            accessible_name: "Choose an option",
            placeholder: "",
            show_trigger: true,
            show_clear: false,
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
    bindings: Bindings,
    owner: crate::owner::Owner,
    context: Option<ComboboxContext<T>>,
    published: bool,
    visible: bool,
}
const DOWN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#;
const CLOSE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="m18 6-12 12M6 6l12 12"/></svg>"#;
impl<T: Clone + PartialEq + 'static> ComboboxInput<T> {
    pub fn editor_mut(&mut self) -> &mut InputGroupInput {
        self.inner.input.as_mut()
    }
    pub fn clear_button_mut(&mut self) -> &mut InputGroupButton {
        self.inner.clear.as_mut()
    }
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let inner = InputSurface::build(ctx)?;
        let owner = crate::owner::Owner::new(ctx, inner.root.as_ref(), "Combobox Input")?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        Ok(Box::new(Self {
            inner,
            bindings,
            owner,
            context: None,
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
            if !self.published {
                m.0.input.set(Some(self.inner.input.id()));
                self.published = true;
            }
            m.prepare(ctx)?;
        }
        self.visible = self.inner.before_compute_layout(ctx, visible)?;
        if !self.visible
            && let Some(c) = &self.context
            && let Ok(m) = c.model()
        {
            m.0.anchor.set_if_changed(None);
        }
        Ok(self.visible)
    }
    fn measured(&mut self, _: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
        if self.visible
            && let Some(c) = &self.context
            && let Ok(m) = c.model()
        {
            let b = self.inner.input.get_base().world_bounds();
            m.0.anchor.set_if_changed(Some(crate::anchored::AnchorRect {
                x: b.x0,
                y: b.y0,
                width: b.width(),
                height: b.height(),
            }));
        }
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
        let source_disabled = state.disabled.clone();
        let retired = model.0.view.disabled.clone();
        let editor_disabled = self.bindings.cell(
            [source_disabled.dependency(), retired.dependency()],
            move || source_disabled.get_val() || retired.get_val(),
        );
        let input = InputState {
            value: state.input_value.clone(),
            default_value: state.input_value.clone(),
            disabled: editor_disabled.as_state().clone(),
            read_only: state.read_only.clone(),
            required: state.required.clone(),
            invalid: state.invalid.clone(),
        };
        let c = context.clone();
        let key = context.clone();
        self.inner.input.configure(
            ctx,
            theme,
            &input,
            InputProps {
                accessible_name: props.accessible_name,
                placeholder: props.placeholder,
            },
            InputEvents {
                on_change: Some(Rc::new(move |e| {
                    let Ok(model) = c.model() else {
                        e.cancel();
                        return Ok(());
                    };
                    if !model.editor_input(e.value)? {
                        e.cancel();
                    }
                    Ok(())
                })),
                on_key_down: Some(Rc::new(move |event| {
                    key.model().map_or(Ok(false), |m| m.key(event))
                })),
                ..Default::default()
            },
        )?;
        self.inner
            .input
            .root
            .root
            .root
            .semantic_role(SemanticRole::EditableComboBox)
            .semantic_has_popup(SemanticPopup::ListBox)
            .semantic_expanded(&model.0.view.open)
            .semantic_controls(model.control_targets())
            .semantic_active_descendant(model.active_descendant());
        let c = context.clone();
        self.inner.input.root.root.root.on_clicked(
            ctx,
            gfx_ui::input::MouseButton::Left,
            move |_| {
                let m = c.model()?;
                let s = m.config()?.state;
                if s.open_on_input_click.get_val() {
                    m.request_open(true, ComboboxChangeReason::InputPress, None)?;
                }
                Ok(())
            },
        );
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
                let m = c.model()?;
                let state = m.config()?.state;
                if !state.available() {
                    return Ok(());
                }
                let open = state.open.get_val();
                m.request_open(
                    !open,
                    ComboboxChangeReason::TriggerPress,
                    Some(e.event.source),
                )?;
                e.request_focus_with_visibility(input_id, false);
                Ok(())
            }),
        )?;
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
            .trigger
            .root
            .root
            .interaction_handle()
            .set_tab_stop(false);
        self.inner
            .clear
            .root
            .root
            .interaction_handle()
            .set_tab_stop(false);
        let has = model.0.view.has_value.clone();
        self.inner
            .clear
            .display(&self.bindings.cell([has.dependency()], move || {
                if props.show_clear && has.get_val() {
                    flex()
                } else {
                    gfx_ui::lib::taffy::Display::None
                }
            }));
        // Source group-has observes a mounted clear part, not the showClear declaration.
        let has = model.0.view.has_value.clone();
        self.inner
            .trigger
            .display(&self.bindings.cell([has.dependency()], move || {
                if props.show_trigger && (!props.show_clear || !has.get_val()) {
                    flex()
                } else {
                    gfx_ui::lib::taffy::Display::None
                }
            }));
        self.context = Some(context.clone());
        self.published = false;
        Ok(())
    }
}
crate::native_alias::native_alias!([<T:Clone+PartialEq+'static>]ComboboxInput<T> => InputSurface,build:Self::construct,before:Self::prepare_input,hit:Self::hit,after:Self::measured);
