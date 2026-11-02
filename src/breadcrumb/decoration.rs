//! Actual separator/list-item and ellipsis roots. Custom separators never retain a default icon.
use crate::{bindings::Bindings, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{Rect, Svg, SvgDocument},
    layout::StyleExt,
    macros::component,
    prelude::*,
    var::StateCell,
};
const CHEVRON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#;
const MORE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/></svg>"#;
#[component(hierarchy:root {content}, initialize:initialize)]
pub struct BreadcrumbSeparator<W: Widget + StyleExt + 'static = Svg> {
    #[child]
    pub root: Rect,
    #[child]
    pub content: W,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: Widget + StyleExt + 'static> BreadcrumbSeparator<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure_custom(&mut self) {
        self.bindings.clear();
        self.root
            .flex_direction(flex_row())
            .align_items(align_center())
            .exclude_from_semantics();
    }
}
impl BreadcrumbSeparator<Svg> {
    pub fn configure(&mut self, theme: &Theme) -> gfx_ui::errors::Result<()> {
        let document = SvgDocument::parse(CHEVRON, theme.tokens.get_val().muted_foreground)?;
        self.configure_custom();
        let tokens = theme.tokens.clone();
        let color = self.bindings.cell([tokens.dependency()], move || {
            tokens.get_val().muted_foreground
        });
        self.content.current_color(color.as_state());
        self.content
            .width(px(14.0))
            .height(px(14.0))
            .flex_shrink(0.0)
            .document(document);
        Ok(())
    }
}
#[component(hierarchy:root {icon}, initialize:initialize)]
pub struct BreadcrumbEllipsis {
    #[child]
    pub root: Rect,
    #[child]
    pub icon: Svg,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl BreadcrumbEllipsis {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(&mut self, theme: &Theme) -> gfx_ui::errors::Result<()> {
        let document = SvgDocument::parse(MORE, theme.tokens.get_val().muted_foreground)?;
        self.bindings.clear();
        self.root
            .width(px(20.0))
            .height(px(20.0))
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center())
            .accessible_name("More")
            .exclude_from_semantics();
        let tokens = theme.tokens.clone();
        let color: StateCell<gfx_ui::Color> = self
            .bindings
            .cell([tokens.dependency()], move || {
                tokens.get_val().muted_foreground
            })
            .as_state()
            .clone();
        self.icon
            .width(px(16.0))
            .height(px(16.0))
            .flex_shrink(0.0)
            .document(document)
            .current_color(&color);
        Ok(())
    }
}
