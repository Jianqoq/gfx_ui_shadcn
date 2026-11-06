//! The Base Drawer uses the shared dialog lifecycle and owns its snap and swipe behavior.
mod content;
mod model;
mod parts;
mod snap;
mod stack;
mod swipe;

pub use crate::dialog::{
    DialogAction as DrawerAction, DialogActionEvents as DrawerActionEvents,
    DialogButton as DrawerButton, DialogButtonProps as DrawerButtonProps,
    DialogChangeEvent as DrawerChangeEvent, DialogChangeReason as DrawerChangeReason,
    DialogFocus as DrawerFocus, DialogModal as DrawerModal, DialogState as DrawerState,
    DialogStatus as DrawerStatus,
};
pub use content::DrawerContent;
pub use model::DrawerContext;
pub use parts::{
    DrawerClose, DrawerDescription, DrawerFooter, DrawerHeader, DrawerOverlay, DrawerPortal,
    DrawerSwipeHandle, DrawerTitle, DrawerTrigger,
};
pub use snap::{DrawerInitialSnap, DrawerSnapPoint};

use crate::{
    dialog::{
        Dialog, DialogEvents, DialogFocusTarget, DialogProps, PopupKind, Presentation,
        SurfaceConfiguration,
    },
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    layout::StyleExt,
    macros::component,
    var::{State, StateCell},
};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawerDirection {
    #[default]
    Down,
    Up,
    Left,
    Right,
}
impl DrawerDirection {
    fn vertical(self) -> bool {
        matches!(self, Self::Down | Self::Up)
    }
    fn sign(self) -> f32 {
        match self {
            Self::Down | Self::Right => 1.0,
            Self::Up | Self::Left => -1.0,
        }
    }
    fn main(self, (x, y): (f32, f32)) -> f32 {
        if self.vertical() { y } else { x }
    }
    fn slot(self) -> &'static str {
        match self {
            Self::Down => "down",
            Self::Up => "up",
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

#[derive(Clone)]
pub struct DrawerProps<'a> {
    pub direction: DrawerDirection,
    pub direction_source: Option<&'a StateCell<DrawerDirection>>,
    pub show_swipe_handle: bool,
    pub snap_points: &'a [DrawerSnapPoint],
    pub snap_points_source: Option<&'a State<Vec<DrawerSnapPoint>>>,
    pub default_snap_point: DrawerInitialSnap,
    /// When supplied, only the owner publishes changes. None in the source means fully open.
    pub snap_point: Option<&'a StateCell<Option<DrawerSnapPoint>>>,
    pub snap_to_sequential_points: bool,
    /// Margin between the popup and the viewport, in logical pixels.
    pub inset: f32,
    pub initial_focus: DrawerFocus,
    pub final_focus: DrawerFocus,
}
impl Default for DrawerProps<'_> {
    fn default() -> Self {
        Self {
            direction: DrawerDirection::Down,
            direction_source: None,
            show_swipe_handle: false,
            snap_points: &[],
            snap_points_source: None,
            default_snap_point: DrawerInitialSnap::First,
            snap_point: None,
            snap_to_sequential_points: false,
            inset: 0.0,
            initial_focus: DrawerFocus::Resolve(Rc::new(|focus| {
                DialogFocusTarget::Target(focus.popup)
            })),
            final_focus: DrawerFocus::Auto,
        }
    }
}
pub struct DrawerSnapChangeEvent {
    pub reason: DrawerChangeReason,
    canceled: bool,
}
impl DrawerSnapChangeEvent {
    pub fn cancel(&mut self) {
        self.canceled = true;
    }
    pub fn is_canceled(&self) -> bool {
        self.canceled
    }
}
pub type DrawerSnapChangeHandler =
    Rc<dyn Fn(Option<DrawerSnapPoint>, &mut DrawerSnapChangeEvent) -> anyhow::Result<()>>;
#[derive(Clone)]
pub struct DrawerEvents<P: Clone + 'static = ()> {
    pub dialog: DialogEvents<P>,
    pub on_snap_point_change: Option<DrawerSnapChangeHandler>,
}
impl<P: Clone + 'static> Default for DrawerEvents<P> {
    fn default() -> Self {
        Self {
            dialog: DialogEvents::default(),
            on_snap_point_change: None,
        }
    }
}

/// The root delegates modal isolation, trigger payload, focus and presence to Base Dialog.
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct Drawer<P: Clone + 'static = ()> {
    #[child]
    pub root: Dialog<P>,
    #[default(Rc::new(model::Controller::default()))]
    controller: Rc<model::Controller>,
}
impl<P: Clone + 'static> Drawer<P> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.controller.attach(ctx, self.id())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if let Some(size) = ctx.viewport_size() {
            self.controller.viewport.set_if_changed(size);
        }
        Ok(())
    }
    pub fn context(&self) -> DrawerContext<P> {
        DrawerContext::new(&self.controller, self.root.context())
    }
    pub fn configure<W, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &DrawerState<P>,
        props: DrawerProps<'_>,
        events: DrawerEvents<P>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        W: Widget + StyleExt + WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<DrawerContent<W>>,
                &mut BuildContext<'a>,
                &DrawerContext<P>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.root.context().validate_window(ctx)?;
        if !props.inset.is_finite() || props.inset < 0.0 {
            return Err(anyhow::anyhow!("Drawer inset must be finite and non-negative").into());
        }
        self.controller
            .configure(state, &props, events.on_snap_point_change);
        let open = state.open.clone();
        let controller = Rc::downgrade(&self.controller);
        let change = events.dialog.on_open_change;
        let root_events = DialogEvents {
            on_open_change: Some(Rc::new(move |next, event| {
                let controller = controller
                    .upgrade()
                    .ok_or_else(|| anyhow::anyhow!("Drawer has retired"))?;
                let (generation, revision) = (controller.generation.get(), open.revision());
                if let Some(change) = &change {
                    change(next, event)?;
                }
                if !next
                    && !event.is_canceled()
                    && controller.generation.get() == generation
                    && (open.revision() == revision || !open.get_val())
                    && !controller.points.get_ref().is_empty()
                {
                    controller.propose(controller.default_snap(), event.reason)?;
                }
                Ok(())
            })),
            on_open_change_complete: events.dialog.on_open_change_complete,
        };
        let controller = Rc::downgrade(&self.controller);
        let presentation = self.root.presentation_source();
        self.root.configure_surface(
            ctx,
            theme,
            state,
            SurfaceConfiguration {
                props: DialogProps {
                    initial_focus: props.initial_focus,
                    final_focus: props.final_focus,
                    show_close_button: false,
                },
                presentation: Presentation::Drawer { exit_ms: 400 },
                behavior: PopupKind::Drawer,
                passive: None,
                host: content::Host {
                    controller: controller.clone(),
                    presentation,
                },
            },
            root_events,
            move |content, ctx, dialog| {
                let controller = controller
                    .upgrade()
                    .ok_or_else(|| anyhow::anyhow!("Drawer has retired"))?;
                factory(
                    content,
                    ctx,
                    &DrawerContext::new(&controller, dialog.clone()),
                )
            },
        )
    }
}
