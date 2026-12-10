//! Portal host, popup interaction boundary and physical measurement.
mod popup;
mod skin;

use super::{
    DrawerContext, DrawerModal, DrawerOverlay, DrawerPortal, DrawerSnapPoint, DrawerSwipeHandle,
    model::Controller, stack::Member, swipe::Motion,
};
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider},
    dialog::{DialogContext, PopupSurface, Presentation, SurfaceSources},
    native_alias::native_alias,
    theme::Theme,
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynChildren, DynChildrenHandle, Rect},
    ids::ElementId,
    input::{CursorIcon, MouseButton},
    interaction::{PointerEvents, spatial_index::ClipRegion},
    layout::StyleExt,
    macros::{WidgetTrace, component},
    scene::scene_ctx::SceneCtx,
    semantics::SemanticRole,
    var::StateCell,
};
use std::rc::{Rc, Weak};

#[derive(Clone)]
pub(crate) struct Host {
    pub(super) controller: Weak<Controller>,
    pub presentation: StateCell<Presentation>,
}
pub(super) struct Mount {
    pub popup: ElementId,
    pub viewport: StateCell<(f32, f32)>,
    pub stack: Rc<Member>,
    pub presentation: StateCell<Presentation>,
}

#[doc(hidden)]
#[component(hierarchy:root {overlay popup {bleed handle body {children}}},initialize:initialize)]
pub struct DrawerSurface<W: Widget + StyleExt + 'static> {
    #[child]
    pub root: Rect,
    #[child]
    pub overlay: DrawerOverlay,
    #[child]
    #[view_transform]
    #[opacity]
    popup: popup::Popup,
    #[child]
    pub bleed: Rect,
    #[child]
    pub handle: DrawerSwipeHandle,
    #[child]
    #[opacity]
    pub body: Rect,
    #[child]
    pub children: W,
    #[default(None)]
    popup_data: Option<Provider>,
    #[default(None)]
    viewport_data: Option<Provider>,
    #[default(None)]
    body_data: Option<Provider>,
}
impl<W: Widget + StyleExt + 'static> DrawerSurface<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.popup_data = Some(Provider::new(ctx, self.popup.inner.as_ref())?);
        self.viewport_data = Some(super::parts::tag(
            ctx,
            self.root.as_ref(),
            "drawer-viewport",
        )?);
        self.body_data = Some(super::parts::tag(
            ctx,
            self.body.as_ref(),
            "drawer-content",
        )?);
        self.root
            .color(Color::TRANSPARENT)
            .set_pointer_events(PointerEvents::None);
        let popup = self.popup.id();
        let panel = &mut self.popup.inner;
        panel.set_pointer_events(PointerEvents::Auto);
        panel.semantic_role(SemanticRole::Dialog);
        panel.interaction_handle().set_focus_target(true);
        panel.interaction_handle().set_tab_stop(false);
        panel.on_mouse_down(ctx, MouseButton::Left, move |event| {
            event.request_focus_with_visibility(popup, false);
            Ok(())
        });
        self.bleed.set_pointer_events(PointerEvents::None);
        self.bleed.exclude_from_semantics();
        Ok(())
    }
}
/// The popup surface exposes real children and each skinnable part.
#[derive(WidgetTrace)]
pub struct DrawerContent<W: Widget + StyleExt + 'static = DynChildren> {
    #[widget_trace]
    inner: Box<DrawerPortal<DrawerSurface<W>>>,
    bindings: Bindings,
    stack: Rc<Member>,
    motion: Option<Rc<Motion>>,
    stacked_height: Option<StateCell<Option<f32>>>,
}
impl<W: Widget + StyleExt + WidgetTraceNode + 'static> DrawerContent<W> {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let inner = DrawerPortal::<DrawerSurface<W>>::build(ctx)?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        let stack = Member::new(ctx, inner.root.content.popup.id())?;
        Ok(Box::new(Self {
            inner,
            bindings,
            stack,
            motion: None,
            stacked_height: None,
        }))
    }
    fn before(&mut self, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
        self.stack.prepare(ctx)?;
        if let Some(motion) = &self.motion {
            self.inner
                .root
                .content
                .handle
                .root
                .cursor_icon(if motion.dragging.get_val() {
                    CursorIcon::Grabbing
                } else {
                    CursorIcon::Grab
                });
        }
        self.inner.before_compute_layout(ctx, visible)
    }
    fn measure(&mut self, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<()> {
        if let Some(motion) = &self.motion
            && self.inner.is_visible()
        {
            motion.measure(
                ctx.tree.size(self.popup_id())?,
                self.stacked_height
                    .as_ref()
                    .is_some_and(|height| height.get_val().is_some()),
            );
        }
        Ok(())
    }
    fn hit(
        &self,
        hits: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.hit_test(hits, point, clip)
    }
    pub fn popup_id(&self) -> ElementId {
        self.popup().id()
    }
    pub fn popup(&self) -> &Rect {
        &self.inner.root.content.popup.inner
    }
    pub fn popup_mut(&mut self) -> &mut Rect {
        &mut self.inner.root.content.popup.inner
    }
    pub fn content_surface(&self) -> &Rect {
        &self.inner.root.content.body
    }
    pub fn children_mut(&mut self) -> &mut Box<W> {
        &mut self.inner.root.content.children
    }
    pub fn swipe_handle(&mut self) -> &mut DrawerSwipeHandle {
        &mut self.inner.root.content.handle
    }
    pub fn overlay(&mut self) -> &mut DrawerOverlay {
        &mut self.inner.root.content.overlay
    }
}
impl DrawerContent<DynChildren> {
    pub fn body(&self) -> DynChildrenHandle {
        self.inner.root.content.children.handle()
    }
}
native_alias!([<W:Widget+StyleExt+WidgetTraceNode+'static>] DrawerContent<W> => DrawerPortal<DrawerSurface<W>>,build:Self::construct,before:Self::before,hit:Self::hit,projected:Self::measure);

impl<P: Clone + 'static, W: Widget + StyleExt + WidgetTraceNode + 'static> PopupSurface<P>
    for DrawerContent<W>
{
    type Config = Host;

    fn configure_surface(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        dialog: &DialogContext<P>,
        sources: SurfaceSources<'_>,
        host: &Host,
    ) -> gfx_ui::errors::Result<()> {
        self.bindings.clear();
        let controller = host
            .controller
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Drawer has retired"))?;
        let context = DrawerContext::new(&controller, dialog.clone());
        let popup = self.popup_id();
        let viewport = controller.viewport.clone();
        self.inner.root.configure_viewport(Some(&viewport));
        let motion = Motion::new(
            ctx,
            &self.bindings,
            theme,
            &context,
            Mount {
                popup,
                viewport: viewport.clone(),
                stack: self.stack.clone(),
                presentation: host.presentation.clone(),
            },
        )?;
        let surface = &mut self.inner.root.content;
        ctx.set_scroll_parent(
            surface.root.id(),
            gfx_ui::scene::scroll::ScrollParent::WindowRoot,
        )?;
        let (stack, overlay_progress, alpha) = (
            self.stack.stack.clone(),
            sources.overlay_progress.clone(),
            motion.dimming.clone(),
        );
        let opacity = self.bindings.cell(
            [overlay_progress.dependency(), alpha.dependency()],
            move || overlay_progress.get_val() * alpha.get_val(),
        );
        surface.overlay.configure(ctx, opacity.as_state())?;
        let nested = self.stack.nested.clone();
        let modal = controller.modal.clone();
        surface.overlay.visible(
            &self
                .bindings
                .cell([modal.dependency(), nested.dependency()], move || {
                    modal.get_val() == DrawerModal::Modal && !nested.get_val()
                }),
        );
        let interactive = surface.overlay.root.root.interaction_handle();
        self.bindings.watch(&controller.open, move |open| {
            interactive.set_pointer_events(if open {
                PointerEvents::Auto
            } else {
                PointerEvents::None
            })
        });

        let geometry = controller.geometry.clone();
        let points = controller.points.clone();
        let active = controller.active.clone();
        let open = controller.open.clone();
        let dragging = motion.dragging.clone();
        let nested_flags = self.bindings.cell([stack.dependency()], move || {
            (stack.get_val().count > 0, stack.get_val().swiping)
        });
        let data = self.bindings.value(
            [
                geometry.dependency(),
                points.dependency(),
                active.dependency(),
                open.dependency(),
                dragging.dependency(),
                nested_flags.dependency(),
            ],
            move || {
                let direction = geometry.get_val().direction;
                let mut attributes = Attributes::default()
                    .with("slot", "drawer-popup")
                    .with("swipe-direction", direction.slot())
                    .with("swipe-axis", if direction.vertical() { "y" } else { "x" })
                    .with(if open.get_val() { "open" } else { "closed" }, "");
                for (flag, name) in [
                    (!points.get_ref().is_empty(), "snap-points"),
                    (
                        active.get_val() == Some(DrawerSnapPoint::Fraction(1.0)),
                        "expanded",
                    ),
                    (dragging.get_val(), "swiping"),
                    (nested_flags.get_val().0, "nested-drawer-open"),
                    (nested_flags.get_val().1, "nested-drawer-swiping"),
                ] {
                    if flag {
                        attributes = attributes.with(name, "");
                    }
                }
                attributes
            },
        );
        surface
            .popup_data
            .as_ref()
            .unwrap()
            .bind(ctx, data.as_state())?;
        surface
            .handle
            .configure_geometry(ctx, theme, &controller.geometry)?;
        surface
            .handle
            .root
            .on_mouse_down(ctx, MouseButton::Left, move |event| {
                // Native pointer focus would otherwise leave the modal's keyboard scope empty.
                event.request_focus_with_visibility(popup, false);
                Ok(())
            });
        self.stacked_height = Some(skin::configure(
            surface,
            ctx,
            theme,
            &self.bindings,
            skin::Sources {
                controller: &controller,
                stack: &self.stack,
                motion: &motion,
                progress: sources.progress,
            },
        )?);
        self.motion = Some(motion);
        Ok(())
    }

    fn panel(&mut self) -> &mut Rect {
        self.popup_mut()
    }
    fn backdrop(&mut self) -> Option<&mut Rect> {
        Some(&mut self.overlay().root.root)
    }
}
