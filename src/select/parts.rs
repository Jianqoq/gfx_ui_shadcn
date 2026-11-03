//! Group labels and separators retain real native structure and caller-owned children.
use crate::{
    bindings::Bindings,
    owner::Owner,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text},
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::{SemanticRole, SemanticsHandle},
};
use std::rc::Rc;
#[derive(Clone)]
pub struct SelectGroupContext {
    owner: Rc<Owner>,
    semantics: SemanticsHandle,
}
#[component(hierarchy:root,initialize:initialize)]
pub struct SelectGroup {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    context: Option<SelectGroupContext>,
}
impl SelectGroup {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.context = Some(SelectGroupContext {
            owner: Rc::new(Owner::new(ctx, self.root.as_ref(), "Select Group")?),
            semantics: self.root.semantics_handle(),
        });
        self.root
            .semantic_role(SemanticRole::Group)
            .flex_direction(flex_column())
            .gap(px(0.))
            .pad_left(px(4.))
            .pad_right(px(4.))
            .pad_top(px(4.))
            .pad_bottom(px(4.));
        Ok(())
    }
    pub fn context(&self) -> SelectGroupContext {
        self.context.as_ref().unwrap().clone()
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct SelectLabel {
    #[child]
    pub root: Text,
    #[default(None)]
    owner: Option<Owner>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl SelectLabel {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Select Label")?);
        self.bindings.attach(ctx, self.id())?;
        Ok(())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        group: &SelectGroupContext,
        label: &str,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        group.owner.validate(ctx)?;
        self.bindings.clear();
        self.root
            .semantic_role(SemanticRole::Label)
            .text(label.to_owned())
            .accessible_name(label)
            .family(FONT_FAMILY)
            .font_size(12.)
            .line_height(16.)
            .pad_left(px(6.))
            .pad_right(px(6.))
            .pad_top(px(4.))
            .pad_bottom(px(4.));
        let style = theme.style.clone();
        let y = self.bindings.cell([style.dependency()], move || {
            gfx_ui::lib::taffy::LengthPercentage::length(
                if style.get_val() == crate::style::Style::Nova {
                    4.0
                } else {
                    6.0
                },
            )
        });
        let style = theme.style.clone();
        let x = self.bindings.cell([style.dependency()], move || {
            gfx_ui::lib::taffy::LengthPercentage::length(
                if style.get_val() == crate::style::Style::Nova {
                    6.0
                } else {
                    8.0
                },
            )
        });
        self.root
            .pad_top(&y)
            .pad_bottom(&y)
            .pad_left(&x)
            .pad_right(&x);
        let t = theme.tokens.clone();
        self.root
            .color(self.bindings.value([t.dependency()], move || {
                Brush::Solid(t.get_val().muted_foreground)
            }));
        group.semantics.set_labelled_by(vec![self.id()]);
        Ok(())
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct SelectSeparator {
    #[child]
    pub root: Rect,
    #[default(None)]
    owner: Option<Owner>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl SelectSeparator {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Select Separator")?);
        self.bindings.attach(ctx, self.id())?;
        Ok(())
    }
    pub fn configure(&mut self, ctx: &BuildContext, theme: &Theme) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        self.bindings.clear();
        self.root
            .semantic_role(SemanticRole::Separator)
            .height(px(1.))
            .flex_shrink(0.)
            .margin_top(px(4.))
            .margin_bottom(px(4.))
            .margin_left(px(-4.))
            .margin_right(px(-4.));
        let t = theme.tokens.clone();
        self.root.color(
            self.bindings
                .value([t.dependency()], move || Brush::Solid(t.get_val().border)),
        );
        Ok(())
    }
}
