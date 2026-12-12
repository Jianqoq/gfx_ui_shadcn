//! Native Base Alert Dialog. The shared modal controller enforces its confirmation policies.
mod action;
mod content;
mod parts;
mod skin;
pub use crate::dialog::{
    DialogActionEvents as AlertDialogActionEvents, DialogChangeReason as AlertDialogChangeReason,
    DialogContext as AlertDialogContext, DialogEvents as AlertDialogEvents,
    DialogFocus as AlertDialogFocus, DialogState as AlertDialogState,
    DialogTrigger as AlertDialogTrigger,
};
use crate::{
    bindings::Bindings,
    dialog::{Dialog, DialogProps, Presentation},
    theme::Theme,
};
pub use action::AlertDialogAction;
pub type AlertDialogOverlay = crate::dialog::PopupOverlay<true>;
pub type AlertDialogPortal<W = gfx_ui::elements::DynChildren> =
    crate::dialog::DialogPortal<W, AlertDialog>;
impl crate::dialog::PortalSlot for AlertDialog {
    const SLOT: Option<&'static str> = Some("alert-dialog-portal");
}
pub use content::{AlertDialogContent, AlertDialogContentProps};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    layout::StyleExt,
    macros::component,
    var::StateCell,
};
pub use parts::{
    AlertDialogCancel, AlertDialogCancelProps, AlertDialogDescription, AlertDialogFooter,
    AlertDialogHeader, AlertDialogMedia, AlertDialogPartProps, AlertDialogTitle,
};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertDialogSize {
    #[default]
    Default,
    Sm,
}
impl AlertDialogSize {
    fn presentation(self) -> Presentation {
        Presentation::Alert {
            small: self == Self::Sm,
        }
    }
}
#[derive(Clone, Default)]
pub struct AlertDialogProps<'a> {
    pub size: AlertDialogSize,
    pub size_source: Option<&'a StateCell<AlertDialogSize>>,
    pub initial_focus: AlertDialogFocus,
    pub final_focus: AlertDialogFocus,
}
#[component(hierarchy:root,initialize:initialize)]
pub struct AlertDialog<P: Clone + 'static = ()> {
    #[child]
    pub root: Dialog<P>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<P: Clone + 'static> AlertDialog<P> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root
            .set_action_family(crate::dialog::ActionFamily::AlertDialog);
        self.bindings.attach(ctx, self.id())
    }
    pub fn context(&self) -> AlertDialogContext<P> {
        self.root.context()
    }
    pub fn configure<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &AlertDialogState<P>,
        props: AlertDialogProps<'_>,
        events: AlertDialogEvents<P>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<C>,
                &mut BuildContext<'a>,
                &AlertDialogContext<P>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.root.configure_presentation(
            ctx,
            theme,
            state,
            (
                DialogProps {
                    initial_focus: props.initial_focus,
                    final_focus: props.final_focus,
                    show_close_button: false,
                },
                props
                    .size_source
                    .map_or(props.size, StateCell::get_val)
                    .presentation(),
                Default::default(),
            ),
            events,
            factory,
        )?;
        self.bindings.clear();
        if let Some(size) = props.size_source {
            let output = self.root.presentation_source();
            self.bindings
                .watch(size, move |size| output.set_if_changed(size.presentation()));
        }
        Ok(())
    }
}
