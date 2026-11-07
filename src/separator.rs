//! The Base separator publishes its semantic orientation independently of the styling marker.
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider, Reading},
    theme::Theme,
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    ids::ElementId,
    layout::StyleExt,
    lib::taffy::{AlignSelf, Dimension},
    macros::component,
    prelude::*,
    semantics::{SemanticOrientation, SemanticRole},
    var::{State, StateCell},
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}
impl Orientation {
    fn attributes(self) -> Attributes {
        let marker = match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        };
        Attributes::default()
            .with("slot", "separator")
            .with("orientation", marker)
    }

    fn semantic(self) -> SemanticOrientation {
        match self {
            Self::Horizontal => SemanticOrientation::Horizontal,
            Self::Vertical => SemanticOrientation::Vertical,
        }
    }

    fn from_marker(value: &str) -> Option<Self> {
        match value {
            "horizontal" => Some(Self::Horizontal),
            "vertical" => Some(Self::Vertical),
            _ => None,
        }
    }
}

/// Static or reactive orientation, with the optional equivalent of an aria-orientation override.
#[derive(Clone, Copy, Default)]
pub struct SeparatorProps<'a> {
    pub orientation: Orientation,
    pub orientation_source: Option<&'a StateCell<Orientation>>,
    pub accessible_orientation: Option<Orientation>,
}

/// Native render targets expose the Rect that paints their actual root.
pub trait SeparatorSurface: Widget + StyleExt + 'static {
    fn separator_surface_mut(&mut self) -> &mut Rect;
}
impl SeparatorSurface for Rect {
    fn separator_surface_mut(&mut self) -> &mut Rect {
        self
    }
}
impl SeparatorSurface for DynChildren {
    fn separator_surface_mut(&mut self) -> &mut Rect {
        self.surface_mut()
    }
}

/// The default Base Separator with its own native Rect.
pub type Separator = SeparatorRender<Rect>;

/// One retained native root. Authored layout, paint, role, name and input use that same root.
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct SeparatorRender<W: SeparatorSurface = DynChildren> {
    #[child]
    pub root: W,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(State::new(Orientation::Horizontal.attributes()))]
    attributes: State<Attributes>,
    #[default(None)]
    provider: Option<Provider>,
    #[default(None)]
    layout: Option<Rc<SelectorLayout>>,
}
impl<W: SeparatorSurface> SeparatorRender<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        let provider = Provider::new(ctx, self.root.as_ref())?;
        provider.bind(ctx, &self.attributes)?;
        self.provider = Some(provider);
        self.root
            .semantic_role(SemanticRole::Separator)
            .semantic_orientation(SemanticOrientation::Horizontal)
            .flex_shrink(0.0);
        self.layout = Some(SelectorLayout::new(ctx, self.root.as_mut())?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.layout.as_ref().unwrap().refresh(ctx);
        Ok(())
    }

    /// Apply the theme and a static orientation to the actual native root.
    pub fn configure(&mut self, theme: &Theme, orientation: Orientation) {
        self.configure_with_props(
            theme,
            SeparatorProps {
                orientation,
                ..Default::default()
            },
        );
    }

    /// Apply reactive or static orientation and the optional semantic override.
    pub fn configure_with_props(&mut self, theme: &Theme, props: SeparatorProps<'_>) {
        self.bindings.clear();
        let tokens = theme.tokens.clone();
        self.root.separator_surface_mut().color(
            self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().border)
            }),
        );
        let semantics = self.root.semantics_handle();
        let attributes = self.attributes.clone();
        let accessible_orientation = props.accessible_orientation;
        let publish = move |orientation: Orientation| {
            attributes.set_if_changed(orientation.attributes());
            semantics.set_orientation(accessible_orientation.unwrap_or(orientation).semantic());
        };
        if let Some(source) = props.orientation_source {
            self.bindings.watch(source, publish);
        } else {
            publish(props.orientation);
        }
    }
}

struct SelectorLayout {
    owner: ElementId,
    axis: StateCell<Option<Orientation>>,
    data: Reading,
    prepared: Cell<Option<(u64, u64)>>,
}

impl SelectorLayout {
    fn new(ctx: &mut BuildContext, root: &mut impl StyleExt) -> anyhow::Result<Rc<Self>> {
        let owner = root.id();
        let layout = Rc::new(Self {
            owner,
            axis: StateCell::new(Some(Orientation::Horizontal)),
            data: Reading::new(ctx, Rc::downgrade(&root.get_base().get_redraw_signal())),
            prepared: Cell::new(None),
        });
        let bindings = Bindings::default();
        bindings.attach(ctx, owner)?;
        let axis = &layout.axis;
        let width = axis.clone();
        let height = axis.clone();
        let align = axis.clone();
        root.width(
            &bindings.cell([axis.dependency()], move || match width.get_val() {
                Some(Orientation::Horizontal) => pct(100.0).into(),
                Some(Orientation::Vertical) => px(1.0).into(),
                None => Dimension::auto(),
            }),
        )
        .height(&bindings.cell([axis.dependency()], move || {
            if height.get_val() == Some(Orientation::Horizontal) {
                px(1.0).into()
            } else {
                Dimension::auto()
            }
        }))
        .align_self(&bindings.cell([axis.dependency()], move || {
            (align.get_val() == Some(Orientation::Vertical)).then_some(AlignSelf::STRETCH)
        }));

        // Recheck when a later part publishes after this root has prepared. An orphaned native
        // node can outlive its wrapper and data provider, so the callback must own neither.
        let live = Rc::downgrade(&layout);
        ctx.on_layout_inputs_prepared(owner, move |ctx| {
            Ok(live.upgrade().is_some_and(|layout| layout.refresh(ctx)))
        })?;
        Ok(layout)
    }

    fn refresh(&self, ctx: &BuildContext) -> bool {
        let revision = (self.data.revision(), ctx.tree.structure_generation());
        if self.prepared.replace(Some(revision)) == Some(revision) {
            return false;
        }
        // An authored marker can change or disappear independently of accessible orientation.
        let next = self
            .data
            .read(ctx, self.owner, "orientation", Orientation::from_marker)
            .flatten();
        if self.axis.get_val() == next {
            return false;
        }
        self.axis.set(next);
        true
    }
}

#[cfg(test)]
mod tests;
