//! The Base separator publishes its semantic orientation independently of the styling marker.
use crate::{data::Attributes, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    layout::StyleExt,
    macros::component,
    semantics::SemanticOrientation,
    var::StateCell,
};

mod skin;
pub(crate) use skin::{SeparatorKind, SeparatorSkin};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}
impl Orientation {
    fn attributes(self, kind: SeparatorKind) -> Attributes {
        let marker = match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        };
        Attributes::default()
            .with("slot", kind.slot())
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
    #[default(None)]
    skin: Option<SeparatorSkin>,
}
impl<W: SeparatorSurface> SeparatorRender<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.skin = Some(SeparatorSkin::new(
            ctx,
            self.root.as_mut(),
            SeparatorKind::Standalone,
        )?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.skin.as_ref().unwrap().prepare(ctx);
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
        self.skin
            .as_ref()
            .unwrap()
            .configure(self.root.as_mut(), theme, props);
    }
}

#[cfg(test)]
mod tests;
