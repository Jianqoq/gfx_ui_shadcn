//! Ten independently composable parts of the pinned Base Item.
mod context;
mod media;
#[cfg(test)]
mod motion_tests;
mod paint;
mod skin;
use crate::{
    data::{Attributes, Provider},
    interaction::Control,
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    owner::Owner,
    prose::{ProseContext, ProseScope},
    separator::{Orientation, Separator},
    theme::Theme,
};
use context::{Kind, Part};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetEventBindings},
    elements::DynChildren,
    interaction::component_event::Activated,
    layout::StyleExt,
    macros::component,
    scene::event_ctx::EventCtx,
    var::{State, StateCell},
};
pub use media::{ItemIcon, ItemIconProps, ItemImage};
use std::rc::Rc;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemSize {
    #[default]
    Default,
    Sm,
    Xs,
}
impl ItemSize {
    pub(super) fn wire(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Xs => "xs",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemVariant {
    #[default]
    Default,
    Outline,
    Muted,
}
impl ItemVariant {
    fn wire(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
            Self::Muted => "muted",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemMediaVariant {
    #[default]
    Default,
    Icon,
    Image,
}
impl ItemMediaVariant {
    fn wire(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Icon => "icon",
            Self::Image => "image",
        }
    }
}
/// Anchor placeholders retain anchor styling without acquiring native link actions.
#[derive(Clone, Copy, Debug, Default)]
pub enum ItemRender<'a> {
    #[default]
    Div,
    Anchor {
        href: Option<&'a str>,
    },
}
#[derive(Clone, Copy, Default)]
pub struct ItemProps<'a> {
    pub size: ItemSize,
    pub size_source: Option<&'a StateCell<ItemSize>>,
    pub variant: ItemVariant,
    pub variant_source: Option<&'a StateCell<ItemVariant>>,
    pub render: ItemRender<'a>,
    pub tab_stop: Option<bool>,
    pub accessible_name: Option<&'a str>,
}
#[derive(Clone, Copy, Default)]
pub struct ItemMediaProps<'a> {
    pub variant: ItemMediaVariant,
    pub variant_source: Option<&'a StateCell<ItemMediaVariant>>,
}
pub type ItemNavigateHandler = Rc<dyn Fn(&str, &mut EventCtx<Activated>) -> anyhow::Result<()>>;
#[derive(Clone, Default)]
pub struct ItemEvents {
    pub on_navigate: Option<ItemNavigateHandler>,
}

fn bind_direction(
    ctx: &BuildContext,
    root: &mut DynChildren,
    part: &Part,
    direction: &LayoutDirectionReading,
) -> gfx_ui::errors::Result<()> {
    direction.prepare(ctx)?;
    // The source applies its writing direction to each box. Taffy resolves the
    // flex row and the cross-axis alignment while the native tree keeps source order.
    root.layout_direction(&direction.flow(&part.bindings));
    Ok(())
}

