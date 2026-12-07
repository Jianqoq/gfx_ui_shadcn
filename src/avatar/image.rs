//! Loaded image surfaces retain their native identity through authored Motion exits.
use super::{
    AvatarContext, AvatarImageEvents, AvatarImageProps, AvatarImageState, ImageLoadingStatus, media,
};
use crate::{bindings::Bindings, native_alias::native_alias, owner::on_native_retire};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::Rect,
    ids::ElementId,
    layout::StyleExt,
    lib::taffy::Position,
    macros::{WidgetTrace, component},
    motion::{AnimatePresence, MotionProps, PresenceChild},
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
    pub inner: Box<AnimatePresence<()>>,
    media: media::Image,
    requested: bool,
    attributes: State<Attributes>,
    motion: State<MotionProps>,
}
fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<AvatarImage>> {
    let mut inner = AnimatePresence::build(ctx)?;
    inner.width(pct(100.0)).height(pct(100.0));
    let media = media::Image::new(ctx, inner.as_ref())?;
    let motion = State::new(MotionProps::new().inherit(false));
    let retired = motion.clone();
    on_native_retire(ctx, inner.as_ref(), move || {
        retired.set(MotionProps::default())
    })?;
    Ok(Box::new(AvatarImage {
        inner,
        media,
        requested: false,
        attributes: State::new(Attributes::default()),
        motion,
    }))
}
fn before(
    v: &mut AvatarImage,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    v.media.prepare(ctx)?;
    let ready = v.media.status() == ImageLoadingStatus::Loaded;
    if v.requested != ready {
        if ready {
            let media = v.media.clone();
            let attributes = v.attributes.clone();
            let motion = v.motion.clone();
            v.inner.reconcile([(
                (),
                PresenceChild::new::<ImageSurface>(move |surface, ctx| {
                    surface.view.configure(&media, &attributes);
                    surface.bind_motion(ctx, &motion)?;
                    Ok(())
                }),
            )])?;
        } else {
            v.inner.reconcile([])?;
        }
        v.requested = ready;
    }
    v.inner.visible(ready || v.image_id().is_some());
    let prepared = v.inner.before_compute_layout(ctx, visible)?;
    let shown = ready || v.image_id().is_some();
    v.inner.visible(shown);
    Ok(prepared && shown)
}
fn hit(
    v: &AvatarImage,
    r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    c: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    v.inner.hit_test(r, p, c)
}
native_alias!([] AvatarImage=>AnimatePresence<()>,build:build,before:before,hit:hit);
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
        self.inner.element(&())
    }
    pub fn loading_status(&self) -> ImageLoadingStatus {
        self.media.status()
    }
    /// Set the native image animation, including its initial, animate and exit targets.
    /// The visible or exiting surface consumes changes on its next native preparation.
    pub fn set_motion(
        &mut self,
        ctx: &BuildContext,
        props: MotionProps,
    ) -> anyhow::Result<&mut Self> {
        self.media.validate(ctx)?;
        self.motion.set_if_changed(props);
        Ok(self)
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
    fn configure(&mut self, media: &media::Image, attributes: &State<Attributes>) {
        self.attributes = attributes.clone();
        self.apply_attributes();
        self.inner
            .root
            .width(pct(100.0))
            .height(pct(100.0))
            .border_radius(BorderRadius::all(9999.0));
        let d = media.dimensions();
        let decoded = media.brush();
        let painted = State::new(decoded.get_ref().clone());
        let sampled = decoded.clone();
        let output = painted.clone();
        // Loading status changes immediately. The exiting surface keeps its last decoded
        // brush until it leaves the tree or another decoded image takes its place.
        let watch = decoded.watch(move || {
            let brush = sampled.get_ref().clone();
            if matches!(brush, Brush::Image(_)) {
                output.set_if_changed(brush);
            }
        });
        self.bindings.on_retire(move || drop(watch));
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
            .color(&painted)
            .exclude_from_semantics();
        let frame = self.frame.clone();
        self.inner.picture.translate(&self.bindings.cell(
            [d.dependency(), frame.dependency()],
            move || {
                let (w, h) = frame.get_val();
                let (iw, ih) = d.get_val();
                crate::image_cover::centered_cover((iw, ih), (w, h))
            },
        ));
    }
}
