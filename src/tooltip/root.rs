//! Retained native root and popup factory; state, handles and group participation have separate owners.
use super::{
    TooltipContent, TooltipContext, TooltipEvents, TooltipProps, TooltipState,
    participation::Participation,
};
use crate::{
    anchored_view::AnchoredInputs,
    bindings::Bindings,
    dialog::{self, Dialog, PassiveSources, PopupKind, Presentation, SurfaceConfiguration},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    layout::StyleExt,
    macros::component,
    var::StateCell,
};
use std::rc::Rc;
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct Tooltip<P: Clone + 'static = ()> {
    #[child]
    pub root: Dialog<P>,
    #[default(None)]
    inputs: Option<AnchoredInputs>,
    #[default(None)]
    participation: Option<Rc<Participation<P>>>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(StateCell::new(true))]
    pointer_events: StateCell<bool>,
}
impl<P: Clone + 'static> Tooltip<P> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.inputs = Some(AnchoredInputs::new(ctx, self.root.as_ref())?);
        self.participation = Some(Participation::new(
            ctx,
            self.root.as_ref(),
            self.root.context(),
        )?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.participation.as_ref().unwrap().prepare(ctx)
    }
    pub fn context(&self) -> TooltipContext<P> {
        TooltipContext {
            base: self.root.context(),
            participation: Rc::downgrade(self.participation.as_ref().unwrap()),
        }
    }
    pub fn configure<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &TooltipState<P>,
        props: TooltipProps<'_>,
        events: TooltipEvents<P>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<TooltipContent<C>>,
                &mut BuildContext<'a>,
                &TooltipContext<P>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.context().base.validate_window(ctx)?;
        let inputs = self.inputs.as_ref().unwrap();
        inputs.configure(
            ctx,
            props.position,
            props.position_source,
            props.viewport,
            props.layout_direction,
        )?;
        self.bindings.clear();
        let hoverable = StateCell::new(!props.disable_hoverable_popup);
        if let Some(source) = props.disable_hoverable_popup_source {
            let output = hoverable.clone();
            self.bindings
                .watch(source, move |disabled| output.set_if_changed(!disabled));
        }
        let open = state.open.clone();
        let disabled = state.disabled.clone();
        let interactive = hoverable.clone();
        let pointer = self.bindings.cell(
            [
                open.dependency(),
                disabled.dependency(),
                interactive.dependency(),
            ],
            move || open.get_val() && !disabled.get_val() && interactive.get_val(),
        );
        let output = self.pointer_events.clone();
        self.bindings.watch(pointer.as_state(), move |value| {
            output.set_if_changed(value)
        });
        let participation = self.participation.as_ref().unwrap().clone();
        let context = self.context();
        self.root.configure_surface::<TooltipContent<C>, _>(
            ctx,
            theme,
            &state.dialog(),
            SurfaceConfiguration {
                props: dialog::DialogProps {
                    initial_focus: dialog::DialogFocus::None,
                    final_focus: dialog::DialogFocus::None,
                    show_close_button: false,
                },
                presentation: Presentation::Tooltip,
                behavior: PopupKind::Tooltip,
                passive: Some(PassiveSources {
                    disabled: state.disabled.clone(),
                    instant: participation.member.instant.clone(),
                    hoverable,
                }),
                host: super::content::ContentConfiguration {
                    pointer_events: self.pointer_events.clone(),
                    position: inputs.position.clone(),
                    viewport: inputs.viewport.clone(),
                    layout_direction: inputs.layout_direction.clone(),
                },
            },
            events,
            move |content, ctx, _| factory(content, ctx, &context),
        )?;
        participation.bind(ctx, state);
        Ok(())
    }
}
