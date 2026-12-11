//! Native popup geometry, retained exit paint and scroll routing.
mod document_scroll;
mod layout;
mod lifecycle;
mod paint;
mod rendered;
mod touch;
use super::{
    SelectContext, SelectFinalFocus, SelectScrollButtonSurface, SelectScrollButtonWithRoot,
    SelectScrollContext, model::Model, scroll::Scroll,
};
use crate::{
    anchored::PositionOffsets, bindings::Bindings, data::Provider,
    layout_direction::LayoutDirection, owner::Owner, theme::Theme,
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget, WidgetEventBindings, WidgetTraceNode},
    elements::{DynChildren, Rect},
    layout::StyleExt,
    lib::{peniko::kurbo::Affine, taffy::Overflow},
    macros::{WidgetTrace, component},
    motion::MotionPolicy,
    prelude::*,
    scene::{scene_ctx::SceneCtx, scroll::ScrollParent},
    semantics::SemanticRole,
    var::{State, StateCell},
};
pub use rendered::{SelectPopupRootProps, SelectPopupState, SelectPopupSurface};
use std::{any::TypeId, rc::Rc, time::Duration};
#[derive(Clone)]
pub struct SelectContentProps {
    pub position: crate::anchored::Position,
    pub align_item_with_trigger: bool,
    /// Authored CSS flow of the physical popup, independent of Base UI's DirectionProvider.
    pub layout_direction: Option<StateCell<LayoutDirection>>,
    pub viewport: Option<StateCell<(f32, f32)>>,
    pub max_height: f32,
}
impl Default for SelectContentProps {
    fn default() -> Self {
        Self {
            position: crate::anchored::Position::default(),
            align_item_with_trigger: true,
            layout_direction: None,
            viewport: None,
            max_height: f32::INFINITY,
        }
    }
}
#[component(hierarchy:root {popup {list {scroller {body}} up down focus_outline}})]
pub(super) struct Surface<
    W: Widget + StyleExt + 'static,
    U: SelectScrollButtonSurface,
    D: SelectScrollButtonSurface,
    P: SelectPopupSurface,
> {
    #[child]
    pub root: Rect,
    #[child]
    #[portal]
    #[view_transform]
    #[opacity]
    pub popup: P,
    #[child]
    pub list: Rect,
    #[child]
    #[view_transform]
    pub scroller: Rect,
    #[child]
    pub body: W,
    #[child]
    #[overlay]
    pub up: SelectScrollButtonWithRoot<U, true>,
    #[child]
    #[overlay]
    pub down: SelectScrollButtonWithRoot<D, false>,
    #[child]
    #[overlay]
    pub focus_outline: Rect,
}
#[derive(WidgetTrace)]
pub struct SelectContent<
    T: Clone + PartialEq + 'static = String,
    W: Widget + StyleExt + 'static = DynChildren,
    U: SelectScrollButtonSurface = Rect,
    D: SelectScrollButtonSurface = Rect,
    P: SelectPopupSurface = Rect,
> {
    #[widget_trace]
    inner: Box<Surface<W, U, D, P>>,
    owner: Owner,
    boundary: crate::portal_boundary::Boundary,
    presentation: rendered::Presentation,
    _assembly: [Provider; 2],
    _body_host: Option<Provider>,
    bindings: Bindings,
    popup_events: WidgetEventBindings,
    resize_events: WidgetEventBindings,
    model: Option<Model<T>>,
    published: bool,
    layout: layout::Layout,
    scroll: Scroll,
    lifecycle: Option<Rc<lifecycle::Lifecycle<T>>>,
    document_scroll: document_scroll::Lock,
    final_focus: SelectFinalFocus,
    progress: StateCell<f32>,
    paint_progress: StateCell<f32>,
    ready: StateCell<bool>,
}
impl<
    T: Clone + PartialEq + 'static,
    W: Widget + StyleExt + WidgetTraceNode + 'static,
    U: SelectScrollButtonSurface,
    D: SelectScrollButtonSurface,
    P: SelectPopupSurface,
