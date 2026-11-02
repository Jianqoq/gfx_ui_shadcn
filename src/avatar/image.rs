//! Loaded image nodes are real clipped image surfaces; the controller survives source changes.
use super::{
    AvatarContext, AvatarImageEvents, AvatarImageProps, AvatarImageState, ImageLoadingStatus, media,
};
use crate::{bindings::Bindings, native_alias::native_alias};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynSlot, Rect},
    ids::ElementId,
    layout::StyleExt,
    lib::{peniko::kurbo::Affine, taffy::Position},
    macros::{WidgetTrace, component},
    prelude::*,
    props::BorderRadius,
    scene::scene_ctx::SceneCtx,
    semantics::SemanticRole,
    var::{State, StateCell},
};
#[derive(Clone, Default, PartialEq)]
struct Attributes {
    alt: Option<String>,
    automation_id: Option<String>,
}
#[derive(WidgetTrace)]
pub struct AvatarImage {
    #[widget_trace]
    pub inner: Box<DynSlot>,
    media: media::Image,
    shown: bool,
    attributes: State<Attributes>,
    image_id: StateCell<Option<ElementId>>,
}
fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<AvatarImage>> {
    let mut inner = DynSlot::build(ctx)?;
    inner.width(pct(100.0)).height(pct(100.0));
    let media = media::Image::new(ctx, inner.as_ref())?;
    Ok(Box::new(AvatarImage {
        inner,
        media,
        shown: false,
        attributes: State::new(Attributes::default()),
        image_id: StateCell::new(None),
    }))
}
fn before(
    v: &mut AvatarImage,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    v.media.prepare(ctx)?;
    let show = v.media.status() == ImageLoadingStatus::Loaded;
    if v.shown != show {
        v.shown = show;
        if show {
            let media = v.media.clone();
            let attributes = v.attributes.clone();
            let image_id = v.image_id.clone();
            v.inner
                .handle()
                .set_with::<ImageSurface, _>(move |surface, ctx| {
                    surface.configure(ctx, &media, &attributes)?;
                    image_id.set(Some(surface.id()));
                    let id = image_id.clone();
                    let actual = surface.id();
                    ctx.on_unmount(actual, move |_| {
                        if id.get_val() == Some(actual) {
                            id.set(None);
                        }
                        Ok(())
                    })?;
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
        } else {
            v.inner.handle().clear().map_err(anyhow::Error::from)?;
            v.image_id.set(None);
        }
    }
    v.inner.visible(show);
    v.inner.before_compute_layout(ctx, visible)
}
fn hit(
    v: &AvatarImage,
    r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    c: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    v.inner.hit_test(r, p, c)
}
native_alias!([] AvatarImage=>DynSlot,build:build,before:before,hit:hit);
impl AvatarImage {
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        context: &AvatarContext,
        state: &AvatarImageState,
        props: AvatarImageProps<'_>,
        events: AvatarImageEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.media.configure(ctx, context, state, events)?;
        self.attributes.set_if_changed(Attributes {
            alt: props.alt.map(str::to_owned),
            automation_id: props.automation_id.map(str::to_owned),
        });
        Ok(())
    }
    pub fn image_id(&self) -> Option<ElementId> {
        self.image_id.get_val()
    }
    pub fn loading_status(&self) -> ImageLoadingStatus {
        self.media.status()
    }
}
#[component(hierarchy:root {picture})]
struct Surface {
    #[child]
    #[clip]
    root: Rect,
    #[child]
    #[view_transform]
    picture: Rect,
}
#[derive(WidgetTrace)]
struct ImageSurface {
    #[widget_trace]
    inner: Box<Surface>,
    attributes: State<Attributes>,
    seen: Option<u64>,
    bindings: Bindings,
    frame: StateCell<(f32, f32)>,
}
fn surface_build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<ImageSurface>> {
    let inner = Surface::build(ctx)?;
    let bindings = Bindings::default();
    bindings.attach(ctx, inner.id())?;
    Ok(Box::new(ImageSurface {
        inner,
        attributes: State::new(Attributes::default()),
        seen: None,
        bindings,
        frame: StateCell::new((0.0, 0.0)),
    }))
}
fn surface_before(
    v: &mut ImageSurface,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    v.apply_attributes();
    v.inner.before_compute_layout(ctx, visible)
}
fn surface_after(v: &mut ImageSurface, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    let s = ctx.tree.layout(v.id())?.size;
    v.frame.set_if_changed((s.width, s.height));
    Ok(false)
}
fn surface_hit(
    v: &ImageSurface,
    r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    c: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    v.inner.hit_test(r, p, c)
}
native_alias!([] ImageSurface=>Surface,build:surface_build,before:surface_before,hit:surface_hit,after:surface_after);
impl ImageSurface {
    // React props update the existing image element; source or theme rebinds must not
    // strand the old accessible name or recreate its decoded image surface.
    fn apply_attributes(&mut self) {
        let revision = self.attributes.revision();
        if self.seen == Some(revision) {
            return;
        }
        self.seen = Some(revision);
        let attributes = self.attributes.get_ref();
        let semantics = self.inner.root.semantics_handle();
        semantics.set_excluded(attributes.alt.as_deref() == Some(""));
        semantics.set_role(SemanticRole::Image);
        if let Some(alt) = attributes.alt.as_deref() {
            semantics.set_name(alt);
        } else {
            semantics.clear_name();
        }
        if let Some(id) = attributes.automation_id.as_deref() {
            semantics.set_automation_id(id);
        } else {
            semantics.clear_automation_id();
        }
    }
    fn configure(
        &mut self,
        _ctx: &mut BuildContext,
        media: &media::Image,
        attributes: &State<Attributes>,
    ) -> gfx_ui::errors::Result<()> {
        self.attributes = attributes.clone();
        self.apply_attributes();
        self.inner
            .root
            .width(pct(100.0))
            .height(pct(100.0))
            .border_radius(BorderRadius::all(9999.0));
        let d = media.dimensions();
        let a = d.clone();
        self.inner
            .picture
            .width(&self.bindings.cell([a.dependency()], move || {
                gfx_ui::lib::taffy::Dimension::length(a.get_val().0 as f32)
            }));
        let a = d.clone();
        self.inner
            .picture
            .height(&self.bindings.cell([a.dependency()], move || {
                gfx_ui::lib::taffy::Dimension::length(a.get_val().1 as f32)
            }))
            .position(Position::Absolute)
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .color(&media.brush())
            .exclude_from_semantics();
        let frame = self.frame.clone();
        self.inner.picture.translate(&self.bindings.cell(
            [d.dependency(), frame.dependency()],
            move || {
                let (w, h) = frame.get_val();
                let (iw, ih) = d.get_val();
                cover((iw, ih), (w, h))
            },
        ));
        Ok(())
    }
}
pub(super) fn cover((iw, ih): (u32, u32), (w, h): (f32, f32)) -> Affine {
    let scale = (w as f64 / iw as f64).max(h as f64 / ih as f64);
    Affine::translate((
        (w as f64 - iw as f64 * scale) * 0.5,
        (h as f64 - ih as f64 * scale) * 0.5,
    )) * Affine::scale(scale)
}
