//! Base's trigger activation plus an owned, transformed world-bounds observation.
use super::{AnchorRect, PopoverContext, PopoverHoverOptions};
use crate::{
    anchored::AnchorClipping,
    bindings::Bindings,
    button::{Button, ButtonProps, ButtonStyle, ButtonStyleHandle},
    button_group::{ButtonGroupItem, ButtonGroupMember},
    dialog::{DialogAction, DialogActionEvents, DialogButton, DialogTrigger},
    native_alias::native_alias,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, HandlerScope, Widget},
    macros::WidgetTrace,
    scene::scene_ctx::SceneCtx,
    var::{StateCell, batch},
};
use std::{cell::RefCell, rc::Rc};
#[derive(WidgetTrace)]
pub struct PopoverTrigger<W: DialogAction = DialogButton, P: Clone + 'static = ()> {
    #[widget_trace]
    pub inner: Box<DialogTrigger<W, P>>,
    bindings: Bindings,
    geometry: StateCell<Option<AnchorRect>>,
    anchor_clipped: StateCell<AnchorClipping>,
    visible: bool,
    link: Rc<RefCell<Option<crate::dialog::HoverLink<P>>>>,
    enter_scope: HandlerScope,
    leave_scope: HandlerScope,
    blur_scope: HandlerScope,
}
fn build<W: DialogAction, P: Clone + 'static>(
    ctx: &mut BuildContext,
) -> gfx_ui::errors::Result<Box<PopoverTrigger<W, P>>> {
    let mut inner = DialogTrigger::<W, P>::build(ctx)?;
    inner.set_action_part(ctx, crate::dialog::ActionPart::PopoverTrigger)?;
    let link = Rc::new(RefCell::new(None::<crate::dialog::HoverLink<P>>));
    let bindings = Bindings::default();
    bindings.attach(ctx, inner.id())?;
    Ok(Box::new(PopoverTrigger {
        inner,
        bindings,
        geometry: StateCell::new(None),
        anchor_clipped: StateCell::default(),
        visible: true,
        link,
        enter_scope: HandlerScope::default(),
        leave_scope: HandlerScope::default(),
        blur_scope: HandlerScope::default(),
    }))
}
fn before<W: DialogAction, P: Clone + 'static>(
    value: &mut PopoverTrigger<W, P>,
    ctx: &mut BuildContext,
    parent_visible: bool,
) -> gfx_ui::errors::Result<bool> {
    let visible = value.inner.before_compute_layout(ctx, parent_visible)?;
    value.ensure_handlers(ctx)?;
    value.visible = visible;
    if !visible {
        batch(|| {
            value.geometry.set_if_changed(None);
            value
                .anchor_clipped
                .set_if_changed(AnchorClipping::default());
        });
    }
    Ok(visible)
}
fn after<W: DialogAction, P: Clone + 'static>(
    value: &mut PopoverTrigger<W, P>,
    scene: &mut SceneCtx,
) -> gfx_ui::errors::Result<bool> {
    if value.visible {
        let bounds = value.inner.get_base().world_bounds();
        let clipped = bounds.area() > 0.0
            && scene
                .clipped_window_bounds(bounds)
                .is_none_or(|visible| visible.area() <= 0.0);
        batch(|| {
            value.geometry.set_if_changed(Some(AnchorRect {
                x: bounds.x0,
                y: bounds.y0,
                width: bounds.width(),
                height: bounds.height(),
            }));
            value
                .anchor_clipped
                .set_if_changed(AnchorClipping::uniform(clipped));
        });
    }
    Ok(false)
}
fn hit<W: DialogAction, P: Clone + 'static>(
    value: &PopoverTrigger<W, P>,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    value.inner.hit_test(out, point, clip)
}
native_alias!([<W:DialogAction,P:Clone+'static>] PopoverTrigger<W,P> => DialogTrigger<W,P>,build:build,before:before,hit:hit,after:after);
impl<W: DialogAction + ButtonGroupMember, P: Clone + 'static> ButtonGroupMember
    for PopoverTrigger<W, P>
{
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        self.inner.set_button_group_item(item);
    }

    fn manages_group_focus() -> bool {
        W::manages_group_focus()
    }
}

/// Render-action props, payload and source-compatible hover policy belong to one configuration.
pub struct PopoverTriggerProps<'a, A, P = ()> {
    pub action: A,
    pub payload: Option<P>,
    pub hover: PopoverHoverOptions,
    pub hover_source: Option<&'a StateCell<PopoverHoverOptions>>,
}
impl<A, P> PopoverTriggerProps<'_, A, P> {
    pub fn new(action: A) -> Self {
        Self {
            action,
            payload: None,
            hover: PopoverHoverOptions::default(),
            hover_source: None,
        }
    }
}
impl<W: DialogAction, P: Clone + 'static> PopoverTrigger<W, P> {
    fn ensure_handlers(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if !self.enter_scope.is_alive() {
            let current = self.link.clone();
            self.inner.root.on_hovered(ctx, move |e| {
                let link = current.borrow().clone();
                if let Some(link) = link {
                    link.enter(e.pointer())?;
                }
                Ok(())
            });
            self.enter_scope = ctx.hovered_scope(self.id());
        }
        if !self.leave_scope.is_alive() {
            let current = self.link.clone();
            self.inner.root.on_hovered_out(ctx, move |e| {
                let link = current.borrow().clone();
                if let Some(link) = link {
                    link.leave(e.pointer())?;
                }
                Ok(())
            });
            self.leave_scope = ctx.hovered_out_scope(self.id());
        }
        if !self.blur_scope.is_alive() {
            let current = self.link.clone();
            self.blur_scope = ctx.observe_blurred(self.id(), move |event| {
                let link = current.borrow().clone();
                if let Some(link) = link {
                    link.trigger_blurred(event)?;
                }
                Ok(())
            })?;
        }
        Ok(())
    }
    pub fn configure<'a>(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &PopoverContext<P>,
        props: PopoverTriggerProps<'a, W::Props<'a>, P>,
        events: DialogActionEvents,
    ) -> gfx_ui::errors::Result<()> {
        let options = props
            .hover_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.hover));
        options.get_val().validate()?;
        self.inner
            .configure(ctx, theme, context, props.action, props.payload, events)?;
        self.bindings.clear();
        context.register_anchor(
            ctx,
            self.id(),
            &self.geometry,
            Some(&self.anchor_clipped),
            &self.bindings,
        )?;
        let link = context.register_hover(ctx, self.id(), &options, &self.bindings)?;
        self.link.replace(Some(link));
        let slot = self.link.clone();
        self.bindings.on_retire(move || {
            slot.borrow_mut().take();
        });
        self.ensure_handlers(ctx)
    }
}

impl<P: Clone + 'static> PopoverTrigger<Button, P> {
    /// Style the native Button without replacing its live anchor or hover registration.
    /// Uses Button's existing color/metrics dependencies and Motion policy.
    pub fn configure_with_style<'a>(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &PopoverContext<P>,
        props: PopoverTriggerProps<'a, ButtonProps<'a>, P>,
        events: DialogActionEvents,
        style: impl ButtonStyle,
    ) -> gfx_ui::errors::Result<()> {
        self.configure(
            ctx,
            theme,
            context,
            PopoverTriggerProps {
                action: ButtonProps {
                    style: Some(&ButtonStyleHandle::new(style)),
                    ..props.action
                },
                ..props
            },
            events,
        )
    }
}
