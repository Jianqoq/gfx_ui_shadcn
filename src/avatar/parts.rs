use super::{
    AvatarContext, AvatarProps,
    children::{AvatarChildrenHandle, Layers},
    context,
    outline::Outline,
    skin,
    structure::{Kind, Part},
};
use crate::theme::{Mode, Theme, Tokens};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, Svg},
    layout::StyleExt,
    lib::taffy,
    macros::component,
};
use std::rc::Rc;
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct Avatar {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    context: Option<Rc<context::Root>>,
    #[default(Layers::default())]
    layers: Layers,
    #[default(gfx_ui::var::StateCell::new(Tokens::neutral(Mode::Light)))]
    tokens: gfx_ui::var::StateCell<Tokens>,
}
impl Avatar {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Avatar)?);
        self.context = Some(context::root(ctx, self.root.as_ref())?);
        self.root.foreground_children(&self.layers.foreground);
        let layers = self.layers.clone();
        let watch = self
            .root
            .child_order_snapshot()
            .watch(move |order| layers.commit(order));
        self.part
            .as_ref()
            .unwrap()
            .bindings
            .on_retire(move || drop(watch));
        let tokens = self.tokens.clone();
        let (id, _) = self
            .root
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
            host: self.root.handle(),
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
        let layers = self.layers.clone();
        let watch = self
            .root
            .child_order_snapshot()
            .watch(move |order| layers.commit(order));
        part.bindings.on_retire(move || drop(watch));
        let source = props
            .size_source
            .cloned()
            .unwrap_or_else(|| gfx_ui::var::StateCell::new(props.size));
        part.bind_scope_source(&source);
        skin::install(ctx, &mut self.root, part, &self.tokens)?;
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
                self.part.as_ref().unwrap().prepare(ctx)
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
plain!(AvatarGroup, Group);
plain!(AvatarGroupCount, Count);
/// Native SVG content helper for the source's direct-child SVG selectors; not a registry export.
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct AvatarIcon {
    #[child]
    pub root: Svg,
    #[default(None)]
    part: Option<Part>,
}
impl AvatarIcon {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Icon)?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(&mut self, ctx: &mut BuildContext, svg: &str) -> gfx_ui::errors::Result<()> {
        let p = self.part.as_ref().unwrap();
        p.validate(ctx)?;
        self.root.data(svg)?;
        p.bindings.clear();
        self.root.inherit_current_color(ctx)?;
        // SVG's default shape-rendering preserves fractional stroke geometry. Whole-pixel
        // glyph hinting changes a 2.5px source stroke into an asymmetric 3px cross.
        self.root.pixel_snap(false);
        let f = p.facts();
        let a = f.clone();
        let size = p.bindings.cell([a.dependency()], move || {
            taffy::Dimension::length(a.get_val().icon_size)
        });
        self.root.width(&size).height(&size).flex_shrink(0.0);
        self.root.visible(
            &p.bindings
                .cell([f.dependency()], move || !f.get_val().hide_icon),
        );
        Ok(())
    }
}
