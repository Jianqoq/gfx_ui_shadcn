//! Render an option on a caller-owned native root with live source state.
use super::{ComboboxItem, ComboboxItemProps, Node};
use crate::{
    bindings::Bindings,
    combobox::ComboboxContext,
    data::{Attributes, Provider, SourceElement},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Opacitable, Widget, WidgetTraceNode},
    elements::{DynChildren, Rect},
    layout::StyleExt,
    var::{Dependency, State, StateCell},
};

/// The paint surface must have the same identity as the authored option.
pub trait ComboboxItemSurface: Widget + StyleExt + WidgetTraceNode + Opacitable + 'static {
    fn combobox_item_surface_mut(&mut self) -> &mut Rect;
}

impl ComboboxItemSurface for Rect {
    fn combobox_item_surface_mut(&mut self) -> &mut Rect {
        self
    }
}

impl ComboboxItemSurface for DynChildren {
    fn combobox_item_surface_mut(&mut self) -> &mut Rect {
        self.surface_mut()
    }
}

/// An authored root with retained, caller-owned option content.
pub type ComboboxItemWithRoot<R, T = String> = ComboboxItem<T, R, DynChildren>;
pub type ComboboxItemContent<T = String> = ComboboxItemWithRoot<Rect, T>;

#[derive(Clone, Copy)]
pub struct ComboboxItemRootProps<'a> {
    pub source_element: SourceElement,
    /// These values override the recipe's data attributes on the actual root.
    pub attributes: Option<&'a State<Attributes>>,
}

impl Default for ComboboxItemRootProps<'_> {
    fn default() -> Self {
        Self {
            source_element: SourceElement::Other,
            attributes: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComboboxItemState {
    pub disabled: bool,
    pub selected: bool,
    pub highlighted: bool,
}

#[derive(Clone)]
struct Signals {
    disabled: StateCell<bool>,
    selected: StateCell<bool>,
    highlighted: StateCell<bool>,
}

impl Signals {
    fn new<T: Clone + PartialEq + 'static>(node: &Node<T>) -> Self {
        Self {
            disabled: node.disabled_state(),
            selected: node.selected(),
            highlighted: node.highlighted(),
        }
    }

    fn dependencies(&self) -> [Dependency; 3] {
        [
            self.disabled.dependency(),
            self.selected.dependency(),
            self.highlighted.dependency(),
        ]
    }

    fn get(&self) -> ComboboxItemState {
        ComboboxItemState {
            disabled: self.disabled.get_val(),
            selected: self.selected.get_val(),
            highlighted: self.highlighted.get_val(),
        }
    }
}

pub(super) fn bind_source<T: Clone + PartialEq + 'static>(
    ctx: &mut BuildContext,
    data: &Provider,
    bindings: &Bindings,
    node: &Node<T>,
    props: ComboboxItemRootProps<'_>,
) -> anyhow::Result<()> {
    data.set_source_element(Some(props.source_element));
    let state = Signals::new(node);
    let authored = props.attributes.cloned();
    let inputs = state
        .dependencies()
        .into_iter()
        .chain(authored.as_ref().map(State::dependency));
    let attrs = bindings.value(inputs, move || {
        let state = state.get();
        let mut attrs = Attributes::default().with("slot", "combobox-item");
        for (key, present) in [
            ("disabled", state.disabled),
            ("selected", state.selected),
            ("highlighted", state.highlighted),
        ] {
            if present {
                attrs = attrs.with(key, "");
            }
        }
        if let Some(authored) = &authored {
            attrs.overlay(&authored.get_ref());
        }
        attrs
    });
    data.bind(ctx, attrs.as_state())
}

/// Create style bindings that retire when the option is reconfigured or removed.
pub struct ComboboxItemStyleContext<'a> {
    bindings: &'a Bindings,
    state: Signals,
}

impl ComboboxItemStyleContext<'_> {
    pub fn bind<V: Copy + PartialEq + 'static>(
        &self,
        compute: impl Fn(ComboboxItemState) -> V + 'static,
    ) -> StateCell<V> {
        let state = self.state.clone();
        self.bindings
            .cell(state.dependencies(), move || compute(state.get()))
            .as_state()
            .clone()
    }

    pub fn bind_value<V: PartialEq + 'static>(
        &self,
        compute: impl Fn(ComboboxItemState) -> V + 'static,
    ) -> State<V> {
        let state = self.state.clone();
        self.bindings
            .value(state.dependencies(), move || compute(state.get()))
            .as_state()
            .clone()
    }
}

impl<T: Clone + PartialEq + 'static, R: ComboboxItemSurface> ComboboxItemWithRoot<R, T> {
    /// Apply the default recipe, then configure the actual option root and retained children.
    pub fn configure_rendered(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &ComboboxContext<T>,
        props: ComboboxItemProps<'_, T>,
        root_props: ComboboxItemRootProps<'_>,
        render: impl FnOnce(&mut R, &mut DynChildren, &ComboboxItemStyleContext<'_>),
    ) -> gfx_ui::errors::Result<()> {
        self.configure_part(ctx, theme, context, props, root_props, true)?;
        render(
            self.root.as_mut(),
            self.label.as_mut(),
            &ComboboxItemStyleContext {
                bindings: &self.bindings,
                state: Signals::new(self.node.as_ref().unwrap()),
            },
        );
        Ok(())
    }
}
