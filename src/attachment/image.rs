//! Native replaced-image presentation with the direct-child Attachment media recipe.
use super::context::{Kind, Part};
use crate::{bindings::Bindings, image_cover::centered_cover};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{Rect, Svg, Text},
    layout::StyleExt,
    lib::{peniko::kurbo::Affine, taffy::Dimension},
    macros::component,
    prelude::{absolute, align_start, pct, px},
    semantics::SemanticRole,
    utils::brush::ImageBrush,
    var::{State, StateCell},
};
use std::{cell::RefCell, rc::Rc};

/// Reactive input supplied by the application's image loader.
#[derive(Clone, Debug, PartialEq)]
pub enum AttachmentImageSource {
    /// Waiting for a source. Retains a previously displayed image during replacement.
    Loading,
    /// A successfully decoded image. Its decoded pixels are shared with the renderer.
    Ready(ImageBrush),
    /// The most recent request failed. Retires any previous image and presents the fallback.
    Failed,
}

struct Input {
    state: State<AttachmentImageSource>,
    observed: Option<u64>,
}

const FAILED_ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor"><path d="M2 2.5h12v11H2zM2 10.5l3-3 2.5 2.5 2-2 4.5 4.5M10.5 5h1.5"/></svg>"#;

/// A native image, composed directly in AttachmentMedia for a square centered crop.
/// When used elsewhere, the image respects its natural size and aspect ratio.
#[component(hierarchy:root {picture fault alt_text},initialize:initialize,prepare:prepare)]
pub struct AttachmentImage {
    #[child]
    #[clip]
    pub root: Rect,
    #[child]
    #[view_transform]
    picture: Rect,
    #[child]
    fault: Svg,
    #[child]
    alt_text: Text,
    #[default(false)]
    fault_initialized: bool,
    #[default(None)]
    part: Option<Part>,
    #[default(StateCell::new((0., 0.)))]
    frame: StateCell<(f32, f32)>,
    #[default(StateCell::new(None))]
    decoded_size: StateCell<Option<(u32, u32)>>,
    #[default(Rc::default())]
    input: Rc<RefCell<Option<Input>>>,
    #[default(Bindings::default())]
    source_watch: Bindings,
}

