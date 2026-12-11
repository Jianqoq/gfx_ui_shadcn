use crate::{
    data::{Attributes, SourceElement},
    select::Side,
};
use gfx_ui::{
    build::{Widget, WidgetTraceNode},
    elements::{DynChildren, Rect},
    layout::StyleExt,
    var::State,
};

/// The styling and pointer surface must be the authored widget's actual root.
pub trait SelectScrollButtonSurface: Widget + StyleExt + WidgetTraceNode + 'static {
    fn select_scroll_button_surface_mut(&mut self) -> &mut Rect;
}

impl SelectScrollButtonSurface for Rect {
    fn select_scroll_button_surface_mut(&mut self) -> &mut Rect {
        self
    }
}

impl SelectScrollButtonSurface for DynChildren {
    fn select_scroll_button_surface_mut(&mut self) -> &mut Rect {
        self.surface_mut()
    }
}

#[derive(Clone, Copy)]
pub struct SelectScrollButtonRootProps<'a> {
    pub source_element: SourceElement,
    pub attributes: Option<&'a State<Attributes>>,
    /// Retain the painted source part when its visibility marker is absent.
    pub keep_mounted: bool,
}

impl Default for SelectScrollButtonRootProps<'_> {
    fn default() -> Self {
        Self {
            source_element: SourceElement::Other,
            attributes: None,
            keep_mounted: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SelectScrollButtonState {
    pub up: bool,
    pub visible: bool,
    /// Effective placement. Selected-item alignment has no side.
    pub side: Option<Side>,
}
