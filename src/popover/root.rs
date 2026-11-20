use super::{PopoverContent, PopoverContext, Position};
pub use crate::dialog::{
    DialogActionEvents as PopoverActionEvents, DialogChangeReason as PopoverChangeReason,
    DialogEvents as PopoverEvents, DialogFocus as PopoverFocus, DialogModal as PopoverModal,
    DialogStatus as PopoverStatus,
};
use crate::{
    anchored_view::AnchoredInputs,
    dialog::{
        Dialog, DialogModal, DialogProps, DialogState, PopupKind, Presentation,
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
use std::ops::{Deref, DerefMut};
#[derive(Clone)]
pub struct PopoverState<P: Clone + 'static = ()>(DialogState<P>);
impl<P: Clone + 'static> Default for PopoverState<P> {
    fn default() -> Self {
        let state = DialogState::default();
        state.modal.set(DialogModal::NonModal);
        Self(state)
    }
}
impl<P: Clone + 'static> Deref for PopoverState<P> {
    type Target = DialogState<P>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl<P: Clone + 'static> DerefMut for PopoverState<P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
impl<P: Clone + 'static> PopoverState<P> {
    pub fn new(default_open: bool) -> Self {
        let result = Self::default();
        result.open.set(default_open);
        result
    }
    pub fn controlled(open: StateCell<bool>) -> Self {
        let state = DialogState::controlled(open);
        state.modal.set(DialogModal::NonModal);
        Self(state)
    }
    pub fn with_controlled_trigger(
        mut self,
        trigger: StateCell<Option<gfx_ui::ids::ElementId>>,
    ) -> Self {
        self.0 = self.0.with_controlled_trigger(trigger);
        self
    }
}
#[derive(Clone, Default)]
pub struct PopoverProps<'a> {
    pub position: Position,
    pub position_source: Option<&'a StateCell<Position>>,
    pub offsets: Option<&'a State<super::PositionOffsets>>,
    pub initial_focus: PopoverFocus,
    pub final_focus: PopoverFocus,
    pub viewport: Option<&'a StateCell<(f32, f32)>>,
    pub layout_direction: Option<&'a StateCell<crate::direction::Direction>>,
}
#[component(hierarchy:root,initialize:initialize)]
pub struct Popover<P: Clone + 'static = ()> {
    #[child]
    pub root: Dialog<P>,
    #[default(None)]
    inputs: Option<AnchoredInputs>,
}
impl<P: Clone + 'static> Popover<P> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.inputs = Some(AnchoredInputs::new(ctx, self.root.as_ref())?);
        Ok(())
    }
    pub fn context(&self) -> PopoverContext<P> {
        self.root.context()
    }
    pub fn configure<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &PopoverState<P>,
        props: PopoverProps<'_>,
        events: PopoverEvents<P>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<PopoverContent<C>>,
                &mut BuildContext<'a>,
                &PopoverContext<P>,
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
        self.root.configure_surface::<PopoverContent<C>, _>(
            ctx,
            theme,
            &state.0,
            SurfaceConfiguration {
                props: DialogProps {
                    initial_focus: props.initial_focus,
                    final_focus: props.final_focus,
                    show_close_button: false,
                },
                presentation: Presentation::Dialog,
                behavior: PopupKind::Popover,
                passive: None,
                host: super::content::ContentConfiguration {
                    position: inputs.position.clone(),
                    offsets: inputs.offsets.as_state().clone(),
                    viewport: inputs.viewport.clone(),
                    layout_direction: inputs.layout_direction.clone(),
                },
            },
            events,
            factory,
        )
    }
}
