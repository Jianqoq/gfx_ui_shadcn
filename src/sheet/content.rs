use super::{Presentation, SheetSide};
use crate::{
    bindings::Bindings,
    button::ButtonEvents,
    dialog::{DialogContent, DialogContentProps},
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
#[derive(Clone, Copy)]
pub struct SheetContentProps<'a> {
    pub side: SheetSide,
    pub side_source: Option<&'a StateCell<SheetSide>>,
    pub show_close_button: bool,
    pub show_close_button_source: Option<&'a StateCell<bool>>,
    pub labelled_by: Option<ElementId>,
    pub described_by: Option<ElementId>,
    /// Normalized paint progress, not a layout offset. The owning Sheet supplies its own timeline.
    pub progress: Option<&'a StateCell<f32>>,
    pub overlay_progress: Option<&'a StateCell<f32>>,
    pub viewport: Option<&'a StateCell<(f32, f32)>>,
}
impl Default for SheetContentProps<'_> {
    fn default() -> Self {
        Self {
            side: SheetSide::Right,
            side_source: None,
            show_close_button: true,
            show_close_button_source: None,
            labelled_by: None,
            described_by: None,
            progress: None,
            overlay_progress: None,
            viewport: None,
        }
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct SheetContent<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: DialogContent<W>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(StateCell::new(Presentation::Right))]
    presentation: StateCell<Presentation>,
}
impl<W: Widget + StyleExt + 'static> SheetContent<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn popup_id(&self) -> ElementId {
        self.root.popup_id()
    }
    pub fn popup(&self) -> &Rect {
        &self.root.root.content.popup
    }
    pub fn popup_mut(&mut self) -> &mut Rect {
        &mut self.root.root.content.popup
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: SheetContentProps<'_>,
        close: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.bindings.clear();
        self.presentation.set_if_changed(
            props
                .side_source
                .map_or(props.side, StateCell::get_val)
                .into(),
        );
        if let Some(source) = props.side_source {
            let output = self.presentation.clone();
            self.bindings
                .watch(source, move |v| output.set_if_changed(v.into()));
        }
        self.root.configure_presentation(
            ctx,
            theme,
            DialogContentProps {
                show_close_button: props.show_close_button,
                show_close_button_source: props.show_close_button_source,
                labelled_by: props.labelled_by,
                described_by: props.described_by,
                progress: props.progress,
                overlay_progress: props.overlay_progress,
                viewport: props.viewport,
            },
            close,
            &self.presentation,
            Default::default(),
        )
    }
}
impl SheetContent<DynChildren> {
    pub fn body(&self) -> gfx_ui::elements::DynChildrenHandle {
        self.root.body()
    }
}
