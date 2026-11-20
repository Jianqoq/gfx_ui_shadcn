//! Independent PreviewCard state and weak context over the shared native popup lifecycle.
use super::{HoverCardContent, Position};
use crate::{
    anchored_view::AnchoredInputs,
    dialog::{
        self, Dialog, DialogContext, DialogState, PopupKind, Presentation, SurfaceConfiguration,
    },
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    ids::ElementId,
    layout::StyleExt,
    macros::component,
    var::{State, StateCell},
};
#[derive(Clone)]
pub struct HoverCardState<P: Clone + 'static = ()> {
    pub open: StateCell<bool>,
    pub trigger: StateCell<Option<ElementId>>,
    pub payload: State<Option<P>>,
    inner: DialogState<P>,
}
impl<P: Clone + 'static> HoverCardState<P> {
    fn from_inner(inner: DialogState<P>) -> Self {
        // Reading a context clones sources; only construction chooses its nonmodal policy.
        Self {
            open: inner.open.clone(),
            trigger: inner.trigger.clone(),
            payload: inner.payload.clone(),
            inner,
        }
    }
    pub fn new(default_open: bool) -> Self {
        let inner = DialogState::new(default_open);
        inner.modal.set(dialog::DialogModal::NonModal);
        Self::from_inner(inner)
    }
    pub fn controlled(open: StateCell<bool>) -> Self {
        let inner = DialogState::controlled(open);
        inner.modal.set(dialog::DialogModal::NonModal);
        Self::from_inner(inner)
    }
    pub fn with_controlled_trigger(self, trigger: StateCell<Option<ElementId>>) -> Self {
        Self::from_inner(self.inner.with_controlled_trigger(trigger))
    }
}
impl<P: Clone + 'static> Default for HoverCardState<P> {
    fn default() -> Self {
        Self::new(false)
    }
}
#[derive(Clone)]
pub struct HoverCardContext<P: Clone + 'static = ()> {
    pub(crate) base: DialogContext<P>,
}
impl<P: Clone + 'static> HoverCardContext<P> {
    pub fn state(&self) -> anyhow::Result<HoverCardState<P>> {
        self.base.state().map(HoverCardState::from_inner)
    }
    pub fn theme(&self) -> anyhow::Result<Theme> {
        self.base.theme()
    }
    pub fn is_open(&self) -> bool {
        self.base.is_open()
    }
    pub fn status(&self) -> super::HoverCardStatus {
        self.base.status()
    }
    pub fn popup_id(&self) -> Option<ElementId> {
        self.base.popup_id()
    }
    pub fn open(&self, trigger: Option<ElementId>) -> anyhow::Result<bool> {
        self.base.open(trigger)
    }
    pub fn open_with_payload(&self, payload: P) -> anyhow::Result<bool> {
        self.base.open_with_payload(payload)
    }
    pub fn close(&self) -> anyhow::Result<bool> {
        self.base.close()
    }
    pub fn unmount(&self) -> anyhow::Result<()> {
        self.base.unmount()
    }
}
#[derive(Clone, Copy)]
pub struct HoverCardProps<'a> {
    pub position: Position,
    pub position_source: Option<&'a StateCell<Position>>,
    pub offsets: Option<&'a State<super::PositionOffsets>>,
    pub viewport: Option<&'a StateCell<(f32, f32)>>,
    pub layout_direction: Option<&'a StateCell<crate::direction::Direction>>,
}
impl Default for HoverCardProps<'_> {
    fn default() -> Self {
        Self {
            position: Position {
                align_offset: 4.0,
                ..Default::default()
            },
            position_source: None,
            offsets: None,
            viewport: None,
            layout_direction: None,
        }
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct HoverCard<P: Clone + 'static = ()> {
    #[child]
    pub root: Dialog<P>,
    #[default(None)]
    inputs: Option<AnchoredInputs>,
}
impl<P: Clone + 'static> HoverCard<P> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.inputs = Some(AnchoredInputs::new(ctx, self.root.as_ref())?);
        Ok(())
    }
    pub fn context(&self) -> HoverCardContext<P> {
        HoverCardContext {
            base: self.root.context(),
        }
    }
    pub fn configure<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &HoverCardState<P>,
        props: HoverCardProps<'_>,
        events: super::HoverCardEvents<P>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<HoverCardContent<C>>,
                &mut BuildContext<'a>,
                &HoverCardContext<P>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        let inputs = self.inputs.as_ref().unwrap();
        inputs.configure(
            ctx,
            props.position,
            props.position_source,
            props.offsets,
            props.viewport,
            props.layout_direction,
        )?;
        let context = self.context();
        self.root.configure_surface::<HoverCardContent<C>, _>(
            ctx,
            theme,
            &state.inner,
            SurfaceConfiguration {
                props: dialog::DialogProps {
                    initial_focus: dialog::DialogFocus::None,
                    final_focus: dialog::DialogFocus::None,
                    show_close_button: false,
                },
                presentation: Presentation::Dialog,
                behavior: PopupKind::HoverCard,
                passive: None,
                host: crate::anchored_panel::ContentConfiguration {
                    position: inputs.position.clone(),
                    offsets: inputs.offsets.as_state().clone(),
                    viewport: inputs.viewport.clone(),
                    layout_direction: inputs.layout_direction.clone(),
                },
            },
            events,
            move |content, ctx, _| factory(content, ctx, &context),
        )
    }
}
