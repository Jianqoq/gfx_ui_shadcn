//! The standalone Trigger is an unstyled native button with the pinned disclosure icon.
mod events;
use super::{ComboboxContext, ComboboxValue, model::Model};
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider},
    interaction::Control,
    owner::Owner,
    theme::Theme,
    typeahead::Typeahead,
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{Rect, Svg},
    interaction::ActivationKeys,
    layout::StyleExt,
    macros::{WidgetTrace, component},
    prelude::*,
    scene::scene_ctx::SceneCtx,
    semantics::{SemanticPopup, SemanticRole},
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
pub(super) fn bind_trigger_semantics<T: Clone + PartialEq + 'static>(
    root: &mut Rect,
    bindings: &Bindings,
    model: &Model<T>,
    required: &StateCell<bool>,
    tab_stop_with_external_editor: bool,
) {
    root.semantic_expanded(&model.0.view.open)
        .semantic_controls(model.trigger_controls());
    let semantics = root.semantics_handle();
    let interaction = root.interaction_handle();
    bindings.watch(&model.0.input_inside_popup, move |inside| {
        let (role, popup) = if inside {
            (SemanticRole::ComboBox, SemanticPopup::Dialog)
        } else {
            (SemanticRole::Button, SemanticPopup::ListBox)
        };
        semantics.set_role(role);
        semantics.set_has_popup(popup);
        interaction.set_tab_stop(inside || tab_stop_with_external_editor);
    });
    let inside = model.0.input_inside_popup.clone();
    let required = required.clone();
    let required = bindings.cell([inside.dependency(), required.dependency()], move || {
        inside.get_val() && required.get_val()
    });
    let semantics = root.semantics_handle();
    bindings.watch(required.as_state(), move |required| {
        if required {
            semantics.set_required(true);
        } else {
            semantics.clear_required();
        }
    });
}

#[derive(Clone, Copy, Default)]
pub struct ComboboxTriggerProps<'a> {
    pub accessible_name: Option<&'a str>,
    pub disabled: Option<&'a StateCell<bool>>,
}
#[component(hierarchy:root {body icon})]
struct Surface<W: Widget + StyleExt + 'static> {
    #[child]
    pub root: Rect,
    #[child]
    pub body: W,
    #[child]
    pub icon: Svg,
}
#[derive(WidgetTrace)]
pub struct ComboboxTrigger<
    T: Clone + PartialEq + 'static = String,
    W: Widget + StyleExt + 'static = ComboboxValue,
