//! Independently authored parts of the pinned Base Empty component.
mod skin;
use crate::{bindings::Bindings, theme::Theme};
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
    ($name:ident) => {
        #[component(hierarchy:root,initialize:initialize)]
        pub struct $name {
            #[child]
            pub root: DynChildren,
            #[default(Bindings::default())]
            bindings: Bindings,
            #[default(None)]
            window: Option<LayoutTreeScope>,
        }
        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.window = Some(ctx.tree.scope().clone());
                self.bindings.attach(ctx, self.id())
            }
            fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
                anyhow::ensure!(
                    self.window.as_ref() == Some(ctx.tree.scope()),
                    "Empty part belongs to another window"
                );
                anyhow::ensure!(ctx.tree.has_node(self.id()), "Empty part has retired");
                Ok(())
            }
            fn bind(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
                kind: Kind,
            ) -> gfx_ui::errors::Result<()> {
                self.validate(ctx)?;
                self.bindings.clear();
                skin::install(ctx, &mut self.root, &self.bindings, theme, kind)
            }
        }
    };
}
part!(Empty);
part!(EmptyHeader);
part!(EmptyTitle);
part!(EmptyDescription);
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
