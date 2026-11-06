use super::AlertDialogSize;
use crate::{
    bindings::Bindings,
    button::ButtonEvents,
    dialog::{DialogContent, DialogContentProps, Presentation},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    ids::ElementId,
    layout::StyleExt,
    macros::component,
    var::StateCell,
};
#[derive(Clone, Copy, Default)]
pub struct AlertDialogContentProps<'a> {
    pub size: AlertDialogSize,
    pub size_source: Option<&'a StateCell<AlertDialogSize>>,
    pub labelled_by: Option<ElementId>,
    pub described_by: Option<ElementId>,
    pub progress: Option<&'a StateCell<f32>>,
    pub viewport: Option<&'a StateCell<(f32, f32)>>,
}
#[component(hierarchy:root,initialize:initialize)]
pub struct AlertDialogContent<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: DialogContent<W>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(StateCell::new(Presentation::Alert{small:false}))]
    presentation: StateCell<Presentation>,
}
impl<W: Widget + StyleExt + 'static> AlertDialogContent<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn popup_id(&self) -> ElementId {
        self.root.popup_id()
    }
    pub fn popup_mut(&mut self) -> &mut Rect {
        &mut self.root.root.content.popup
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: AlertDialogContentProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.bindings.clear();
        self.presentation.set_if_changed(
            props
                .size_source
                .map_or(props.size, StateCell::get_val)
                .presentation(),
        );
        if let Some(source) = props.size_source {
            let output = self.presentation.clone();
            self.bindings.watch(source, move |size| {
                output.set_if_changed(size.presentation())
            });
        }
        self.root.configure_presentation(
            ctx,
            theme,
            DialogContentProps {
                show_close_button: false,
                labelled_by: props.labelled_by,
                described_by: props.described_by,
                progress: props.progress,
                viewport: props.viewport,
                ..Default::default()
            },
            ButtonEvents::default(),
            &self.presentation,
            Default::default(),
        )
    }
}
impl AlertDialogContent<DynChildren> {
    pub fn body(&self) -> gfx_ui::elements::DynChildrenHandle {
        self.root.body()
    }
}
