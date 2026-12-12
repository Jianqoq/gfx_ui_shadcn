//! One retained option tree paints inline for multiple select and in the popup pass for single.
mod cursor;
mod layout;
mod rail;
mod scroll_events;
mod semantics;
mod skin;
use super::{NativeSelectContext, NativeSelectEvents, NativeSelectState, model::Model};
use crate::{
    bindings::Bindings,
    interaction::Control,
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    native_alias::native_alias,
    theme::Theme,
};
use gfx_ui::{
    Brush, Color,
    build::{
        BuildContext, Opacitable, RecordingResultExt, RecordingScopeExt, Widget, WidgetTraceNode,
    },
    elements::{DynChildren, Rect, ScrollBarY, Svg, Text},
    interaction::component_event::ActivationSource,
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{Dimension, Overflow},
    },
    macros::{WidgetTrace, component},
    prelude::*,
    props::{BorderRadius, BorderWidths},
    scene::{event_ctx::DismissScopeOptions, scene_ctx::SceneCtx},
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
#[component(hierarchy:root {content {body cursor} rail_track {rail}})]
struct List<W: Widget + StyleExt + 'static> {
    #[child]
    #[view_transform]
    #[opacity]
    pub root: Rect,
    #[child]
    #[view_transform]
    pub content: Rect,
    #[child]
    pub body: W,
    #[child]
    pub cursor: cursor::CursorOutline,
    #[child]
    pub rail_track: Rect,
    #[child]
    pub rail: ScrollBarY,
}
#[component(hierarchy:root {surface {measure_host {measurement popup_measurement group_measurement grouped_measurement} value_clip {value}} list ring arrow})]
struct Surface<W: Widget + StyleExt + 'static> {
    #[child]
    pub root: Rect,
    #[child]
    pub surface: Rect,
    #[child]
    #[opacity]
    pub measure_host: Rect,
    #[child]
    pub measurement: Text,
    #[child]
    pub popup_measurement: Text,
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
    direction: LayoutDirectionReading,
    bindings: Bindings,
    interaction: Control,
    intrinsic: StateCell<Dimension>,
    list_width: StateCell<Dimension>,
    list_height: StateCell<Dimension>,
    matrix: StateCell<Affine>,
    rail: rail::PopupRail,
    scope_open: bool,
    rows_dirty: bool,
}
impl<W: Widget + StyleExt + WidgetTraceNode + 'static> NativeSelect<W> {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let mut inner = Surface::<W>::build(ctx)?;
        let model = Model::new(ctx, inner.root.as_ref())?;
        let direction = use_layout_direction(ctx, inner.root.as_ref())?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        let rail = rail::PopupRail::default();
        let list = inner.list.as_mut();
        rail.install(ctx, &mut list.rail_track, &mut list.rail, &model)?;
        Ok(Box::new(Self {
            inner,
            model,
            direction,
            bindings,
            interaction: Control::default(),
            intrinsic: StateCell::new(Dimension::length(0.)),
            list_width: StateCell::new(Dimension::length(0.)),
            list_height: StateCell::new(Dimension::length(0.)),
            matrix: StateCell::new(Affine::IDENTITY),
            rail,
            scope_open: false,
            rows_dirty: true,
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
        self.inner.list.root.drop_events(ctx)?;
        let view = self.model.view();
        let direction = view.direction.clone();
        self.bindings.watch(&self.direction.source(), move |value| {
            direction.set_if_changed(value.unwrap_or_default());
        });
        self.inner
            .root
            .width(Dimension::fit_content())
            .min_width(px(0.))
            .color(Color::TRANSPARENT);
        self.install_semantics(ctx, props)?;
        let b = &self.bindings;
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
        self.inner.root.on_activated(ctx, move |event| {
            let model = weak.model()?;
            let source = event.event.source;
            match source {
                ActivationSource::Accessibility if !model.view().focused.get_val() => {
                    // Commit owner focus first so its callback can retire the queued activation.
                    event.request_focus_with_visibility(model.owner(), false);
                    event.request_activation(model.owner());
                    Ok(())
                }
                ActivationSource::Programmatic
                    if !event.build_context()?.tree.get_visible(model.owner())? =>
                {
                    // A hidden HTML select still receives its associated label's click.
                    // Its popup requires a visible owner, including through hidden ancestors.
                    Ok(())
                }
                _ => model.toggle_open(),
            }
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
        let weak = self.model.context();
        self.inner
            .root
            .on_blurred(ctx, move |_| weak.model()?.blur());
        let weak = self.model.context();
        self.inner
            .list
            .root
            .on_dismiss_requested(ctx, move |_| weak.model()?.dismiss_popup());
        let handle = self.inner.root.interaction_handle();
        b.watch(&view.open, move |open| handle.set_tab_capture(open));
        self.install_scroll_events(ctx);
        skin::apply(self, ctx, theme, props)
    }
    /// Calendar owns the caption surface. The native input and popup still handle interaction.
    pub(crate) fn use_embedded_trigger(&mut self) -> StateCell<crate::style::Interaction> {
        self.inner
            .root
            .position(absolute())
            .inset_top(px(0.))
            .inset_left(px(0.))
            .width(pct(100.))
            .height(pct(100.));
        self.inner
            .surface
            .height(pct(100.))
            .color(Color::TRANSPARENT)
            .border_widths(BorderWidths::all(0.))
            .shadow(
                gfx_ui::props::RectShadow::new(0., 0., 0.)
                    .outer()
                    .strength(0.),
                Color::TRANSPARENT,
            );
        self.inner.value_clip.visible(false);
        self.inner.arrow.visible(false);
        self.inner.ring.visible(false);
        self.interaction.state.clone()
    }
    fn prepare(&mut self, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
        self.direction.prepare(ctx)?;
        // DynChildren commits nested optgroup options while preparing descendants. Applying a
        // default before that commit falsely selected an outside fallback and lost the default.
        let visible = self.inner.before_compute_layout(ctx, visible)?;
        self.model.prepare(ctx)?;
        self.rows_dirty |= ctx.tree.is_dirty(self.inner.list.content.id())?;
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
    if !v.inner.root.begin_opacity(ctx).recording()? {
        return gfx_ui::build::Recording::Continue(());
    }
    // The wrapper's CSS opacity covers the select, overflow ring, inline options and
    // separately painted chevron. Fading only the surface left the latter two opaque.
    // The native single-select popup is a separate pass and remains outside this group.
    let paint = (|| {
        v.inner.render(ctx)?;
        if v.model.view().multiple.get_val() {
            ctx.render_widget(v.inner.list.as_mut())?;
        }
        ctx.render_widget(v.inner.arrow.as_mut())
    })();
    paint.finish_scope(|| v.inner.root.end_opacity(ctx))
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

#[cfg(test)]
mod scroll_tests;

#[cfg(test)]
mod popup_tests;
#[cfg(test)]
mod test_scene;

#[cfg(test)]
mod uia_tests;

#[cfg(test)]
mod layout_tests;