impl AttachmentImage {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let part = Part::new(ctx, self.root.as_ref(), Kind::Image)?;
        self.source_watch.attach(ctx, self.id())?;
        let id = self.id();
        let size = self.frame.clone();
        self.root.on_layout_paint_update(ctx, move |event| {
            size.set_if_changed(event.size(id)?);
            Ok(())
        });
        self.picture
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .exclude_from_semantics();
        self.picture.visible(false);
        self.fault.width(px(16.)).height(px(16.)).flex_shrink(0.);
        self.fault.semantics_handle().set_excluded(true);
        self.fault.inherit_current_color(ctx)?;
        self.fault.visible(false);
        self.alt_text
            .min_width(px(0.))
            .flex_shrink(1.)
            .exclude_from_semantics();
        self.alt_text.visible(false);
        self.root.align_items(align_start());
        self.bind_geometry(&part);
        self.part = Some(part);
        Ok(())
    }

    fn bind_geometry(&mut self, part: &Part) {
        let b = &part.bindings;
        let cover = b.cell([part.facts().dependency()], {
            let f = part.facts();
            move || f.get_val().cover_image
        });
        let cover = cover.as_state().clone();
        let natural = self.decoded_size.clone();
        let inputs = [cover.dependency(), natural.dependency()];
        self.root
            .width(&b.cell(inputs.clone(), {
                let (cover, natural) = (cover.clone(), natural.clone());
                move || {
                    if cover.get_val() {
                        Dimension::percent(1.)
                    } else {
                        natural
                            .get_val()
                            .map_or(Dimension::auto(), |(w, _)| Dimension::length(w as f32))
                    }
                }
            }))
            .height(Dimension::auto())
            .max_width(pct(100.))
            .aspect_ratio(&b.cell(inputs, {
                let (cover, natural) = (cover.clone(), natural.clone());
                move || {
                    if cover.get_val() {
                        Some(1.)
                    } else {
                        natural.get_val().map(|(w, h)| w as f32 / h as f32)
                    }
                }
            }));
        let frame = self.frame.clone();
        self.picture.translate(&b.cell(
            [frame.dependency(), cover.dependency(), natural.dependency()],
            move || {
                let Some((w, h)) = natural.get_val() else {
                    return Affine::IDENTITY;
                };
                let (vw, vh) = frame.get_val();
                if cover.get_val() {
                    centered_cover((w, h), (vw, vh))
                } else {
                    Affine::scale_non_uniform(
                        f64::from(vw) / f64::from(w),
                        f64::from(vh) / f64::from(h),
                    )
                }
            },
        ));
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)?;
        self.refresh()
    }

    /// Install a ready source whose pixels are shared with native paint.
    /// Failed validation leaves the current source and accessible text intact.
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        image: &ImageBrush,
        alt: Option<&str>,
    ) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().validate(ctx)?;
        let size = image.dimensions()?;
        self.source_watch.clear();
        self.apply_alt(alt);
        self.install(image, size);
        Ok(())
    }

    /// Observe an application-owned image request without recreating the image node.
    /// The caller discards stale request completions before publishing this state.
    pub fn bind_source(
        &mut self,
        ctx: &BuildContext,
        source: &State<AttachmentImageSource>,
        alt: Option<&str>,
    ) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().validate(ctx)?;
        self.source_watch.clear();
        self.apply_alt(alt);
        self.input.replace(Some(Input {
            state: source.clone(),
            observed: None,
        }));
        let redraw = self.root.get_base().get_redraw_signal();
        let watch = source.watch(move || redraw.set(true));
        let retired = Rc::downgrade(&self.input);
        self.source_watch.on_retire(move || {
            drop(watch);
            if let Some(input) = retired.upgrade() {
                input.replace(None);
            }
        });
        self.refresh()
    }

    fn apply_alt(&mut self, alt: Option<&str>) {
        let semantics = self.root.semantics_handle();
        semantics.set_role(SemanticRole::Image);
        semantics.set_excluded(alt == Some(""));
        if let Some(alt) = alt {
            semantics.set_name(alt);
        } else {
            semantics.clear_name();
        }
        self.alt_text.text(alt.unwrap_or_default().to_owned());
    }

    fn refresh(&mut self) -> gfx_ui::errors::Result<()> {
        let publication = {
            let mut bound = self.input.borrow_mut();
            let Some(input) = bound.as_mut() else {
                return Ok(());
            };
            let revision = input.state.revision();
            if input.observed == Some(revision) {
                return Ok(());
            }
            input.observed = Some(revision);
            input.state.get_ref().clone()
        };
        match publication {
            AttachmentImageSource::Loading => self.show_fault(false)?,
            AttachmentImageSource::Ready(image) => match image.dimensions() {
                Ok(size) => self.install(&image, size),
                Err(_) => self.show_fault(true)?,
            },
            AttachmentImageSource::Failed => self.show_fault(true)?,
        }
        Ok(())
    }

    fn install(&mut self, image: &ImageBrush, size: (u32, u32)) {
        self.picture
            .width(px(size.0 as f32))
            .height(px(size.1 as f32))
            .color(Brush::Image(image.clone()))
            .visible(true);
        self.decoded_size.set_if_changed(Some(size));
        self.fault.visible(false);
        self.alt_text.visible(false);
    }

    fn show_fault(&mut self, failed: bool) -> gfx_ui::errors::Result<()> {
        if failed {
            if !self.fault_initialized {
                self.fault.data(FAILED_ICON)?;
                self.fault_initialized = true;
            }
            self.picture.visible(false);
            self.picture.color(Brush::Solid(Color::TRANSPARENT));
            self.decoded_size.set_if_changed(None);
        }
        self.fault.visible(failed);
        self.alt_text.visible(failed);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
