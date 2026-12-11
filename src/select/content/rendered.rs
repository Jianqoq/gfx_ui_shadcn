//! Authored Select Popup identity, data attributes and live styling state.
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider, SourceElement},
    select::{Align, SelectPopupTransition, Side, transition::Status, trigger::popup_side_data},
};
use gfx_ui::{
    build::{BuildContext, Opacitable, Widget, WidgetTraceNode},
    elements::{DynChildren, Rect},
    layout::StyleExt,
    var::{State, StateCell},
};

/// The paint surface is the actual Popup root. Its opacity layer includes the list and overlays.
pub trait SelectPopupSurface: Widget + StyleExt + WidgetTraceNode + Opacitable + 'static {
    fn select_popup_surface_mut(&mut self) -> &mut Rect;
}

impl SelectPopupSurface for Rect {
    fn select_popup_surface_mut(&mut self) -> &mut Rect {
        self
    }
}

impl SelectPopupSurface for DynChildren {
    fn select_popup_surface_mut(&mut self) -> &mut Rect {
        self.surface_mut()
    }
}

#[derive(Clone, Copy)]
pub struct SelectPopupRootProps<'a> {
    pub source_element: SourceElement,
    pub attributes: Option<&'a State<Attributes>>,
}

impl Default for SelectPopupRootProps<'_> {
    fn default() -> Self {
        Self {
            source_element: SourceElement::Other,
            attributes: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectPopupState {
    pub open: bool,
    /// Effective Positioner side. Selected-item alignment has no side.
    pub side: Option<Side>,
    pub align: Align,
    pub transition: SelectPopupTransition,
    /// The authored alignment mode, even when placement falls back to anchoring.
    pub align_item_with_trigger: bool,
}

pub(super) struct Presentation {
    source: Provider,
    attributes: Bindings,
    pub state: StateCell<SelectPopupState>,
}

impl Presentation {
    pub fn new(ctx: &mut BuildContext, popup: &impl Widget) -> anyhow::Result<Self> {
        let source = Provider::new(ctx, popup)?;
        let attributes = Bindings::default();
        attributes.attach(ctx, popup.id())?;
        let state = StateCell::new(SelectPopupState {
            open: false,
            side: Some(Side::Bottom),
            align: Align::Center,
            transition: SelectPopupTransition::Idle,
            align_item_with_trigger: true,
        });
        let presentation = Self {
            source,
            attributes,
            state,
        };
        presentation.render(ctx, SelectPopupRootProps::default())?;
        Ok(presentation)
    }

    pub fn bind(
        &self,
        bindings: &Bindings,
        status: StateCell<Status>,
        position: StateCell<(Option<Side>, Align)>,
        align_item_with_trigger: bool,
    ) {
        let source = bindings.cell([status.dependency(), position.dependency()], move || {
            let status = status.get_val();
            let (side, align) = position.get_val();
            SelectPopupState {
                open: status.active(),
                side,
                align,
                transition: status.source_phase(),
                align_item_with_trigger,
            }
        });
        // Reconfiguring the content can replace its model and layout signals. Callers retain
        // a single Popup state for the lifetime of the authored widget.
        let state = self.state.clone();
        bindings.watch(source.as_state(), move |value| state.set_if_changed(value));
    }

    pub fn render(
        &self,
        ctx: &BuildContext,
        props: SelectPopupRootProps<'_>,
    ) -> anyhow::Result<()> {
        self.source.set_source_element(Some(props.source_element));
        self.attributes.clear();
        let state = self.state.clone();
        let authored = props.attributes.cloned();
        let mut dependencies = vec![state.dependency()];
        dependencies.extend(authored.iter().map(|value| value.dependency()));
        let source = self.attributes.value(dependencies, move || {
            let state = state.get_val();
            let mut attributes = state.transition.apply(
                Attributes::default()
                    .with("slot", "select-content")
                    .with(
                        "align-trigger",
                        if state.align_item_with_trigger {
                            "true"
                        } else {
                            "false"
                        },
                    )
                    .with("side", state.side.map_or("none", popup_side_data))
                    .with(
                        "align",
                        match state.align {
                            Align::Start => "start",
                            Align::Center => "center",
                            Align::End => "end",
                        },
                    )
                    .with(if state.open { "open" } else { "closed" }, ""),
            );
            if let Some(authored) = &authored {
                attributes.overlay(&authored.get_ref());
            }
            attributes
        });
        self.source.bind(ctx, source.as_state())
    }
}
