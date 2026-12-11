//! Authored Select option roots and state-dependent styling.
use super::{ItemPresentation, SelectItemProps, SelectItemRender, Surface};
use crate::select::{SelectContext, model::Node};
use crate::{
    bindings::Bindings,
    data::{Attributes, SourceElement},
    theme::Theme,
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, SvgDescendantDefaults, SvgDescendantStyle},
    layout::StyleExt,
    prelude::*,
    text::{TextStyle, TextWrap},
    var::{Dependency, State, StateCell},
};

/// Paint the option on the caller's actual widget, with the same layout and semantic identity.
pub trait SelectItemSurface: Widget + StyleExt + 'static {
    fn select_item_surface_mut(&mut self) -> &mut Rect;
}

impl SelectItemSurface for Rect {
    fn select_item_surface_mut(&mut self) -> &mut Rect {
        self
    }
}

impl SelectItemSurface for DynChildren {
    fn select_item_surface_mut(&mut self) -> &mut Rect {
        self.surface_mut()
    }
}

/// Source identity and authored attributes for a rendered option.
#[derive(Clone, Copy)]
pub struct SelectItemRootProps<'a> {
    pub source_element: SourceElement,
    pub native_button: bool,
    /// Authored values take precedence over the option's data attributes.
    pub attributes: Option<&'a State<Attributes>>,
}

impl Default for SelectItemRootProps<'_> {
    fn default() -> Self {
        Self {
            source_element: SourceElement::Other,
            native_button: false,
            attributes: None,
        }
    }
}

/// The live option state exposed to authored styles.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SelectItemState {
    pub disabled: bool,
    pub selected: bool,
    pub highlighted: bool,
}

#[derive(Clone)]
pub(super) struct ItemSignals {
    disabled: StateCell<bool>,
    selected: StateCell<bool>,
    highlighted: StateCell<bool>,
}

impl ItemSignals {
    pub(super) fn new<T: Clone + PartialEq + 'static>(node: &Node<T>) -> Self {
        Self {
            disabled: node.disabled_state(),
            selected: node.selected(),
            highlighted: node.highlighted(),
        }
    }

    pub(super) fn dependencies(&self) -> [Dependency; 3] {
        [
            self.disabled.dependency(),
            self.selected.dependency(),
            self.highlighted.dependency(),
        ]
    }

    pub(super) fn get(&self) -> SelectItemState {
        SelectItemState {
            disabled: self.disabled.get_val(),
            selected: self.selected.get_val(),
            highlighted: self.highlighted.get_val(),
        }
    }
}

/// Bind authored styling to the option through its current configuration's lifetime.
pub struct SelectItemStyleContext<'a> {
    bindings: &'a Bindings,
    state: ItemSignals,
}

impl SelectItemStyleContext<'_> {
    pub fn bind<V: Copy + PartialEq + 'static>(
        &self,
        compute: impl Fn(SelectItemState) -> V + 'static,
    ) -> StateCell<V> {
        let state = self.state.clone();
        self.bindings
            .cell(state.dependencies(), move || compute(state.get()))
            .as_state()
            .clone()
    }

    pub fn bind_value<V: PartialEq + 'static>(
        &self,
        compute: impl Fn(SelectItemState) -> V + 'static,
    ) -> State<V> {
        let state = self.state.clone();
        self.bindings
            .value(state.dependencies(), move || compute(state.get()))
            .as_state()
            .clone()
    }
}

/// A Select option with a default root and caller-owned widgets in its measured ItemText.
pub type SelectItemContent<T = String> = SelectItemWithRoot<Rect, T>;

/// A Select option whose caller-owned widget is the option's actual root.
#[derive(gfx_ui::macros::WidgetTrace)]
pub struct SelectItemWithRoot<R: SelectItemSurface, T: Clone + PartialEq + 'static = String> {
    #[widget_trace]
    inner: Box<Surface<T, DynChildren, R>>,
}

impl<R: SelectItemSurface, T: Clone + PartialEq + 'static> SelectItemWithRoot<R, T> {
    fn build_item(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let mut inner = Surface::<T, DynChildren, R>::build(ctx)?;
        inner
            .label
            .flex_direction(flex_row())
            .flex_grow(1.)
            .flex_shrink(0.)
            .gap(px(8.));
        let id = inner.id();
        ctx.provide_svg_descendant_style(
            id,
            SvgDescendantStyle {
                inherit_current_color: true,
                ..Default::default()
            },
        )?;
        ctx.provide_svg_descendant_defaults(
            id,
            SvgDescendantDefaults {
                size: Some([16.; 2]),
                flex_shrink: Some(0.),
                pointer_events: Some(gfx_ui::interaction::PointerEvents::None),
            },
        )?;
        Ok(Box::new(Self { inner }))
    }

    fn prepare_item(
        &mut self,
        ctx: &mut BuildContext,
        visible: bool,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.before_compute_layout(ctx, visible)
    }

    fn measured(
        &mut self,
        _: &mut gfx_ui::scene::scene_ctx::SceneCtx,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.measured();
        Ok(false)
    }

    fn hit_item(
        &self,
        out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.hit(out, point, clip)
    }

    /// Change the source kind or value while retaining the measured content and its children.
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &SelectContext<T>,
        props: SelectItemProps<'_, T>,
        render: SelectItemRender,
    ) -> gfx_ui::errors::Result<()> {
        let native_button = render == SelectItemRender::Button;
        self.configure_root(
            ctx,
            theme,
            context,
            props,
            SelectItemRootProps {
                source_element: if native_button {
                    SourceElement::Button
                } else {
                    SourceElement::Other
                },
                native_button,
                attributes: None,
            },
        )
    }

    /// Apply the default recipe and then the authored styling on the same root.
    pub fn configure_rendered(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &SelectContext<T>,
        props: SelectItemProps<'_, T>,
        root: SelectItemRootProps<'_>,
        style: impl FnOnce(&mut R, &SelectItemStyleContext<'_>),
    ) -> gfx_ui::errors::Result<()> {
        self.configure_root(ctx, theme, context, props, root)?;
        style(
            self.inner.root.as_mut(),
            &SelectItemStyleContext {
                bindings: &self.inner.bindings,
                state: ItemSignals::new(self.inner.node.as_ref().unwrap()),
            },
        );
        Ok(())
    }

    fn configure_root(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &SelectContext<T>,
        props: SelectItemProps<'_, T>,
        root: SelectItemRootProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let fg = self.inner.configure(
            ctx,
            theme,
            context,
            props,
            ItemPresentation {
                root,
                authored: true,
            },
        )?;
        let text = self
            .inner
            .bindings
            .value([fg.dependency()], move || TextStyle {
                font_size: Some(14.),
                line_height: Some(20.0.into()),
                color: Some(Brush::Solid(fg.get_val())),
                wrap: Some(TextWrap::None),
                ..Default::default()
            });
        ctx.provide_default_text_style(self.inner.id(), text)?;
        Ok(())
    }

    pub fn content(&self) -> &DynChildren {
        &self.inner.label
    }

    pub fn content_mut(&mut self) -> &mut DynChildren {
        &mut self.inner.label
    }

    pub fn rendered_root(&self) -> &R {
        self.inner.root.as_ref()
    }

    pub fn rendered_root_mut(&mut self) -> &mut R {
        self.inner.root.as_mut()
    }
}
crate::native_alias::native_alias!([<R:SelectItemSurface,T:Clone+PartialEq+'static>]SelectItemWithRoot<R,T> => Surface<T,DynChildren,R>,build:Self::build_item,before:Self::prepare_item,hit:Self::hit_item,after:Self::measured);
