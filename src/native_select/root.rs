//! One retained option tree paints inline for multiple select and in the popup pass for single.
mod skin;
use super::{NativeSelectContext, NativeSelectEvents, NativeSelectState, model::Model};
use crate::{bindings::Bindings, interaction::Control, native_alias::native_alias, theme::Theme};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynChildren, Rect, Svg, Text},
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{Dimension, Overflow},
    },
    macros::{WidgetTrace, component},
    prelude::*,
    props::{BorderRadius, BorderWidths},
    scene::{event_ctx::DismissScopeOptions, scene_ctx::SceneCtx},
    semantics::SemanticRole,
    text::{TextStyle, TextWrap},
    var::StateCell,
};
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum NativeSelectSize {
    #[default]
    Default,
    Sm,
}
#[derive(Clone, Copy, Default)]
pub struct NativeSelectProps<'a> {
    pub size: NativeSelectSize,
    pub accessible_name: Option<&'a str>,
}
#[component(hierarchy:root {body})]
struct List<W: Widget + StyleExt + 'static> {
    #[child]
    #[view_transform]
    #[opacity]
    pub root: Rect,
    #[child]
    pub body: W,
}
#[component(hierarchy:root {surface {measure_host {measurement group_measurement grouped_measurement} value_clip {value}} list ring arrow})]
struct Surface<W: Widget + StyleExt + 'static> {
    #[child]
    pub root: Rect,
    #[child]
    #[opacity]
    pub surface: Rect,
    #[child]
    #[opacity]
    pub measure_host: Rect,
    #[child]
    pub measurement: Text,
    #[child]
    pub group_measurement: Text,
    #[child]
    pub grouped_measurement: Text,
    #[child]
    pub value_clip: Rect,
    #[child]
    pub value: Text,
    #[child]
    #[portal]
    pub list: List<W>,
    #[child]
    #[overlay]
    pub ring: Rect,
    #[child]
    #[portal]
    pub arrow: Svg,
}
#[derive(WidgetTrace)]
pub struct NativeSelect<W: Widget + StyleExt + 'static = DynChildren> {
    #[widget_trace]
    inner: Box<Surface<W>>,
    model: Model,
    bindings: Bindings,
    interaction: Control,
    intrinsic: StateCell<Dimension>,
    list_width: StateCell<Dimension>,
    list_height: StateCell<Dimension>,
    matrix: StateCell<Affine>,
    scope_open: bool,
}
impl<W: Widget + StyleExt + WidgetTraceNode + 'static> NativeSelect<W> {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let inner = Surface::<W>::build(ctx)?;
        let model = Model::new(ctx, inner.root.as_ref())?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        Ok(Box::new(Self {
            inner,
            model,
            bindings,
            interaction: Control::default(),
            intrinsic: StateCell::new(Dimension::length(0.)),
            list_width: StateCell::new(Dimension::length(0.)),
            list_height: StateCell::new(Dimension::length(0.)),
            matrix: StateCell::new(Affine::IDENTITY),
            scope_open: false,
        }))
    }
    pub fn body_mut(&mut self) -> &mut Box<W> {
        &mut self.inner.list.body
    }
    pub fn context(&self) -> NativeSelectContext {
        self.model.context()
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &NativeSelectState,
        props: NativeSelectProps<'_>,
        events: NativeSelectEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.model.configure(ctx, state, events)?;
        self.bindings.clear();
        self.inner.root.drop_events(ctx)?;
        self.inner.surface.drop_events(ctx)?;
        let b = &self.bindings;
        let view = self.model.view();
        self.inner
            .root
            .width(Dimension::fit_content())
            .min_width(px(0.))
            .color(Color::TRANSPARENT)
            .semantic_role(SemanticRole::ComboBox)
            .semantic_disabled(&view.disabled)
            .semantic_required(&view.required)
            .semantic_invalid(&view.invalid)
            .semantic_expanded(&view.open)
            .semantic_value(&view.text);
        let semantics = self.inner.root.semantics_handle();
        let list_semantics = self.inner.list.root.semantics_handle();
        // Native HTML multiple select is a listbox; it is not a combobox with a popup.
        b.watch(&view.multiple, move |multiple| {
            semantics.set_role(if multiple {
                SemanticRole::ListBox
            } else {
                SemanticRole::ComboBox
            });
            semantics.set_multiselectable(multiple);
            list_semantics.set_role(if multiple {
                SemanticRole::Generic
            } else {
                SemanticRole::ListBox
            });
        });
        if let Some(name) = props.accessible_name {
            self.inner.root.accessible_name(name.to_owned());
        }
        self.inner.root.interaction_handle().set_tab_stop(true);
        self.inner
            .root
            .activation_keys(gfx_ui::interaction::ActivationKeys::None);
        self.interaction.install_with_keys(
            self.inner.root.as_mut(),
            ctx,
            b,
            &view.disabled,
            gfx_ui::interaction::ActivationKeys::None,
        );
        let weak = self.model.context();
        self.inner.root.on_activated(ctx, move |_| {
            weak.model()?.toggle_open();
            Ok(())
        });
        let weak = self.model.context();
        self.inner.root.on_keyboard_input(ctx, move |e, modifiers| {
            if e.event.state == gfx_ui::input::ElementState::Pressed {
                weak.model()?.key(&e.event.logical_key, modifiers)?;
            }
            Ok(())
        });
        let focus = view.focused.clone();
        self.inner.root.on_focused(ctx, move |_| {
            focus.set_if_changed(true);
            Ok(())
        });
        let focus = view.focused.clone();
        let open = view.open.clone();
        self.inner.root.on_blurred(ctx, move |_| {
            focus.set_if_changed(false);
            open.set_if_changed(false);
            Ok(())
        });
        let open = view.open.clone();
        self.inner.list.root.on_dismiss_requested(ctx, move |_| {
            open.set_if_changed(false);
            Ok(())
        });
        skin::apply(self, ctx, theme, props)
    }
    fn prepare(&mut self, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
        // DynChildren commits nested optgroup options while preparing descendants. Applying a
        // default before that commit falsely selected an outside fallback and lost the default.
        let visible = self.inner.before_compute_layout(ctx, visible)?;
        self.model.prepare(ctx)?;
        let open = self.model.view().open.get_val();
        if open != self.scope_open {
            self.scope_open = open;
            if open {
                ctx.activate_dismiss_scope(
                    self.inner.list.id(),
                    DismissScopeOptions {
                        restore_focus: false,
                        consume_outside_pointer: false,
                        ..Default::default()
                    },
                );
                ctx.set_dismiss_scope_pointer_targets(self.inner.list.id(), Some(self.id()));
            } else {
                ctx.deactivate_dismiss_scope(self.inner.list.id());
            }
        }
        Ok(visible)
    }
    fn measure(&mut self, _: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
        let maximum = self
            .inner
            .measurement
            .get_buffer()
            .layout_runs()
            .map(|r| r.line_w)
            .fold(0., f32::max);
        let multiple = self.model.view().multiple.get_val();
        let maximum = maximum
            .max(if multiple && self.model.view().has_groups.get_val() {
                self.inner.group_measurement.get_base().get_size().0
            } else {
                0.
            })
            .max(if multiple && self.model.view().has_grouped.get_val() {
                self.inner.grouped_measurement.get_base().get_size().0
            } else {
                0.
            });
        let width = if multiple { maximum } else { maximum.ceil() };
        self.intrinsic.set_if_changed(Dimension::length(width));
        let (w, h) = self.inner.surface.get_base().get_size();
        self.list_width
            .set_if_changed(Dimension::length(if multiple {
                (w - 44.).max(0.)
            } else {
                w
            }));
        self.list_height
            .set_if_changed(Dimension::length(if multiple {
                (h - 10.).max(0.)
            } else {
                self.inner.list.body.get_base().get_size().1.min(300.)
            }));
        let matrix = if multiple {
            Affine::translate((11., 5.))
        } else {
            Affine::translate((0., f64::from(h)))
        };
        let changed = self.matrix.get_val() != matrix;
        self.matrix.set_if_changed(matrix);
        Ok(changed)
    }
}
impl<W: Widget + StyleExt + 'static> Drop for NativeSelect<W> {
    fn drop(&mut self) {
        self.bindings.clear();
        self.model.retire();
    }
}
fn before<W: Widget + StyleExt + WidgetTraceNode + 'static>(
    v: &mut NativeSelect<W>,
    c: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    v.prepare(c, visible)
}
fn after<W: Widget + StyleExt + WidgetTraceNode + 'static>(
    v: &mut NativeSelect<W>,
    c: &mut SceneCtx,
) -> gfx_ui::errors::Result<bool> {
    v.measure(c)
}
fn hit<W: Widget + StyleExt + WidgetTraceNode + 'static>(
    v: &NativeSelect<W>,
    r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    if v.model.view().multiple.get_val() && v.inner.list.hit_test(r, p, clip)? {
        return Ok(true);
    }
    v.inner.hit_test(r, p, clip)
}
fn portal_hit<W: Widget + StyleExt + WidgetTraceNode + 'static>(
    v: &NativeSelect<W>,
    r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
) -> gfx_ui::errors::Result<bool> {
    if v.model.view().multiple.get_val() {
        Ok(false)
    } else {
        v.inner.hit_test_portals(r, p)
    }
}
fn render<W: Widget + StyleExt + WidgetTraceNode + 'static>(
    v: &mut NativeSelect<W>,
    ctx: &mut gfx_ui::build::RenderCtx,
) -> gfx_ui::build::Recording {
    v.inner.render(ctx)?;
    if v.model.view().multiple.get_val() {
        ctx.render_widget(v.inner.list.as_mut())?;
    }
    ctx.render_widget(v.inner.arrow.as_mut())
}
fn render_portals<W: Widget + StyleExt + WidgetTraceNode + 'static>(
    v: &mut NativeSelect<W>,
    ctx: &mut gfx_ui::build::RenderCtx,
) -> gfx_ui::build::Recording {
    if !v.model.view().multiple.get_val() {
        ctx.render_widget(v.inner.list.as_mut())?;
    }
    ctx.render_widget_portals(v.inner.list.body.as_mut())
}
native_alias!([<W:Widget+StyleExt+WidgetTraceNode+'static>] NativeSelect<W> => Surface<W>,build:NativeSelect::<W>::construct,before:before,hit:hit,after:after,portal_hit:portal_hit,render:render,portal_render:render_portals);
impl<W: Widget + StyleExt + WidgetTraceNode + 'static> crate::form::FormControl
    for NativeSelect<W>
{
    fn form_control(&self, ctx: &BuildContext) -> anyhow::Result<crate::form::Control> {
        self.model.validate(ctx)?;
        let owner = self.context();
        let target = self.id();
        let reset = owner.clone();
        Ok(crate::form::Control::new(ctx, move |name| {
            let s = owner.form_snapshot(name)?;
            Ok(crate::form::FieldSnapshot {
                entries: s.entries,
                error: (s.will_validate && s.value_missing)
                    .then_some(crate::form::ValidationError::ValueMissing),
                focus_target: Some(target),
            })
        })
        .with_reset(move || reset.reset()))
    }
}
