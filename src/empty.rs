//! Independently authored parts of the pinned Base Empty component.
mod skin;
use crate::{bindings::Bindings, prose::ProseScope, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::LayoutTreeScope,
    macros::component,
    var::StateCell,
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

macro_rules! part {
    ($name:ident $(, $links:ident)?) => {
        #[component(hierarchy:root,initialize:initialize,prepare:prepare)]
        pub struct $name {
            #[child]
            pub root: DynChildren,
            #[default(Bindings::default())]
            bindings: Bindings,
            #[default(None)]
            window: Option<LayoutTreeScope>,
            #[default(None)]
            runtime: Option<skin::Runtime>,
            $(#[default(None)] $links: Option<ProseScope>,)?
        }
        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.window = Some(ctx.tree.scope().clone());
                self.bindings.attach(ctx, self.id())?;
                $(self.$links = Some(ProseScope::direct_link_descendants(ctx, self.root.as_ref())?);)?
                Ok(())
            }
            fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                if let Some(runtime) = &self.runtime {
                    runtime.prepare(ctx, self.id())?;
                }
                Ok(())
            }
            fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
                anyhow::ensure!(
                    self.window.as_ref() == Some(ctx.tree.scope()),
                    "Empty part belongs to another window"
                );
                // Candidate ownership must be checked before retiring the accepted bindings.
                ctx.validate_owner(self.id())
            }
            fn bind(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
                kind: Kind,
            ) -> gfx_ui::errors::Result<()> {
                self.validate(ctx)?;
                self.bindings.clear();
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
