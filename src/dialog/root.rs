use super::{
    DialogContent, DialogContentProps, DialogContext, DialogEvents, DialogFocus, DialogState,
    lifecycle::DialogStatus, model::Model,
};
use crate::{bindings::Bindings, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynSlot,
    interaction::component_event::{DismissSource, FocusOrigin},
    layout::StyleExt,
    macros::component,
    prelude::*,
    var::batch,
};
use std::rc::Rc;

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
        self.model.init_timeline(ctx, self.id());
        let model = self.model.clone();
        ctx.on_unmount(self.id(), move |_| {
            model.retire();
            Ok(())
        })?;
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let result = self.model.prepare(ctx);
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
        self.configure_presentation(
            ctx,
            theme,
            state,
            (props, super::Presentation::Dialog),
            events,
            factory,
        )
    }
    pub(crate) fn presentation_source(&self) -> gfx_ui::var::StateCell<super::Presentation> {
        self.model.0.presentation.clone()
    }
    pub(crate) fn configure_presentation<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &DialogState<P>,
        props: (DialogProps, super::Presentation),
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
        self.context().validate(ctx)?;
        let (props, presentation) = props;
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
        let factory = Rc::new(factory);
        self.model
            .0
            .factory
            .replace(Some(Rc::new(move |slot, context, serial| {
                let body = factory.clone();
                let (_, ticket) = slot
                    .set_with::<DialogContent<C>, _>(move |content, ctx| {
                        let model = context.model()?;
                        let current = &model.0.lifecycle;
                        content.configure_presentation(
                            ctx,
                            &model.0.theme,
                            DialogContentProps {
                                progress: Some(&current.progress),
                                overlay_progress: Some(&current.overlay_progress),
                                show_close_button_source: Some(&current.show_close),
                                ..Default::default()
                            },
                            context.close_events(),
                            &model.0.presentation,
                        )?;
                        content.root.visible(&current.present);
                        let popup = content.popup_id();
                        current.popup.set(Some(popup));
                        model
                            .0
                            .popup_semantics
                            .replace(Some(content.root.content.popup.semantics_handle()));
                        model.associate();
                        let mounted = context.clone();
                        content.root.content.popup.on_mounted(ctx, move |e| {
                            mounted.model()?.mounted(serial, e);
                            Ok(())
                        });
                        let visible = context.clone();
                        content.root.content.popup.on_visible(ctx, move |e| {
                            if e.event.visible {
                                visible.model()?.mounted(serial, e);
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
                        content
                            .root
                            .content
                            .popup
                            .on_dismiss_requested(ctx, move |e| {
                                let model = dismissed.model()?;
                                let state = model.state();
                                let reason = match e.event.source {
                                    DismissSource::Escape => super::DialogChangeReason::EscapeKey,
                                    DismissSource::Backdrop | DismissSource::OutsidePointer
                                        if !state.disable_pointer_dismissal.get_val() =>
                                    {
                                        super::DialogChangeReason::OutsidePress
                                    }
                                    DismissSource::FocusOut {
                                        origin: FocusOrigin::KeyboardNavigation { reverse: false },
                                    } if state.modal.get_val() == super::DialogModal::NonModal
                                        && !state.disable_pointer_dismissal.get_val() =>
                                    {
                                        super::DialogChangeReason::FocusOut
                                    }
                                    // The pinned Portal closes on its forward Tab guard. A direct
                                    // programmatic move or reverse traversal preserves the popup.
                                    _ => return Ok(()),
                                };
                                if state.open.get_val() {
                                    model.request(false, reason, None, None, None)?;
                                }
                                Ok(())
                            });
                        let outside = context.clone();
                        content.root.content.overlay.root.on_clicked(
                            ctx,
                            gfx_ui::input::MouseButton::Left,
                            move |_| {
                                let model = outside.model()?;
                                let state = model.state();
                                if state.open.get_val()
                                    && !state.disable_pointer_dismissal.get_val()
                                {
                                    model.request(
                                        false,
                                        super::DialogChangeReason::OutsidePress,
                                        None,
                                        None,
                                        None,
                                    )?;
                                }
                                Ok(())
                            },
                        );
                        let removed = context.clone();
                        ctx.on_unmount(content.id(), move |_| {
                            if let Ok(model) = removed.model() {
                                model.removed(serial);
                            }
                            Ok(())
                        })?;
                        // A close accepted before the queued factory commits must never flash a stale form.
                        if model.state().open.get_val() {
                            body(&mut content.root.content.body, ctx, &context)?;
                        } else {
                            current.present.set(false);
                        }
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(ticket)
            })));
        let model = self.model.clone();
        self.bindings.watch(&state.open, move |_| model.refresh());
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
