//! Actual separator/list-item and ellipsis roots. Custom separators never retain a default icon.
use crate::layout_direction::{LayoutDirection, LayoutDirectionReading, use_rtl_variant};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{Rect, Svg, SvgDocument},
    layout::StyleExt,
    macros::component,
    prelude::*,
};
fn chevron_document(transform: &str) -> gfx_ui::errors::Result<SvgDocument> {
    SvgDocument::parse(
        &format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path transform="{transform}" d="m9 18 6-6-6-6"/></svg>"#
        ),
        gfx_ui::Color::BLACK,
    )
}

struct DirectionalChevron<W> {
    direction: LayoutDirectionReading,
    documents: [SvgDocument; 2],
    apply: fn(&mut W, SvgDocument),
    rtl: bool,
}
const MORE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/></svg>"#;
#[component(hierarchy:root {content}, prepare:prepare)]
pub struct BreadcrumbSeparator<W: Widget + StyleExt + 'static = Svg> {
    #[child]
    pub root: Rect,
    #[child]
    pub content: W,
    #[default(None)]
    chevron: Option<DirectionalChevron<W>>,
}
impl<W: Widget + StyleExt + 'static> BreadcrumbSeparator<W> {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if let Some(chevron) = &mut self.chevron {
            chevron.direction.prepare(ctx)?;
            let rtl = chevron.direction.source().get_val() == Some(LayoutDirection::Rtl);
            if rtl != chevron.rtl {
                chevron.rtl = rtl;
                (chevron.apply)(
                    self.content.as_mut(),
                    chevron.documents[usize::from(rtl)].clone(),
                );
            }
        }
        Ok(())
    }

    pub fn configure_custom(&mut self) {
        self.chevron = None;
        self.root
            .flex_direction(flex_row())
            .align_items(align_center())
            .exclude_from_semantics();
    }
}
impl BreadcrumbSeparator<Svg> {
    pub fn configure(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let direction = use_rtl_variant(ctx, self.content.as_ref())?;
        // Rotate around the source viewBox center. Matching direction changes reuse the
        // validated document and keep the viewport, hit geometry and currentColor source.
        let documents = [
            chevron_document("rotate(0 12 12)")?,
            chevron_document("rotate(180 12 12)")?,
        ];
        let rtl = direction.source().get_val() == Some(LayoutDirection::Rtl);
        self.content.inherit_current_color(ctx)?;
        self.configure_custom();
        self.content
            .width(px(14.0))
            .height(px(14.0))
            .flex_shrink(0.0)
            .document(documents[usize::from(rtl)].clone());
        self.chevron = Some(DirectionalChevron {
            direction,
            documents,
            apply: |icon, document| {
                icon.document(document);
            },
            rtl,
        });
        Ok(())
    }
}
#[component(hierarchy:root {icon})]
pub struct BreadcrumbEllipsis {
    #[child]
    pub root: Rect,
    #[child]
    pub icon: Svg,
}
impl BreadcrumbEllipsis {
    pub fn configure(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let document = SvgDocument::parse(MORE, gfx_ui::Color::BLACK)?;
        self.icon.inherit_current_color(ctx)?;
        self.root
            .width(px(20.0))
            .height(px(20.0))
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center())
            .accessible_name("More")
            .exclude_from_semantics();
        self.icon
            .width(px(16.0))
            .height(px(16.0))
            .flex_shrink(0.0)
            .document(document);
        Ok(())
    }
}
