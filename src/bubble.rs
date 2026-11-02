//! Independently authored native parts of the pinned Base Bubble component.
mod context;
mod reactions;
pub use reactions::BubbleReactions;
mod skin;
use crate::theme::Theme;
use context::{Kind, Part, Scope};
use gfx_ui::{build::BuildContext, elements::DynChildren, macros::component, var::StateCell};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BubbleVariant {
    #[default]
    Default,
    Secondary,
    Muted,
    Tinted,
    Outline,
    Ghost,
    Destructive,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BubbleAlign {
    #[default]
    Start,
    End,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BubbleSide {
    Top,
    #[default]
    Bottom,
}
#[derive(Clone, Copy, Default)]
pub struct BubbleProps<'a> {
    pub variant: BubbleVariant,
    pub variant_source: Option<&'a StateCell<BubbleVariant>>,
    pub align: BubbleAlign,
    pub align_source: Option<&'a StateCell<BubbleAlign>>,
}
#[derive(Clone, Copy)]
pub struct BubbleReactionsProps<'a> {
    pub side: BubbleSide,
    pub side_source: Option<&'a StateCell<BubbleSide>>,
    pub align: BubbleAlign,
    pub align_source: Option<&'a StateCell<BubbleAlign>>,
}
impl Default for BubbleReactionsProps<'_> {
    fn default() -> Self {
        Self {
            side: BubbleSide::Bottom,
            side_source: None,
            align: BubbleAlign::End,
            align_source: None,
        }
    }
}
macro_rules! part {
    ($name:ident, $kind:ident) => {
        #[component(hierarchy:root, initialize:initialize, prepare:prepare)]
        pub struct $name {
            #[child]
            pub root: DynChildren,
            #[default(None)]
            part: Option<Part>,
        }
        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::$kind)?);
                Ok(())
            }
            fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part.as_ref().unwrap().prepare(ctx)
            }
        }
    };
}
part!(BubbleGroup, Group);
part!(Bubble, Bubble);
part!(BubbleContent, Content);

impl BubbleGroup {
    pub fn configure(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        part.bindings.clear();
        skin::group(&mut self.root);
        Ok(())
    }
}
impl Bubble {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        props: BubbleProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        part.bindings.clear();
        let variant = props
            .variant_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.variant));
        let align = props
            .align_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.align));
        let v = variant.clone();
        let a = align.clone();
        let scope = part
            .bindings
            .cell([v.dependency(), a.dependency()], move || Scope {
                variant: v.get_val(),
                align: a.get_val(),
            });
        part.bind_scope_source(scope.as_state());
        skin::bubble(&mut self.root, &part.bindings, variant, align);
        Ok(())
    }
}
impl BubbleContent {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        part.bindings.clear();
        skin::content(ctx, &mut self.root, part, theme)
    }
}