macro_rules! part {
    ($name:ident,$kind:ident $(,$prose:ident)?) => {
        #[component(hierarchy:root,initialize:initialize,prepare:prepare)]
        pub struct $name {
            #[child]
            #[view_transform]
            pub root: DynChildren,
            #[default(None)]
            part: Option<Part>,
            #[default(None)]
            data: Option<Provider>,
            #[default(None)]
            direction: Option<LayoutDirectionReading>,
            $(
                #[default(None)]
                $prose: Option<ProseScope>,
            )?
        }
        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::$kind)?);
                self.data = Some(Provider::new(ctx, self.root.as_ref())?);
                self.direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
                $(
                    self.$prose = Some(ProseScope::direct_links(ctx, self.root.as_mut())?);
                )?
                Ok(())
            }
            fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.direction.as_ref().unwrap().prepare(ctx)?;
                self.part.as_ref().unwrap().prepare(ctx)
            }
            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
            ) -> gfx_ui::errors::Result<()> {
                let part = self.part.as_ref().unwrap();
                part.validate(ctx)?;
                ctx.validate_owner(self.id())?;
                self.data.as_ref().unwrap().bind(
                    ctx,
                    &State::new(Attributes::default().with("slot", Kind::$kind.slot())),
                )?;
                part.bindings.clear();
                bind_direction(ctx, &mut self.root, part, self.direction.as_ref().unwrap())?;
                skin::plain(ctx, &mut self.root, part, theme)
            }
        }
    };
}
part!(ItemGroup, Group);
part!(ItemContent, Content);
part!(ItemTitle, Title);
part!(ItemDescription, Description, prose);
impl ItemDescription {
    /// Source direct-child anchor rules for a shared native inline formatter or direct TextLink.
    pub fn prose_context(&self) -> ProseContext {
        self.prose.as_ref().unwrap().context()
    }
}
part!(ItemActions, Actions);
part!(ItemHeader, Header);
part!(ItemFooter, Footer);
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct Item {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    data: Option<Provider>,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
    #[default(Control::default())]
    control: Control,
    #[default(WidgetEventBindings::default())]
    event_bindings: WidgetEventBindings,
    #[default(None)]
    paint: Option<paint::Paint>,
}
impl Item {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Item)?);
        self.data = Some(Provider::new(ctx, self.root.as_ref())?);
        self.direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        self.paint = Some(paint::Paint::new(ctx, self.root.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)?;
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ItemProps<'_>,
        events: ItemEvents,
    ) -> gfx_ui::errors::Result<()> {
        let href = match props.render {
            ItemRender::Div => None,
            ItemRender::Anchor { href } => href,
        };
        if href.is_some() != events.on_navigate.is_some() {
            return Err(anyhow::anyhow!(
                "Item links require a destination and host navigation handler together"
            )
            .into());
        }
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        ctx.validate_owner(self.id())?;
        part.bindings.clear();
        bind_direction(ctx, &mut self.root, part, self.direction.as_ref().unwrap())?;
        let size = props
            .size_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.size));
        let variant = props
            .variant_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.variant));
        let source = size.clone();
        let variant_data = variant.clone();
        let attrs =
            part.bindings
                .value([size.dependency(), variant_data.dependency()], move || {
                    Attributes::default()
                        .with("slot", "item")
                        .with("size", source.get_val().wire())
                        .with("variant", variant_data.get_val().wire())
                });
        self.data.as_ref().unwrap().bind(ctx, attrs.as_state())?;
        skin::item(ctx, self, theme, size, variant, props, events)
    }
}
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct ItemMedia {
    #[child]
    #[view_transform]
    pub root: DynChildren,
    #[default(None)]
    part: Option<Part>,
    #[default(StateCell::new(ItemMediaVariant::Default))]
    variant: StateCell<ItemMediaVariant>,
    #[default(false)]
    clip_image: bool,
    #[default(None)]
    data: Option<Provider>,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
}
impl ItemMedia {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Media)?);
        self.data = Some(Provider::new(ctx, self.root.as_ref())?);
        self.direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let clip = self.variant.get_val() == ItemMediaVariant::Image;
        if self.clip_image != clip {
            self.root.clip_children(clip);
            self.clip_image = clip;
        }
        self.direction.as_ref().unwrap().prepare(ctx)?;
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ItemMediaProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        ctx.validate_owner(self.id())?;
        part.bindings.clear();
        bind_direction(ctx, &mut self.root, part, self.direction.as_ref().unwrap())?;
        let variant = props
            .variant_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.variant));
        let v = variant.clone();
        let attrs = part.bindings.value([variant.dependency()], move || {
            Attributes::default()
                .with("slot", "item-media")
                .with("variant", v.get_val().wire())
        });
        self.data.as_ref().unwrap().bind(ctx, attrs.as_state())?;
        part.bind_scope_source(&variant);
        self.variant = variant.clone();
        self.clip_image = variant.get_val() == ItemMediaVariant::Image;
        skin::media(&mut self.root, part, theme, variant);
        Ok(())
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct ItemSeparator {
    #[child]
    pub root: Separator,
    #[default(None)]
    owner: Option<Owner>,
    #[default(None)]
    data: Option<Provider>,
}
impl ItemSeparator {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "ItemSeparator")?);
        self.data = Some(Provider::new(ctx, self.root.as_ref())?);
        Ok(())
    }
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        orientation: Orientation,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        ctx.validate_owner(self.id())?;
        self.data.as_ref().unwrap().bind(
            ctx,
            &State::new(Attributes::default().with("slot", "item-separator")),
        )?;
        self.root.configure(theme, orientation);
        use gfx_ui::prelude::*;
        self.root.margin_top(px(8.)).margin_bottom(px(8.));
        Ok(())
    }
}
