//! Shared mount/focus lifecycle with separate centered and anchored surface adapters.
use super::{DialogContext, DialogLayout, DialogProps, Presentation, movement::Movement};
use crate::anchored::{AnchorClipping, AnchorRect};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::Rect,
    layout::StyleExt,
    var::StateCell,
};
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum PopupKind {
    #[default]
    Dialog,
    Drawer,
    Popover,
    Menu,
    MenuBar(gfx_ui::ids::ElementId),
    ContextMenu,
    Submenu,
    Tooltip,
    HoverCard,
}
impl PopupKind {
    pub(super) fn menu(self) -> bool {
        matches!(
            self,
            Self::Menu | Self::MenuBar(_) | Self::ContextMenu | Self::Submenu
        )
    }
    pub(super) fn passive(self) -> bool {
        matches!(self, Self::Tooltip | Self::HoverCard)
    }
}
#[derive(Clone)]
pub(crate) struct PassiveSources {
    pub disabled: StateCell<bool>,
    pub instant: StateCell<bool>,
    pub hoverable: StateCell<bool>,
}
pub(crate) struct SurfaceConfiguration<C> {
    pub props: DialogProps,
    pub presentation: Presentation,
    pub behavior: PopupKind,
    pub passive: Option<PassiveSources>,
    pub host: C,
}
#[derive(Clone, Default)]
pub(crate) struct CenteredConfiguration {
    pub layout: DialogLayout,
    pub position: Option<StateCell<Option<(f32, f32)>>>,
}
pub(crate) struct SurfaceSources<'a> {
    pub progress: &'a StateCell<f32>,
    pub overlay_progress: &'a StateCell<f32>,
    pub show_close: &'a StateCell<bool>,
    pub presentation: &'a StateCell<Presentation>,
    pub anchor: &'a StateCell<Option<AnchorRect>>,
    pub anchor_clipped: &'a StateCell<AnchorClipping>,
}
pub(crate) trait PopupSurface<P: Clone + 'static>:
    Widget + StyleExt + WidgetTraceNode
{
    type Config: Clone + 'static;
    fn configure_surface(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &crate::theme::Theme,
        context: &DialogContext<P>,
        sources: SurfaceSources<'_>,
        config: &Self::Config,
    ) -> gfx_ui::errors::Result<()>;
    fn panel(&mut self) -> &mut Rect;
    fn backdrop(&mut self) -> Option<&mut Rect> {
        None
    }
}
impl<P: Clone + 'static, W: Widget + StyleExt + WidgetTraceNode + 'static> PopupSurface<P>
    for super::DialogContent<W>
{
    type Config = CenteredConfiguration;
    fn configure_surface(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &crate::theme::Theme,
        context: &DialogContext<P>,
        sources: SurfaceSources<'_>,
        config: &CenteredConfiguration,
    ) -> gfx_ui::errors::Result<()> {
        let movement = config
            .position
            .as_ref()
            .map(|position| Movement::new(self.popup_id(), position.clone()));
        let model = context.model()?;
        self.configure_placement(
            ctx,
            theme,
            super::DialogContentProps {
                progress: Some(sources.progress),
                overlay_progress: Some(sources.overlay_progress),
                show_close_button_source: Some(sources.show_close),
                ..Default::default()
            },
            context.close_events(),
            sources.presentation,
            super::content::Placement {
                layout: config.layout,
                movement: movement.as_ref(),
                sheet_translation: Some(&model.0.lifecycle.sheet_translation),
            },
        )?;
        model.0.lifecycle.movement.replace(movement);
        Ok(())
    }
    fn panel(&mut self) -> &mut Rect {
        &mut self.root.content.popup
    }
    fn backdrop(&mut self) -> Option<&mut Rect> {
        Some(&mut self.root.content.overlay.root)
    }
}
