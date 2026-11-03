//! Native equivalents of descendant SVG/img styling. Helpers add no layout wrapper to an SVG
//! and retain a real image paint with centered object-cover, rather than using an avatar skin.
use super::context::{Kind, Part};
use crate::native_alias::native_alias;
use gfx_ui::{
    self, Brush, Color,
    build::{BuildContext, Widget},
    elements::{Rect, Svg, SvgDocument},
    layout::StyleExt,
    lib::{peniko::kurbo::Affine, taffy},
    macros::{WidgetTrace, component},
    prelude::*,
    semantics::SemanticRole,
    utils::brush::ImageBrush,
    var::StateCell,
};
#[derive(Clone, Copy, Default)]
pub struct ItemIconProps {
    /// Explicit size corresponds to an authored size-* class and wins over the scoped default.
    pub size: Option<f32>,
}
#[derive(WidgetTrace)]
pub struct ItemIcon {
    #[widget_trace]
    inner: Box<Svg>,
    part: Part,
}
fn icon_build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<ItemIcon>> {
    let inner = Svg::build(ctx)?;
    let part = Part::new(ctx, inner.as_ref(), Kind::Icon)?;
    Ok(Box::new(ItemIcon { inner, part }))
}
fn icon_before(
    v: &mut ItemIcon,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    v.part.prepare(ctx)?;
    v.inner.before_compute_layout(ctx, visible)
}
fn icon_hit(
    _: &ItemIcon,
    _: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    _: (f32, f32),
    _: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    Ok(false)
}
native_alias!([] ItemIcon=>Svg,build:icon_build,before:icon_before,hit:icon_hit);
impl ItemIcon {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        svg: &str,
        props: ItemIconProps,
    ) -> gfx_ui::errors::Result<()> {
        self.part.validate(ctx)?;
        ctx.validate_owner(self.id())?;
        if props.size.is_some_and(|s| !s.is_finite() || s < 0.) {
            return Err(anyhow::anyhow!("Item icon size must be finite and nonnegative").into());
        }
        let document = SvgDocument::parse(svg, Color::BLACK)?;
        self.part.bindings.clear();
        self.inner.document(document).inherit_current_color(ctx)?;
        let facts = self.part.facts();
        let size = self.part.bindings.cell([facts.dependency()], move || {
            taffy::Dimension::length(props.size.unwrap_or(if facts.get_val().icon_sized {
                16.
            } else {
                24.
            }))
        });
        self.inner.width(&size).height(&size);
        Ok(())
    }
}
#[component(hierarchy:root {picture},initialize:initialize,prepare:prepare)]
pub struct ItemImage {
    #[child]
    #[clip]
    pub root: Rect,
    #[child]
    #[view_transform]
    picture: Rect,
    #[default(StateCell::new((0.,0.)))]
    frame: StateCell<(f32, f32)>,
    #[default(None)]
    part: Option<Part>,
}
impl ItemImage {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Image)?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)
    }
    /// Source/decode/error/fallback policy belongs to the host image resource. This ready-image
    /// helper shares decoded pixels and performs no decoding on resize or paint.
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        image: &ImageBrush,
        alt: Option<&str>,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        ctx.validate_owner(self.id())?;
        let (iw, ih) = image.dimensions()?;
        self.root.drop_events(ctx)?;
        let b = &part.bindings;
        b.clear();
        let facts = part.facts();
        let f = facts.clone();
        self.root
            .width(&b.cell([f.dependency()], move || {
                if f.get_val().image_sized {
                    taffy::Dimension::percent(1.)
                } else {
                    taffy::Dimension::length(iw as f32)
                }
            }))
            .height(&b.cell([facts.dependency()], {
                let facts = facts.clone();
                move || {
                    if facts.get_val().image_sized {
                        taffy::Dimension::percent(1.)
                    } else {
                        taffy::Dimension::auto()
                    }
                }
            }))
            .max_width(pct(100.))
            // Natural replaced-image dimensions keep their ratio. Image Media explicitly
            // owns both axes through size-full and crops the ready image with object-cover.
            .aspect_ratio(&b.cell([facts.dependency()], {
                let facts = facts.clone();
                move || (!facts.get_val().image_sized).then_some(iw as f32 / ih as f32)
            }))
            .semantic_role(SemanticRole::Image)
            .accessible_name(alt.unwrap_or(""));
        self.root.semantics_handle().set_excluded(alt == Some(""));
        self.picture
            .position(taffy::Position::Absolute)
            .inset_left(px(0.))
            .inset_top(px(0.))
            .width(px(iw as f32))
            .height(px(ih as f32))
            .color(Brush::Image(image.clone()))
            .exclude_from_semantics();
        let frame = self.frame.clone();
        self.picture
            .translate(&b.cell([frame.dependency(), facts.dependency()], move || {
                if facts.get_val().image_sized {
                    cover((iw, ih), frame.get_val())
                } else {
                    let (w, h) = frame.get_val();
                    Affine::scale_non_uniform(w as f64 / iw as f64, h as f64 / ih as f64)
                }
            }));
        let frame = self.frame.clone();
        let id = self.id();
        self.root.on_layout_update(ctx, move |event| {
            let ctx = event.build_context()?;
            let s = ctx.tree.layout(id)?.size;
            frame.set_if_changed((s.width, s.height));
            Ok(())
        });
        Ok(())
    }
}
fn cover((iw, ih): (u32, u32), (w, h): (f32, f32)) -> Affine {
    let scale = (w as f64 / iw as f64).max(h as f64 / ih as f64);
    Affine::translate((
        (w as f64 - iw as f64 * scale) * 0.5,
        (h as f64 - ih as f64 * scale) * 0.5,
    )) * Affine::scale(scale)
}
