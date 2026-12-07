//! Loaded image surfaces retain their native identity through authored Motion exits.
use super::{
    AvatarContext, AvatarImageEvents, AvatarImageProps, AvatarImageState, ImageLoadingStatus, media,
};
use crate::{bindings::Bindings, native_alias::native_alias, owner::on_native_retire};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynChildren, Rect},
    ids::ElementId,
    layout::StyleExt,
    macros::WidgetTrace,
    motion::{AnimatePresence, MotionProps, PresenceChild},
    prelude::*,
    props::BorderRadius,
    semantics::SemanticRole,
    var::State,
};
use std::{cell::RefCell, rc::Rc};

/// Exposes the image paint surface on the authored widget's own native element.
pub trait AvatarImageSurface: Widget + StyleExt + WidgetTraceNode + 'static {
    fn avatar_image_surface_mut(&mut self) -> &mut Rect;
}

impl AvatarImageSurface for Rect {
    fn avatar_image_surface_mut(&mut self) -> &mut Rect {
        self
    }
}

impl AvatarImageSurface for DynChildren {
    fn avatar_image_surface_mut(&mut self) -> &mut Rect {
        self.surface_mut()
    }
}

type SurfaceFactory<W> =
    Rc<dyn for<'a> Fn(&mut W, &mut BuildContext<'a>) -> gfx_ui::errors::Result<()>>;

pub type AvatarImage = AvatarImageRender<Rect>;

