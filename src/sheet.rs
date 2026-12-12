//! Native Sheet: the pinned Base Dialog controller with independent edge geometry and recipes.
mod content;
mod parts;
pub use crate::dialog::{
    DialogAction as SheetAction, DialogActionEvents as SheetActionEvents,
    DialogButton as SheetButton, DialogButtonProps as SheetButtonProps,
    DialogChangeEvent as SheetChangeEvent, DialogChangeReason as SheetChangeReason,
    DialogClose as SheetClose, DialogContext as SheetContext, DialogEvents as SheetEvents,
    DialogFocus as SheetFocus, DialogModal as SheetModal, DialogState as SheetState,
    DialogStatus as SheetStatus, DialogTrigger as SheetTrigger,
};
use crate::{
    bindings::Bindings,
    dialog::{Dialog, DialogContent, DialogProps, PopupKind, Presentation, SurfaceConfiguration},
    theme::Theme,
};
pub use content::{SheetContent, SheetContentProps};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    layout::StyleExt,
    macros::component,
    var::StateCell,
};
pub use parts::{SheetFooter, SheetHeader, SheetTitle};
pub type SheetDescription = crate::dialog::PopupDescription<true>;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SheetSide {
    Top,
    #[default]
    Right,
    Bottom,
    Left,
}
impl From<SheetSide> for Presentation {
    fn from(side: SheetSide) -> Self {
        match side {
            SheetSide::Top => Self::Top,
            SheetSide::Right => Self::Right,
            SheetSide::Bottom => Self::Bottom,
            SheetSide::Left => Self::Left,
        }
    }
}
#[derive(Clone)]
pub struct SheetProps<'a> {
    pub side: SheetSide,
    pub side_source: Option<&'a StateCell<SheetSide>>,
    pub initial_focus: SheetFocus,
    pub final_focus: SheetFocus,
    pub show_close_button: bool,
}
impl Default for SheetProps<'_> {
    fn default() -> Self {
        Self {
            side: SheetSide::Right,
            side_source: None,
            initial_focus: SheetFocus::Auto,
            final_focus: SheetFocus::Auto,
            show_close_button: true,
        }
    }
}
/// A root alias, not an extra layout node. State, focus and physical lifetime share Base Dialog.
#[component(hierarchy:root,initialize:initialize)]
pub struct Sheet<P: Clone + 'static = ()> {
    #[child]
    pub root: Dialog<P>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<P: Clone + 'static> Sheet<P> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root
            .set_action_family(crate::dialog::ActionFamily::Sheet);
        self.bindings.attach(ctx, self.id())
    }
    pub fn context(&self) -> SheetContext<P> {
        self.root.context()
    }
    pub fn configure<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &SheetState<P>,
        props: SheetProps<'_>,
        events: SheetEvents<P>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<C>,
                &mut BuildContext<'a>,
                &SheetContext<P>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.configure_content(
            ctx,
            theme,
            state,
            props,
            events,
            move |content, ctx, context| factory(&mut content.root.content.body, ctx, context),
        )
    }

    /// Composite components can apply their authored classes to the real Sheet popup.
    pub(crate) fn configure_content<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &SheetState<P>,
        props: SheetProps<'_>,
        events: SheetEvents<P>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<DialogContent<C>>,
                &mut BuildContext<'a>,
                &SheetContext<P>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.root.configure_surface(
            ctx,
            theme,
            state,
            SurfaceConfiguration {
                props: DialogProps {
                    initial_focus: props.initial_focus,
                    final_focus: props.final_focus,
                    show_close_button: props.show_close_button,
                },
                presentation: props
                    .side_source
                    .map_or(props.side, StateCell::get_val)
                    .into(),
                behavior: PopupKind::Dialog,
                passive: None,
                host: Default::default(),
            },
            events,
            factory,
        )?;
        self.bindings.clear();
        if let Some(source) = props.side_source {
            let output = self.root.presentation_source();
            self.bindings
                .watch(source, move |side| output.set_if_changed(side.into()));
        }
        Ok(())
    }
}
