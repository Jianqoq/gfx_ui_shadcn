use super::{
    DialogContent, DialogContext, DialogEvents, DialogFocus, DialogLayout, DialogState,
    lifecycle::DialogStatus, model::Model,
};
use crate::{bindings::Bindings, popup_retirement::PopupRetirements, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynSlot,
    layout::StyleExt,
    macros::component,
    prelude::*,
    var::{StateCell, batch},
};
use std::rc::Rc;

// Removing an owner invokes its hook; whole-window/candidate teardown can only drop it.
// The lease retires the same popup controller in both cases, even with retained widget boxes.
struct RootLease<P: Clone + 'static>(Model<P>);
impl<P: Clone + 'static> Drop for RootLease<P> {
    fn drop(&mut self) {
        self.0.retire();
    }
}

#[derive(Clone)]
pub struct DialogProps {
    pub initial_focus: DialogFocus,
    pub final_focus: DialogFocus,
    pub show_close_button: bool,
}
impl Default for DialogProps {
    fn default() -> Self {
        Self {
            initial_focus: DialogFocus::Auto,
            final_focus: DialogFocus::Auto,
            show_close_button: true,
        }
    }
}
/// A zero-footprint native owner. Triggers may live anywhere in the same window through context().
/// Every logical mount constructs a fresh typed body; application-owned values remain external.
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct Dialog<P: Clone + 'static = ()> {
    #[child]
    pub root: DynSlot,
    #[default(Model::default())]
    model: Model<P>,
    #[default(false)]
    document_locked: bool,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<P: Clone + 'static> Dialog<P> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.root
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(px(0.0))
            .height(px(0.0));
        self.model.0.scope.replace(Some(ctx.tree.scope().clone()));
        self.model
            .0
            .redraw
            .replace(Some(self.root.get_base().get_redraw_signal()));
        self.model
            .0
            .lifecycle
            .slot
            .replace(Some(self.root.handle()));
        self.model
            .0
            .lifecycle
            .retirements
            .replace(ctx.window_shared(PopupRetirements::default));
        self.model.init_timeline(ctx, self.id());
        self.model.init_entry_retry(ctx, self.id())?;
        let lease = RootLease(self.model.clone());
        ctx.on_unmount(self.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let retirements = self.model.0.lifecycle.retirements.borrow().upgrade();
        if retirements.is_some_and(|retirements| retirements.contains_ancestor(ctx, self.id())) {
            return Ok(());
        }
        let result = self
            .model
            .prepare_passive_focus(ctx)
            .and_then(|_| self.model.prepare(ctx));
        if result.is_ok() {
            self.model.prepare_scopes(ctx);
        }
        // Source useScrollLock follows logical open/modal, independently of Popup's physical
        // lifetime. Retained exits unlock; force-open remounts keep the same owner and lock.
        let locked = result.is_ok() && self.model.requires_document_scroll_lock();
        if self.document_locked != locked {
            ctx.set_document_scroll_lock(self.id(), locked)?;
            self.document_locked = locked;
        }
        result
    }
    pub fn context(&self) -> DialogContext<P> {
        self.model.context()
    }
    pub fn configure<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &DialogState<P>,
        props: DialogProps,
        events: DialogEvents<P>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + gfx_ui::build::WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<C>,
                &mut BuildContext<'a>,
                &DialogContext<P>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.configure_with_layout(
            ctx,
            theme,
            state,
            (props, DialogLayout::default()),
            events,
            factory,
        )
    }
    /// Configure a centered dialog with application-owned layout for the next popup mount.
    pub fn configure_with_layout<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &DialogState<P>,
        (props, layout): (DialogProps, DialogLayout),
        events: DialogEvents<P>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + gfx_ui::build::WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<C>,
                &mut BuildContext<'a>,
                &DialogContext<P>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        layout.validate()?;
        self.configure_presentation(
            ctx,
            theme,
            state,
            (
                props,
                super::Presentation::Dialog,
                super::CenteredConfiguration {
                    layout,
                    ..Default::default()
                },
            ),
            events,
            factory,
        )
    }
    /// Configure a dialog that remembers a viewport-local top-left position after a drag.
    ///
    /// A value of `None` centers the popup. Register a title widget through the body factory's
    /// [DialogContext::register_drag_handle] to let the user move it.
    pub fn configure_movable<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &DialogState<P>,
        (props, layout, position): (DialogProps, DialogLayout, StateCell<Option<(f32, f32)>>),
        events: DialogEvents<P>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + gfx_ui::build::WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<C>,
                &mut BuildContext<'a>,
                &DialogContext<P>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        layout.validate()?;
        self.configure_presentation(
            ctx,
            theme,
            state,
            (
                props,
                super::Presentation::Dialog,
                super::CenteredConfiguration {
                    layout,
                    position: Some(position),
                },
            ),
            events,
            factory,
        )
    }
    pub(crate) fn set_action_family(&mut self, family: super::ActionFamily) {
        self.model.0.action_family.set(family);
    }
    pub(crate) fn presentation_source(&self) -> gfx_ui::var::StateCell<super::Presentation> {
        self.model.0.presentation.clone()
    }
    pub(crate) fn configure_presentation<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &DialogState<P>,
        (props, presentation, host): (
            DialogProps,
            super::Presentation,
            super::CenteredConfiguration,
        ),
        events: DialogEvents<P>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + gfx_ui::build::WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<C>,
                &mut BuildContext<'a>,
                &DialogContext<P>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.configure_surface::<DialogContent<C>, _>(
            ctx,
            theme,
            state,
            super::SurfaceConfiguration {
                props,
                presentation,
                behavior: super::PopupKind::Dialog,
                passive: None,
                host,
            },
            events,
            move |content, ctx, context| factory(&mut content.root.content.body, ctx, context),
        )
    }
    pub(crate) fn configure_surface<H, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &DialogState<P>,
        config: super::SurfaceConfiguration<H::Config>,
        events: DialogEvents<P>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        H: super::PopupSurface<P> + 'static,
        F: for<'a> Fn(
                &mut Box<H>,
                &mut BuildContext<'a>,
                &DialogContext<P>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.context().validate(ctx)?;
        let super::SurfaceConfiguration {
            props,
            presentation,
            behavior,
            passive,
            host,
        } = config;
        self.model.0.kind.set(behavior);
        if !matches!(
            behavior,
            super::PopupKind::Dialog | super::PopupKind::Drawer
        ) {
            self.model.init_hover(ctx, self.id())?;
        }
        if behavior.passive() {
            self.model.init_passive_focus(ctx, self.id())?;
        }
        let was_sheet = self.model.0.presentation.get_val().is_sheet();
        self.model.0.presentation.set_if_changed(presentation);
        self.bindings.clear();
        self.model
            .0
            .generation
            .set(self.model.0.generation.get().wrapping_add(1));
        self.model.0.state.replace(state.clone());
        self.model.0.events.replace(events);
        self.model
            .0
            .lifecycle
            .show_close
            .set(props.show_close_button);
        self.model.0.props.replace(props);
        self.model
            .0
            .passive
            .disabled
            .set(passive.as_ref().is_some_and(|p| p.disabled.get_val()));
        self.model
            .0
            .passive
            .instant
            .set(passive.as_ref().is_some_and(|p| p.instant.get_val()));
        self.model
            .0
            .passive
            .hoverable
            .set(passive.as_ref().is_none_or(|p| p.hoverable.get_val()));
        self.model.0.passive.seen.set(None);
        self.model.0.passive.reference.set(None);
        if self.model.0.lifecycle.phase.get() == DialogStatus::Failed {
            self.model.0.lifecycle.phase.set(DialogStatus::Closed);
        }
        let output = self.model.0.theme.tokens.clone();
        self.bindings
            .watch(&theme.tokens, move |v| output.set_if_changed(v));
        let output = self.model.0.theme.style.clone();
        self.bindings
            .watch(&theme.style, move |v| output.set_if_changed(v));
        let output = self.model.0.theme.motion.clone();
        self.bindings
            .watch(&theme.motion, move |v| output.set_if_changed(v));
        self.model.rebind_sheet_motion(ctx, self.id(), was_sheet);
        let factory = Rc::new(factory);
        self.model
            .0
            .factory
            .replace(Some(Rc::new(move |slot, context, serial| {
                let body = factory.clone();
                let host = host.clone();
                let (_, ticket) = slot
                    .set_with::<H, _>(move |content, ctx| {
                        let model = context.model()?;
                        let current = &model.0.lifecycle;
                        content.configure_surface(
                            ctx,
                            &model.0.theme,
                            &context,
                            super::SurfaceSources {
                                progress: &current.progress,
                                overlay_progress: &current.overlay_progress,
                                show_close: &current.show_close,
                                presentation: &model.0.presentation,
                                anchor: &model.0.anchor,
                                anchor_clipped: &model.0.anchor_clipped,
                            },
                            &host,
                        )?;
                        content.visible(&current.present);
                        let popup = content.panel().id();
                        current.popup.set(Some(popup));
                        current.surface.set(Some(content.id()));
                        model
                            .0
                            .popup_semantics
                            .replace(Some(content.panel().semantics_handle()));
                        model.associate();
                        let mounted = context.clone();
                        content
                            .panel()
                            .on_mounted(ctx, move |e| mounted.model()?.mounted(serial, e));
                        let visible = context.clone();
                        content.panel().on_visible(ctx, move |e| {
                            if e.event.visible {
                                visible.model()?.mounted(serial, e)?;
                            }
                            Ok(())
                        });
                        let final_owner = model.clone();
                        ctx.on_unmount(popup, move |ctx| {
                            if final_owner.0.lifecycle.scope_pending.replace(false) {
                                let focused = ctx.focused_element();
                                let inside = focused.is_some_and(|id| {
                                    id == popup
                                        || ctx.tree.node(id).is_ok_and(|node| {
                                            node.ancestors().any(|n| n.id() == popup)
                                        })
                                });
                                let policy = final_owner.final_focus_target(popup, focused, inside);
                                ctx.suspend_focus_scope(popup, policy);
                            }
                            // Actual popup teardown retires managed trigger ownership even when an
                            // imperative unmount leaves logical open=true. Resolve final focus first.
                            let state = final_owner.state();
                            if !state.controlled_trigger {
                                state.trigger.set_if_changed(None);
                            }
                            final_owner.0.lifecycle.keep_mounted.set(false);
                            if !final_owner.0.alive.get() {
                                final_owner.0.props.replace(DialogProps::default());
                            }
                            Ok(())
                        })?;
                        let dismissed = context.clone();
                        content.panel().on_dismiss_requested(ctx, move |event| {
                            dismissed.dismiss_from_event(event)
                        });
                        let outside = context.clone();
                        if let Some(backdrop) = content.backdrop() {
                            backdrop.on_clicked(ctx, gfx_ui::input::MouseButton::Left, move |_| {
                                let model = outside.model()?;
                                let state = model.state();
                                if state.open.get_val() && !model.pointer_dismissal_disabled() {
                                    model.request(
                                        false,
                                        super::DialogChangeReason::OutsidePress,
                                        None,
                                        None,
                                        None,
                                    )?;
                                }
                                Ok(())
                            });
                        }
                        let removed = context.clone();
                        ctx.on_unmount(content.id(), move |_| {
                            if let Ok(model) = removed.model() {
                                model.removed(serial);
                            }
                            Ok(())
                        })?;
                        // A close accepted before the queued factory commits must never flash a stale form.
                        if model.effective_open() {
                            body(content, ctx, &context)?;
                        } else {
                            current.present.set(false);
                        }
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(ticket)
            })));
        let model = self.model.clone();
        let reporter = ctx.error_reporter();
        self.bindings.watch(&state.open, move |open| {
            if !open {
                model.0.lifecycle.opening_device.set(None);
            }
            model.refresh();
            if let Err(error) = model.sync_availability() {
                reporter.report(error);
            }
        });
        if let Some(passive) = passive {
            let model = self.model.clone();
            let reporter = ctx.error_reporter();
            self.bindings.watch(&passive.disabled, move |value| {
                model.0.passive.disabled.set(value);
                model.refresh();
                if let Err(error) = model.sync_availability() {
                    reporter.report(error);
                }
            });
            let model = self.model.clone();
            self.bindings.watch(&passive.instant, move |value| {
                model.0.passive.instant.set(value);
            });
            let model = self.model.clone();
            self.bindings.watch(&passive.hoverable, move |value| {
                model.0.passive.hoverable.set(value);
            });
        }
        let model = self.model.clone();
        self.bindings
            .watch(&state.trigger, move |_| model.refresh());
        let model = self.model.clone();
        self.bindings
            .watch(&state.modal, move |_| model.invalidate());
        let model = self.model.clone();
        self.bindings
            .watch(&state.disable_pointer_dismissal, move |_| {
                model.invalidate()
            });
        // Publish coherent initial metadata after all sources/factory have been installed.
        batch(|| self.model.refresh());
        Ok(())
    }
}
