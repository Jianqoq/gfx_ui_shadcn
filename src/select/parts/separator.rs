//! Select uses the Base separator role and orientation with its own fixed divider recipe.
use crate::{
    data::{Attributes, SourceElement},
    owner::Owner,
    separator::{Orientation, SeparatorKind, SeparatorProps, SeparatorSkin, SeparatorSurface},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, WidgetTraceNode},
    elements::Rect,
    macros::component,
    var::{State, StateCell},
};

/// The source element and attributes of an authored Select Separator.
#[derive(Clone, Copy)]
pub struct SelectSeparatorRootProps<'a> {
    pub source_element: SourceElement,
    pub attributes: Option<&'a State<Attributes>>,
}

impl Default for SelectSeparatorRootProps<'_> {
    fn default() -> Self {
        Self {
            source_element: SourceElement::Other,
            attributes: None,
        }
    }
}

pub type SelectSeparator = SelectSeparatorWithRoot<Rect>;

/// A separator whose authored widget owns the paint, source attributes and native semantics.
#[component(hierarchy:root,initialize:initialize)]
pub struct SelectSeparatorWithRoot<W: SeparatorSurface + WidgetTraceNode> {
    #[child]
    pub root: W,
    #[default(None)]
    owner: Option<Owner>,
    #[default(None)]
    skin: Option<SeparatorSkin>,
}

impl<W: SeparatorSurface + WidgetTraceNode> SelectSeparatorWithRoot<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Select Separator")?);
        self.skin = Some(SeparatorSkin::new(
            ctx,
            self.root.as_mut(),
            SeparatorKind::Select,
        )?);
        Ok(())
    }

    pub fn configure(&mut self, ctx: &BuildContext, theme: &Theme) -> gfx_ui::errors::Result<()> {
        self.configure_with_props(ctx, theme, SeparatorProps::default())
    }

    /// Set the orientation state and the optional independent accessible orientation.
    pub fn configure_with_props(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        props: SeparatorProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_inner(ctx, theme, props, SelectSeparatorRootProps::default())
    }

    /// Apply the Select recipe, then configure the actual widget with its orientation state.
    pub fn configure_rendered(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        props: SeparatorProps<'_>,
        root: SelectSeparatorRootProps<'_>,
        render: impl FnOnce(&mut W, &StateCell<Orientation>),
    ) -> gfx_ui::errors::Result<()> {
        let orientation = props
            .orientation_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.orientation));
        self.configure_inner(
            ctx,
            theme,
            SeparatorProps {
                orientation_source: Some(&orientation),
                ..props
            },
            root,
        )?;
        render(self.root.as_mut(), &orientation);
        Ok(())
    }

    fn configure_inner(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        props: SeparatorProps<'_>,
        root: SelectSeparatorRootProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let skin = self.skin.as_ref().unwrap();
        skin.configure(self.root.as_mut(), theme, props);
        skin.bind_authored_source(ctx, root.source_element, root.attributes)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