> {
    #[widget_trace]
    inner: Box<Surface<W>>,
    owner: Owner,
    fieldset: crate::fieldset::Reading,
    data: Provider,
    bindings: Bindings,
    control: Control,
    context: Option<ComboboxContext<T>>,
    published: bool,
    visible: bool,
    typing: Rc<RefCell<Typeahead>>,
    space: Rc<Cell<bool>>,
}
impl<T: Clone + PartialEq + 'static, W: Widget + StyleExt + WidgetTraceNode + 'static>
    ComboboxTrigger<T, W>
{
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let inner = Surface::build(ctx)?;
        let owner = Owner::new(ctx, inner.as_ref(), "Combobox Trigger")?;
        let fieldset = crate::fieldset::Reading::new(ctx, inner.as_ref())?;
        let data = Provider::button(ctx, inner.as_ref())?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        Ok(Box::new(Self {
            inner,
            owner,
            fieldset,
            data,
            bindings,
            control: Control::default(),
            context: None,
            published: false,
            visible: true,
            typing: Rc::default(),
            space: Rc::new(Cell::new(false)),
        }))
    }
    pub fn body_mut(&mut self) -> &mut W {
        self.inner.body.as_mut()
    }
    pub fn root_mut(&mut self) -> &mut Rect {
        self.inner.root.as_mut()
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &ComboboxContext<T>,
        props: ComboboxTriggerProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        self.fieldset.validate(ctx)?;
        let model = context.model()?;
        model.validate_part(ctx, self.inner.as_ref())?;
        self.bindings.clear();
        // Root reconfiguration owns only its own handlers; arbitrary rendered children retain theirs.
        ctx.remove_events(self.id())?;
        self.typing.replace(Typeahead::default());
        self.space.set(false);
        self.published = false;
        let state = model.config()?.state;
        let own = props.disabled.cloned().unwrap_or_default();
        let root = model.0.view.disabled.clone();
        let disabled = self
            .bindings
            .cell([own.dependency(), root.dependency()], move || {
                own.get_val() || root.get_val()
            });
        let disabled = self
            .fieldset
            .bind_control_disabled(&self.bindings, disabled.as_state());
        self.control.install_with_keys(
            self.inner.root.as_mut(),
            ctx,
            &self.bindings,
            &disabled,
            ActivationKeys::None,
        );
        self.inner
            .root
            .semantic_disabled(&disabled)
            .color(Color::TRANSPARENT)
            .flex_direction(flex_row())
            .align_items(align_center());
        let authored_name = props.accessible_name.filter(|name| !name.trim().is_empty());
        crate::label::LabelLink::use_native_reference(
            ctx,
            self.inner.root.as_mut(),
            true,
            authored_name.is_some(),
        )?;
        let semantics = self.inner.root.semantics_handle();
        semantics.set_name_from_descendant_text(true);
        if let Some(name) = authored_name {
            semantics.set_name(name);
        } else {
            semantics.clear_name();
        }
        bind_trigger_semantics(
            &mut self.inner.root,
            &self.bindings,
            &model,
            &state.required,
            false,
        );
        let open = model.0.view.open.clone();
        self.data.bind_source_expanded(Some(&open));
        let disabled_data = disabled.clone();
        let empty = model.0.view.empty.clone();
        let has = model.0.view.has_value.clone();
        self.data.bind(
            ctx,
            self.bindings
                .value(
                    [
                        open.dependency(),
                        disabled_data.dependency(),
                        empty.dependency(),
                        has.dependency(),
                    ],
                    move || {
                        let mut a = Attributes::default().with("slot", "combobox-trigger").with(
                            if open.get_val() {
                                "popup-open"
                            } else {
                                "popup-closed"
                            },
                            "",
                        );
                        if disabled_data.get_val() {
                            a = a.with("disabled", "");
                        }
                        if empty.get_val() {
                            a = a.with("list-empty", "");
                        }
                        if !has.get_val() {
                            a = a.with("placeholder", "");
                        }
                        a
                    },
                )
                .as_state(),
        )?;
        self.inner.icon.data(super::input::DOWN)?;
        self.inner
            .icon
            .width(px(16.))
            .height(px(16.))
            .flex_shrink(0.)
            .pixel_snap(false)
            .exclude_from_semantics();
        let tokens = theme.tokens.clone();
        self.inner
            .icon
            .current_color(&self.bindings.cell([tokens.dependency()], move || {
                tokens.get_val().muted_foreground
            }));
        self.inner
            .icon
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        let typing = self.typing.clone();
        self.bindings.watch(&model.0.view.open, move |open| {
            if open {
                typing.borrow_mut().sync(true, None);
            }
        });
        self.install_events(ctx, context, &disabled)?;
        self.context = Some(context.clone());
        Ok(())
    }
    fn before(&mut self, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
        self.fieldset.prepare(ctx)?;
        if let Some(c) = &self.context {
            let m = c.model()?;
            m.validate(ctx)?;
            if !self.published {
                let id = self.id();
                m.0.trigger.set(Some(id));
                let c = c.clone();
                self.bindings.on_retire(move || {
                    if let Ok(m) = c.model()
                        && m.0.trigger.get() == Some(id)
                    {
                        m.0.trigger.set(None);
                        m.0.trigger_anchor.set(None);
                        m.publish_anchor();
                    }
                });
                self.published = true;
            }
            m.prepare(ctx)?;
        }
        self.visible = self.inner.before_compute_layout(ctx, visible)?;
        Ok(self.visible)
    }
    fn after(&mut self, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
        if let Some(c) = &self.context {
            let m = c.model()?;
            if m.0.trigger.get() == Some(self.id()) {
                let b = self.inner.root.get_base().world_bounds();
                m.0.trigger_anchor.set_if_changed(self.visible.then_some(
                    crate::anchored::AnchorRect {
                        x: b.x0,
                        y: b.y0,
                        width: b.width(),
                        height: b.height(),
                    },
                ));
                m.publish_anchor();
                m.flush_focus(ctx)?;
            }
        }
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
}
impl<T: Clone + PartialEq + 'static> ComboboxTrigger<T> {
    pub fn configure_value(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &ComboboxContext<T>,
        props: ComboboxTriggerProps<'_>,
        placeholder: &str,
    ) -> gfx_ui::errors::Result<()> {
        self.configure(ctx, theme, context, props)?;
        self.inner.body.configure(ctx, context, placeholder)
    }
}
crate::native_alias::native_alias!([<T:Clone+PartialEq+'static,W:Widget+StyleExt+WidgetTraceNode+'static>]ComboboxTrigger<T,W> => Surface<W>,build:Self::construct,before:Self::before,hit:Self::hit,after:Self::after);

#[cfg(test)]
mod tests;
