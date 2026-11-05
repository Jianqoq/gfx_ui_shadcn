//! Independently authored native parts of the pinned Base Bubble component.
mod context;
mod reactions;
pub use reactions::BubbleReactions;
mod skin;
use crate::{data, theme::Theme};
use context::{Kind, Part, Scope};
use gfx_ui::{
    build::BuildContext,
    elements::DynChildren,
    macros::component,
    var::{State, StateCell},
};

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
            #[default(None)]
            data: Option<data::Provider>,
        }
        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::$kind)?);
                self.data = Some(data::Provider::new(ctx, self.root.as_ref())?);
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
        self.data.as_ref().unwrap().bind(
            ctx,
            &State::new(data::Attributes::default().with("slot", "bubble-group")),
        )?;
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
        let attrs = State::new(data::Attributes::default());
        self.data.as_ref().unwrap().bind(ctx, &attrs)?;
        // These are source attributes, not merely internal styling inputs. Other
        // component groups (notably Message) select the live Ghost variant.
        part.bindings.watch(scope.as_state(), move |scope| {
            attrs.set_if_changed(
                data::Attributes::default()
                    .with("slot", "bubble")
                    .with("variant", scope.variant.as_str())
                    .with("align", scope.align.as_str()),
            );
        });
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
        self.data.as_ref().unwrap().bind(
            ctx,
            &State::new(data::Attributes::default().with("slot", "bubble-content")),
        )?;
        skin::content(ctx, &mut self.root, part, theme)
    }
}

impl BubbleVariant {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Secondary => "secondary",
            Self::Muted => "muted",
            Self::Tinted => "tinted",
            Self::Outline => "outline",
            Self::Ghost => "ghost",
            Self::Destructive => "destructive",
        }
    }
}

impl BubbleAlign {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

impl BubbleSide {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }
}

#[cfg(test)]
mod tests;
