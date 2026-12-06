//! Independently authored parts of the pinned Base Empty component.
mod skin;
#[cfg(test)]
mod tests;
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider},
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    prose::ProseScope,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    macros::component,
    var::{State, StateCell},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmptyMediaVariant {
    #[default]
    Default,
    Icon,
}
#[derive(Clone, Copy, Default)]
pub struct EmptyMediaProps<'a> {
    pub variant: EmptyMediaVariant,
    pub variant_source: Option<&'a StateCell<EmptyMediaVariant>>,
}

enum Kind {
    Root,
    Header,
    Title,
    Description,
    Content,
    Media(StateCell<EmptyMediaVariant>),
}
impl Kind {
    fn bind_attributes(
        &self,
        ctx: &BuildContext,
        owner: &Provider,
        bindings: &Bindings,
    ) -> anyhow::Result<()> {
        let slot = match self {
            Self::Root => "empty",
            Self::Header => "empty-header",
            Self::Title => "empty-title",
            Self::Description => "empty-description",
            Self::Content => "empty-content",
            Self::Media(_) => "empty-icon",
        };
        let attributes = State::new(Attributes::default().with("slot", slot));
        if let Self::Media(variant) = self {
            let output = attributes.clone();
            bindings.watch(variant, move |variant| {
                let value = match variant {
                    EmptyMediaVariant::Default => "default",
                    EmptyMediaVariant::Icon => "icon",
                };
                output.set_if_changed(
                    Attributes::default()
                        .with("slot", slot)
                        .with("variant", value),
                );
            });
        }
        owner.bind(ctx, &attributes)
    }
}

macro_rules! part {
    ($name:ident $(, $links:ident)?) => {
        #[component(hierarchy:root,initialize:initialize,prepare:prepare)]
        pub struct $name {
            #[child]
            pub root: DynChildren,
            #[default(Bindings::default())]
            bindings: Bindings,
            #[default(None)]
            data: Option<Provider>,
            #[default(None)]
            direction: Option<LayoutDirectionReading>,
            #[default(None)]
            runtime: Option<skin::Runtime>,
            $(#[default(None)] $links: Option<ProseScope>,)?
        }
        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.bindings.attach(ctx, self.id())?;
                self.data = Some(Provider::new(ctx, self.root.as_ref())?);
                self.direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
                $(self.$links = Some(ProseScope::direct_link_descendants(ctx, self.root.as_ref())?);)?
                Ok(())
            }
            fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                if let Some(runtime) = &self.runtime {
                    self.direction.as_ref().unwrap().prepare(ctx)?;
                    runtime.prepare(ctx, self.id())?;
                }
                Ok(())
            }
            fn bind(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
                kind: Kind,
            ) -> gfx_ui::errors::Result<()> {
                // Validate candidate ownership before retiring the accepted bindings.
                let owner = self.data.as_ref().unwrap();
                owner.validate(ctx)?;
                self.bindings.clear();
                kind.bind_attributes(ctx, owner, &self.bindings)?;
                // Native flex direction is local. Resolve the inherited physical source scope
                // before preparing children, so narrow or authored media rows mirror in RTL.
                let source = self.direction.as_ref().unwrap().source();
                self.root.layout_direction(&self.bindings.cell([source.dependency()], move || {
                    source.get_val().unwrap_or_default()
                }));
                self.runtime = Some(skin::install(
                    ctx,
                    &mut self.root,
                    &self.bindings,
                    theme,
                    kind,
                )?);
                Ok(())
            }
        }
    };
}
part!(Empty);
part!(EmptyHeader);
part!(EmptyTitle);
part!(EmptyDescription, _links);
part!(EmptyContent);
part!(EmptyMedia);
macro_rules! plain {
    ($($name:ident => $kind:ident),* $(,)?) => {$(impl $name {
        pub fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> gfx_ui::errors::Result<()> {
            self.bind(ctx, theme, Kind::$kind)
        }
    })*};
}
plain!(Empty => Root, EmptyHeader => Header, EmptyTitle => Title, EmptyDescription => Description, EmptyContent => Content);
impl EmptyMedia {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: EmptyMediaProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let variant = props
            .variant_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.variant));
        self.bind(ctx, theme, Kind::Media(variant))
    }
}
