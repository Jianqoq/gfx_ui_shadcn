use super::{
    AvatarContext, AvatarProps,
    children::{AvatarChildrenHandle, Layers},
    context,
    group_spacing::GroupSpacing,
    outline::Outline,
    skin,
    structure::{Kind, Part},
};
use crate::theme::{Mode, Theme, Tokens};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynChildren, Svg},
    layout::StyleExt,
    macros::component,
};
use std::rc::Rc;

/// A widget with a DynChildren host on its own native element.
pub trait AvatarContainer: Widget + gfx_ui::layout::StyleExt + WidgetTraceNode + 'static {
    fn avatar_children(&self) -> &DynChildren;
    fn avatar_children_mut(&mut self) -> &mut DynChildren;
}

impl AvatarContainer for DynChildren {
    fn avatar_children(&self) -> &DynChildren {
        self
    }

    fn avatar_children_mut(&mut self) -> &mut DynChildren {
        self
    }
}

pub(super) fn validate_container(
    ctx: &BuildContext<'_>,
    root: &mut impl AvatarContainer,
) -> gfx_ui::errors::Result<()> {
    let owner = root.id();
    let read_id = root.avatar_children().id();
    ctx.validate_widget_owner(root.avatar_children())?;
    let host = root.avatar_children_mut();
    ctx.validate_widget_owner(host)?;
    if read_id != owner || host.id() != owner {
        return Err(anyhow::anyhow!("Avatar requires its child host on the authored root").into());
    }
    Ok(())
}

pub type Avatar = AvatarRender<DynChildren>;

/// Applies the Avatar recipe and media context to the caller's native root.
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct AvatarRender<W: AvatarContainer> {
    #[child]
    pub root: W,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    context: Option<Rc<context::Root>>,
    #[default(Layers::default())]
    layers: Layers,
    #[default(gfx_ui::var::StateCell::new(Tokens::neutral(Mode::Light)))]
    tokens: gfx_ui::var::StateCell<Tokens>,
}
impl<W: AvatarContainer> AvatarRender<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        validate_container(ctx, self.root.as_mut())?;
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Avatar)?);
        self.context = Some(context::root(ctx, self.root.as_ref())?);
        let host = self.root.avatar_children_mut();
        host.foreground_children(&self.layers.foreground);
        let layers = self.layers.clone();
        let watch = host
            .child_order_snapshot()
            .watch(move |order| layers.commit(order));
        self.part
            .as_ref()
            .unwrap()
            .bindings
            .on_retire(move || drop(watch));
        let tokens = self.tokens.clone();
        let (id, _) = host
            .handle()
            .push_with::<Outline, _>(move |v, ctx| v.configure(ctx, &tokens))
            .map_err(anyhow::Error::from)?;
        *self.layers.outline.borrow_mut() = Some(id);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub fn context(&self) -> AvatarContext {
        AvatarContext(Rc::downgrade(self.context.as_ref().unwrap()))
    }
    pub fn handle(&self) -> AvatarChildrenHandle {
        AvatarChildrenHandle {
            host: self.root.avatar_children().handle(),
            layers: self.layers.clone(),
        }
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: AvatarProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        // Membership ownership is independent of a replaceable theme/source binding scope.
        part.bindings.clear();
        let host = self.root.avatar_children_mut();
        let layers = self.layers.clone();
        let watch = host
            .child_order_snapshot()
            .watch(move |order| layers.commit(order));
        part.bindings.on_retire(move || drop(watch));
        let source = props
            .size_source
            .cloned()
            .unwrap_or_else(|| gfx_ui::var::StateCell::new(props.size));
        part.bind_scope_source(&source);
        skin::install(ctx, host, part, &self.tokens)?;
        let tokens = self.tokens.clone();
        part.bindings.watch(&theme.tokens, move |value| {
            tokens.set_if_changed(value);
        });
        Ok(())
    }
}
macro_rules! plain {
    ($name:ident,$kind:ident) => {
        #[component(hierarchy:root,initialize:initialize,prepare:prepare)]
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
                let part = self.part.as_ref().unwrap();
                part.prepare(ctx)?;
                skin::prepare_svg(ctx, self.root.id(), part)
            }
            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
            ) -> gfx_ui::errors::Result<()> {
                let part = self.part.as_ref().unwrap();
                part.validate(ctx)?;
                part.bindings.clear();
                skin::install(ctx, &mut self.root, part, &theme.tokens)
            }
        }
    };
}
plain!(AvatarBadge, Badge);
plain!(AvatarGroupCount, Count);

#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct AvatarGroup {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    spacing: Option<GroupSpacing>,
}

impl AvatarGroup {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Group)?);
        self.spacing = Some(GroupSpacing::new(ctx, self.root.as_ref())?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)?;
        self.spacing
            .as_ref()
            .unwrap()
            .prepare(ctx, self.root.as_ref())
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        part.bindings.clear();
        skin::install(ctx, &mut self.root, part, &theme.tokens)?;
        let source = self.spacing.as_ref().unwrap().configure();
        self.root
            .layout_direction(&part.bindings.cell([source.dependency()], move || {
                source.get_val().unwrap_or_default()
            }));
        Ok(())
    }
}

/// Native SVG content helper for the source's direct-child SVG selectors; not a registry export.
#[component(hierarchy:root)]
pub struct AvatarIcon {
    #[child]
    pub root: Svg,
}
impl AvatarIcon {
    pub fn configure(&mut self, ctx: &mut BuildContext, svg: &str) -> gfx_ui::errors::Result<()> {
        ctx.validate_widget_owner(self.root.as_ref())?;
        self.root.data(svg)?;
        self.root.inherit_current_color(ctx)?;
        // SVG's default shape-rendering preserves fractional stroke geometry. Whole-pixel
        // glyph hinting changes a 2.5px source stroke into an asymmetric 3px cross.
        self.root.pixel_snap(false);
        Ok(())
    }
}