#[derive(Clone, Default, PartialEq)]
struct Attributes {
    alt: Option<String>,
    automation_id: Option<String>,
}
#[derive(WidgetTrace)]
pub struct AvatarImageRender<W: AvatarImageSurface> {
    #[widget_trace]
    pub inner: Box<AnimatePresence<()>>,
    media: media::Image,
    requested: bool,
    attributes: State<Attributes>,
    motion: State<MotionProps>,
    factory: Option<Rc<RefCell<Option<SurfaceFactory<W>>>>>,
}
fn build<W: AvatarImageSurface>(
    ctx: &mut BuildContext,
) -> gfx_ui::errors::Result<Box<AvatarImageRender<W>>> {
    let mut inner = AnimatePresence::build(ctx)?;
    inner.width(pct(100.0)).height(pct(100.0));
    let media = media::Image::new(ctx, inner.as_ref())?;
    let motion = State::new(MotionProps::new().inherit(false));
    let retired = motion.clone();
    on_native_retire(ctx, inner.as_ref(), move || {
        retired.set(MotionProps::default())
    })?;
    Ok(Box::new(AvatarImageRender {
        inner,
        media,
        requested: false,
        attributes: State::new(Attributes::default()),
        motion,
        factory: None,
    }))
}
fn before<W: AvatarImageSurface>(
    v: &mut AvatarImageRender<W>,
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
            let factory = v.factory.clone();
            v.inner.reconcile([(
                (),
                PresenceChild::new::<ImageSurface<W>>(move |surface, ctx| {
                    surface.view.configure(&media, &attributes);
                    if let Some(factory) = factory.as_ref().and_then(|cell| cell.borrow().clone()) {
                        factory(surface.view.inner.as_mut(), ctx)?;
                    }
                    surface.bind_motion(ctx, &motion)?;
                    Ok(())
                })
                .retain_exit_semantics(),
            )])?;
        } else {
            v.inner.reconcile([])?;
        }
        v.requested = ready;
    }
    v.inner.visible(ready || v.image_id().is_some());
    let prepared = match v.inner.before_compute_layout(ctx, visible) {
        Ok(prepared) => prepared,
        Err(error) => {
            // A rejected candidate leaves the previously committed key intact.
            v.requested = v.image_id().is_some();
            return Err(error);
        }
    };
    let shown = ready || v.image_id().is_some();
    v.inner.visible(shown);
    Ok(prepared && shown)
}
fn hit<W: AvatarImageSurface>(
    v: &AvatarImageRender<W>,
    r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    c: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    v.inner.hit_test(r, p, c)
}
native_alias!([<W: AvatarImageSurface>] AvatarImageRender<W> => AnimatePresence<()>, build:build, before:before, hit:hit);
impl<W: AvatarImageSurface> AvatarImageRender<W> {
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
    /// Configure the source and prepare a newly mounted image root.
    /// A loaded or reversing surface keeps its widget and existing bindings.
    pub fn configure_render(
        &mut self,
        ctx: &mut BuildContext,
        context: &AvatarContext,
        state: &AvatarImageState,
        props: AvatarImageProps<'_>,
        events: AvatarImageEvents,
        factory: impl for<'a> Fn(&mut W, &mut BuildContext<'a>) -> gfx_ui::errors::Result<()> + 'static,
    ) -> gfx_ui::errors::Result<()> {
        self.configure(ctx, context, state, props, events)?;
        let factory: SurfaceFactory<W> = Rc::new(factory);
        if let Some(current) = &self.factory {
            let retired = current.replace(Some(factory));
            drop(retired);
        } else {
            let current = Rc::new(RefCell::new(Some(factory)));
            let weak = Rc::downgrade(&current);
            on_native_retire(ctx, self.inner.as_ref(), move || {
                if let Some(current) = weak.upgrade() {
                    let retired = current.borrow_mut().take();
                    drop(retired);
                }
            })?;
            self.factory = Some(current);
        }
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
    /// Single-run tweens use CSS reversal timing by default. Use
    /// `MotionProps::css_reversal(false)` to request the full native duration on retargeting.
    pub fn set_motion(
        &mut self,
        ctx: &BuildContext,
        props: MotionProps,
    ) -> anyhow::Result<&mut Self> {
        self.media.validate(ctx)?;
        self.motion
            .set_if_changed(props.with_default_css_reversal());
        Ok(self)
    }
}
#[derive(WidgetTrace)]
struct ImageSurface<W: AvatarImageSurface> {
    #[widget_trace]
    inner: Box<W>,
    attributes: State<Attributes>,
    seen: Option<u64>,
    bindings: Bindings,
}
fn surface_build<W: AvatarImageSurface>(
    ctx: &mut BuildContext,
) -> gfx_ui::errors::Result<Box<ImageSurface<W>>> {
    let mut inner = W::build(ctx)?;
    let owner = inner.id();
    let surface = inner.avatar_image_surface_mut();
    ctx.validate_widget_owner(surface)?;
    if surface.id() != owner {
        return Err(anyhow::anyhow!(
            "Avatar image requires its paint surface on the authored root"
        )
        .into());
    }
    surface
        .image_content(true)
        .border_radius(BorderRadius::all(9999.0));
    inner
        .width(pct(100.0))
        .height(pct(100.0))
        .aspect_ratio(Some(1.0));
    inner.semantics_handle().set_role(SemanticRole::Image);
    let bindings = Bindings::default();
    bindings.attach(ctx, inner.id())?;
    Ok(Box::new(ImageSurface {
        inner,
        attributes: State::new(Attributes::default()),
        seen: None,
        bindings,
    }))
}
fn surface_before<W: AvatarImageSurface>(
    v: &mut ImageSurface<W>,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    v.apply_attributes();
    v.inner.before_compute_layout(ctx, visible)
}
fn surface_hit<W: AvatarImageSurface>(
    v: &ImageSurface<W>,
    r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    c: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    v.inner.hit_test(r, p, c)
}
native_alias!([<W: AvatarImageSurface>] ImageSurface<W> => W, build:surface_build, before:surface_before, hit:surface_hit);
impl<W: AvatarImageSurface> ImageSurface<W> {
    // React props update the existing image element; source or theme rebinds must not
    // strand the old accessible name or recreate its decoded image surface.
    fn apply_attributes(&mut self) {
        let revision = self.attributes.revision();
        if self.seen == Some(revision) {
            return;
        }
        self.seen = Some(revision);
        let attributes = self.attributes.get_ref();
        let semantics = self.inner.semantics_handle();
        semantics.set_excluded(attributes.alt.as_deref() == Some(""));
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
        self.inner.avatar_image_surface_mut().color(&painted);
    }
}