> SelectContent<T, W, U, D, P>
{
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        ctx.construct(Self::construct_popup)
    }

    fn construct_popup(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let mut inner = Surface::<W, U, D, P>::build(ctx)?;
        let popup_id = inner.popup.id();
        let surface = inner.popup.select_popup_surface_mut();
        ctx.validate_widget_owner(surface)?;
        if surface.id() != popup_id {
            return Err(
                anyhow::anyhow!("Select Popup surface must be on its authored root").into(),
            );
        }
        let owner = Owner::new(ctx, inner.root.as_ref(), "Select Content")?;
        let boundary =
            crate::portal_boundary::Boundary::new(ctx, inner.root.as_ref(), inner.popup.as_ref())?;
        ctx.set_scroll_parent(popup_id, ScrollParent::WindowRoot)?;
        ctx.on_unmount(popup_id, move |event| {
            event.deactivate_dismiss_scope(popup_id);
            event.deactivate_focus_scope(popup_id);
            Ok(())
        })?;
        let presentation = rendered::Presentation::new(ctx, inner.popup.as_ref())?;
        let assembly = [
            Provider::children_host(ctx, inner.scroller.as_ref())?,
            Provider::children_host(ctx, inner.focus_outline.as_ref())?,
        ];
        let body_host = (TypeId::of::<W>() == TypeId::of::<DynChildren>())
            .then(|| Provider::children_host(ctx, inner.body.as_ref()))
            .transpose()?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        let scroll = Scroll::new(ctx, inner.id())?;
        let layout = layout::Layout::new(
            ctx,
            inner.root.as_mut(),
            inner.popup.select_popup_surface_mut(),
            &scroll,
        )?;
        inner
            .root
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .width(px(0.))
            .height(px(0.))
            .overflow_x(Overflow::Clip)
            .overflow_y(Overflow::Clip);
        inner
            .popup
            .select_popup_surface_mut()
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .clip_children(true)
            .translate(&layout.matrix);
        inner.popup.flex_direction(flex_column());
        inner
            .list
            .width(pct(100.))
            .height(pct(100.))
            .clip_children(true)
            .semantic_role(SemanticRole::ListBox);
        inner
            .scroller
            .width(pct(100.))
            .flex_shrink(0.)
            .flex_direction(flex_column())
            .translate(&scroll.0.matrix);
        inner
            .body
            .width(pct(100.))
            .flex_shrink(0.)
            .flex_direction(flex_column())
            .gap(px(0.));
        layout.bind(&mut inner);
        Ok(Box::new(Self {
            inner,
            owner,
            boundary,
            presentation,
            _assembly: assembly,
            _body_host: body_host,
            bindings,
            popup_events: WidgetEventBindings::default(),
            resize_events: WidgetEventBindings::default(),
            model: None,
            published: false,
            layout,
            scroll,
            lifecycle: None,
            document_scroll: document_scroll::Lock::default(),
            final_focus: SelectFinalFocus::default(),
            progress: StateCell::new(0.),
            paint_progress: StateCell::new(0.),
            ready: StateCell::new(false),
        }))
    }
    pub fn body_mut(&mut self) -> &mut Box<W> {
        &mut self.inner.body
    }
    pub fn popup_mut(&mut self) -> &mut Rect {
        self.inner.popup.select_popup_surface_mut()
    }
    /// Access the typed surface which owns the Popup's placement, paint and input.
    pub fn popup_root_mut(&mut self) -> &mut P {
        self.inner.popup.as_mut()
    }
    /// Apply authored metadata and styling to the retained Popup after its recipe.
    pub fn render_popup_root(
        &mut self,
        ctx: &BuildContext,
        props: SelectPopupRootProps<'_>,
        render: impl FnOnce(&mut P, &StateCell<SelectPopupState>),
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        self.presentation.render(ctx, props)?;
        render(&mut self.inner.popup, &self.presentation.state);
        Ok(())
    }
    pub fn popup_id(&self) -> gfx_ui::ids::ElementId {
        self.inner.popup.id()
    }
    pub fn list_id(&self) -> gfx_ui::ids::ElementId {
        self.inner.list.id()
    }
    pub fn scroll_context(&self) -> SelectScrollContext {
        self.scroll.context()
    }
    /// Bind owned Popup children to the scroll viewport. This is identity when the List
    /// scrolls independently, and the Popup's scroll translation when it owns overflow.
    pub fn popup_scroll_transform(&self) -> StateCell<Affine> {
        self.scroll.popup_matrix()
    }
    /// The up overlay shares this content's placement and scroll model.
    pub fn scroll_up_mut(&mut self) -> &mut SelectScrollButtonWithRoot<U, true> {
        &mut self.inner.up
    }
    /// The down overlay shares this content's placement and scroll model.
    pub fn scroll_down_mut(&mut self) -> &mut SelectScrollButtonWithRoot<D, false> {
        &mut self.inner.down
    }
    /// Publish geometry callbacks for the retained popup. Empty offsets restore the numeric
    /// values in `SelectContentProps::position`. Each callback overrides only its own axis.
    pub fn position_offsets(&self) -> State<PositionOffsets> {
        self.layout.offsets.clone()
    }
    /// Set the return-focus behavior for this popup. May be called inside the
    /// content factory or updated on the retained popup.
    pub fn set_final_focus(&mut self, final_focus: SelectFinalFocus) {
        self.final_focus = final_focus;
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &SelectContext<T>,
        props: SelectContentProps,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        let model = context.model()?;
        model.validate(ctx)?;
        props.position.validate()?;
        if props.max_height.is_nan() || props.max_height < 0. {
            return Err(anyhow::anyhow!("Select max height must be nonnegative").into());
        }
        self.bindings.clear();
        self.published = false;
        self.layout.configure(props, &self.bindings)?;
        let view = model.view();
        self.presentation.bind(
            &self.bindings,
            model.popup_status(),
            self.layout.source_position.clone(),
            self.layout.props.align_item_with_trigger,
        );
        let list_semantics = self.inner.list.semantics_handle();
        self.bindings.watch(&view.multiple, move |multiple| {
            if multiple {
                list_semantics.set_multiselectable(true);
            } else {
                list_semantics.clear_multiselectable();
            }
        });
        let (open, ready) = (view.open.clone(), self.ready.clone());
        let available = self
            .bindings
            .cell([open.dependency(), ready.dependency()], move || {
                open.get_val() && ready.get_val()
            });
        let interaction = self.inner.root.interaction_handle();
        let semantics = self.inner.root.semantics_handle();
        let manual = view.manual_unmount.clone();
        let popup_status = model.popup_status();
        let input = available.as_state().clone();
        let exposed = self.bindings.cell(
            [
                input.dependency(),
                manual.dependency(),
                popup_status.dependency(),
            ],
            move || {
                let status = popup_status.get_val();
                input.get_val() || manual.get_val() && !status.active() && status.mounted()
            },
        );
        self.bindings.watch(exposed.as_state(), move |exposed| {
            // The source Positioner blocks pointer targets while closed. Its held Popup still
            // exposes the existing keyboard and accessibility owner until explicit release.
            interaction.set_enabled(exposed);
            semantics.set_excluded(!exposed);
        });
        touch::bind(
            ctx,
            self.popup_id(),
            available.as_state(),
            &self.bindings,
            &self.scroll,
            self.layout.window_size(),
        )?;
        let s = self.scroll.clone();
        self.bindings.watch(&view.open, move |open| {
            s.0.open.set_if_changed(open);
            s.publish(s.0.offset.get_val());
        });
        let c = context.clone();
        self.scroll.0.clear_active.replace(Some(Rc::new(move || {
            if let Ok(m) = c.model() {
                m.clear_highlight();
            }
        })));
        self.inner
            .up
            .configure(ctx, theme, &self.scroll.context())?;
        self.inner
            .down
            .configure(ctx, theme, &self.scroll.context())?;
        let lifecycle =
            lifecycle::Lifecycle::new(ctx, self.popup_id(), context.clone(), self.ready.clone());
        {
            // The Popup's callers keep their handlers while these owned routes are replaced.
            let popup = self.inner.popup.select_popup_surface_mut();
            let mut events = ctx.replace_widget_event_bindings(popup, &mut self.popup_events)?;
            let s = self.scroll.clone();
            popup.on_scroll_by(&mut events, move |e| {
                let d = e.remaining_delta().1;
                let moved = s.move_by(-f64::from(d))?;
                e.consume_delta(0., -moved as f32);
                Ok(())
            });
            let s = self.scroll.clone();
            popup.on_wheel(&mut events, move |e| {
                let d = e.remaining_delta().1;
                if s.flinging() {
                    e.consume_delta(0., d);
                    return Ok(());
                }
                let moved = s.move_by(-f64::from(d) * 40.)?;
                e.consume_delta(0., -moved as f32 / 40.);
                Ok(())
            });
            lifecycle.bind(popup, &mut events);
        }
        let c = context.clone();
        let ready = self.ready.clone();
        let position = self.layout.source_position.clone();
        {
            let root = self.inner.root.as_mut();
            let mut events = ctx.replace_widget_event_bindings(root, &mut self.resize_events)?;
            root.on_viewport_resize_before_layout(&mut events, move |_| {
                // The authored alignment can fall back to an ordinary anchored side.
                if ready.get_val()
                    && position.get_val().0.is_none()
                    && let Ok(m) = c.model()
                    && m.view().open.get_val()
                {
                    m.request_open(false, super::SelectChangeReason::WindowResize, None)?;
                }
                Ok(())
            });
        }
        let (open, ready) = (view.open.clone(), self.ready.clone());
        let target = self
            .bindings
            .cell([open.dependency(), ready.dependency()], move || {
                if open.get_val() && ready.get_val() {
                    1.
                } else {
                    0.
                }
            });
        let aligned = self.layout.props.align_item_with_trigger;
        let motion = theme.motion.clone();
        let status = model.popup_status();
        let policy = self
            .bindings
            .cell([motion.dependency(), status.dependency()], move || {
                if aligned
                    || motion.get_val() == MotionPolicy::Instant
                    || !status.get_val().mounted()
                {
                    MotionPolicy::Instant
                } else {
                    MotionPolicy::Animated(Duration::from_millis(100))
                }
            });
        self.progress = crate::motion::bind_with_easing(
            ctx,
            self.id(),
            &self.bindings,
            target.as_state(),
            policy.as_state(),
            crate::motion::CSS_EASE,
        );
        let l = Rc::downgrade(&lifecycle);
        self.bindings.watch(&self.progress, move |p| {
            if let Some(l) = l.upgrade() {
                l.sample(p);
            }
        });
        let progress = self.progress.clone();
        let status = model.popup_status();
        let paint = self
            .bindings
            .cell([progress.dependency(), status.dependency()], move || {
                let status = status.get_val();
                if status.held() {
                    // The CSS exit keyframes restore the underlying paint when they finish.
                    1.
                } else if status.mounted() {
                    progress.get_val()
                } else {
                    0.
                }
            });
        self.paint_progress = paint.as_state().clone();
        self.inner
            .popup
            .select_popup_surface_mut()
            .opacity(&self.paint_progress);
        // Opacity/zoom preserve descendant fitting and the caller's live scope binding.
        super::skin_popup::apply(
            ctx,
            self.inner.popup.select_popup_surface_mut(),
            self.inner.focus_outline.as_mut(),
            &self.bindings,
            theme,
            &model.view().popup_focus_visible,
        )?;
        self.model = Some(model);
        self.lifecycle = Some(lifecycle);
        Ok(())
    }
    fn before(&mut self, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
        self.owner.validate(ctx)?;
        self.boundary.prepare(ctx)?;
        self.layout.prepare(ctx)?;
        if let Some(m) = &self.model {
            if !self.published {
                // Dynamic hosts prepare only committed children. Failed factory candidates
                // never publish Popup/List ownership or cancel the committed pointer session.
                m.register_popup(
                    self.popup_id(),
                    self.list_id(),
                    self.layout.props.align_item_with_trigger,
                    &self.bindings,
                );
                self.published = true;
            }
            m.prepare(ctx)?;
            if !m.view().open.get_val() {
                self.layout.closed();
            }
        }
        if let Some(l) = &self.lifecycle {
            l.sync(ctx, self.paint_progress.get_val(), &self.final_focus)?;
        }
        let mode = self
            .model
            .as_ref()
            .map_or(document_scroll::Mode::Unlocked, |model| {
                self.document_scroll_mode(model, None)
            });
        self.document_scroll.sync(ctx, self.inner.root.id(), mode)?;
        let changed = self.inner.before_compute_layout(ctx, visible)?;
        // Descendant preparation commits reactive styles and queued membership changes.
        // Preserve this invalidation before Taffy clears it; paint-only transforms do not dirty it.
        self.layout.rows_dirty |= ctx.tree.is_dirty(self.inner.body.id())?;
        Ok(changed)
    }
    fn measured(&mut self, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
        let Some(model) = self.model.as_ref() else {
            return Ok(false);
        };
        // Descendant DynChildren can commit during this layout after Root preparation. Refresh
        // the cached collection before resolving measured item text, never a stale previous map.
        model.prepare(&ctx.build_context())?;
        let old = self.layout.matrix.get_val();
        let old_scroll = self.scroll.0.matrix.get_val();
        let old_popup_scroll = self.scroll.popup_matrix_sample();
        // Touch samples the initial Positioner layout before anchor sizing publishes its width.
        let popup_width = self.inner.popup.get_base().get_size().0;
        let viewport_width = self.layout.window_size().get_val().0;
        let positioned_side = self.layout.measure(
            ctx,
            &mut self.inner,
            model,
            &self.scroll,
            self.paint_progress.get_val(),
        )?;
        let ready = positioned_side.is_some();
        self.ready.set_if_changed(ready);
        if ready && model.view().open.get_val() {
            model.set_popup_aligned(self.scroll.0.aligned.get().is_some());
            // Trigger receives the resolved Positioner side even during selected-item alignment.
            // Offset callbacks can close the popup before the layout result is committed.
            model.view().popup_side.set_if_changed(positioned_side);
        }
        let mode = self.document_scroll_mode(model, Some((popup_width, viewport_width)));
        self.document_scroll
            .sync(&mut ctx.build_context(), self.inner.root.id(), mode)?;
        if ready {
            model.sync_active_tab_stop(ctx.tree);
        }
        if let Some(l) = &self.lifecycle {
            l.sync(
                &mut ctx.build_context(),
                self.paint_progress.get_val(),
                &self.final_focus,
            )?;
            l.sample(self.progress.get_val());
            if let Some((id, visible)) = l.recover_focus(&ctx.build_context()) {
                ctx.request_focus(id, visible);
            }
        }
        if ready
            && let Some(id) = model.take_focus()
            && model.is_item_visible(ctx.tree, id)
        {
            ctx.request_focus(id, true);
        }
        // Revealing a focused row can change only the descendant scroller transform.
        // Finalize that geometry again before publishing semantic/hit bounds, just as
        // when popup placement itself changes; the item/glyph caches remain retained.
        Ok(old != self.layout.matrix.get_val()
            || old_scroll != self.scroll.0.matrix.get_val()
            || old_popup_scroll != self.scroll.popup_matrix_sample())
    }
    fn document_scroll_mode(
        &self,
        model: &Model<T>,
        measurement: Option<(f32, f32)>,
    ) -> document_scroll::Mode {
        use document_scroll::Mode;
        let view = model.view();
        if !view.open.get_val() {
            return Mode::Unlocked;
        }
        let modal = view.modal.get_val();
        if model.opened_by_touch() {
            if modal {
                Mode::Touch { measurement }
            } else {
                Mode::Unlocked
            }
        } else if modal || self.ready.get_val() && model.popup_aligned() {
            Mode::Locked
        } else {
            Mode::Unlocked
        }
    }
    fn hit(
        &self,
        out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        p: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.hit_test(out, p, clip)
    }
    fn portal_hit(
        &self,
        out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        p: (f32, f32),
    ) -> gfx_ui::errors::Result<bool> {
        if !self.ready.get_val() || !self.model.as_ref().is_some_and(|m| m.view().open.get_val()) {
            return Ok(false);
        }
        self.inner.hit_test_portals(out, p)
    }
}
crate::native_alias::native_alias!([<T:Clone+PartialEq+'static,W:Widget+StyleExt+WidgetTraceNode+'static,U:SelectScrollButtonSurface,D:SelectScrollButtonSurface,P:SelectPopupSurface>] SelectContent<T,W,U,D,P> => Surface<W,U,D,P>,build:Self::construct,before:Self::before,hit:Self::hit,after:Self::measured,portal_hit:Self::portal_hit);

#[cfg(test)]
mod tests;
