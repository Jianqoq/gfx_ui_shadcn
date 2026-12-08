use super::Case;
use gfx_ui_shadcn::{
    button::ButtonEvents,
    carousel::*,
    direction::Direction,
    gfx_ui::{
        Command,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        lib::taffy::Dimension,
        macros::component,
        prelude::*,
        props::{BorderRadius, BorderWidths},
        text::TextWeight,
        var::StateCell,
    },
    input::{Input, InputEvents, InputProps, InputState},
    theme::{FONT_FAMILY, Tokens},
};
use serde_json::{Value, json};
use std::{rc::Rc, sync::Mutex};

pub static READING: Mutex<Option<Value>> = Mutex::new(None);
static EVENTS: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

#[component(hierarchy:root {carousel})]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    carousel: Carousel,
}

#[component(hierarchy:surface {number})]
struct SlidePaint {
    #[child]
    surface: Rect,
    #[child]
    number: Text,
}
impl SlidePaint {
    fn configure(&mut self, tokens: Tokens, index: usize, vertical: bool) {
        self.surface
            .width(pct(100.))
            .height(px(if vertical { 152. } else { 160. }))
            .flex_shrink(0.)
            .align_items(align_center())
            .justify_content(justify_center())
            .color(tokens.muted)
            .border_color(tokens.border)
            .border_widths(BorderWidths::all(1.))
            .border_radius(BorderRadius::all(12.));
        self.number
            .text((index + 1).to_string())
            .family(FONT_FAMILY)
            .font_size(24.)
            .line_height(32.)
            .weight(TextWeight::SEMIBOLD)
            .color(tokens.foreground);
    }
}

impl Scene {
    pub fn configure(&mut self, ctx: &mut BuildContext, case: &Case) -> anyhow::Result<()> {
        let theme = case.theme();
        let tokens = theme.tokens.get_val();
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(tokens.background);
        let vertical = case.kind == "vertical";
        let rtl = case.kind == "rtl-loop";
        let grouped = case.kind == "grouped";
        let editable = case.kind == "editable";
        let one = case.kind == "one";
        let state = CarouselState::new(
            if vertical {
                CarouselOrientation::Vertical
            } else {
                CarouselOrientation::Horizontal
            },
            CarouselOptions {
                direction: if rtl { Direction::Rtl } else { Direction::Ltr },
                slides_to_scroll: if grouped {
                    CarouselGroup::Auto
                } else {
                    CarouselGroup::Count(1)
                },
                align: if grouped {
                    CarouselAlignment::Start
                } else {
                    CarouselAlignment::Center
                },
                loop_slides: rtl || one,
                ..Default::default()
            },
        );
        self.carousel.configure(
            ctx,
            &theme,
            &state,
            CarouselProps {
                accessible_name: Some("Slide gallery".into()),
                ..Default::default()
            },
            CarouselEvents {
                on_event: Some(Rc::new(|_, event| {
                    let name = match event {
                        CarouselEvent::Select => "select",
                        CarouselEvent::PointerDown => "pointerDown",
                        CarouselEvent::PointerUp => "pointerUp",
                        CarouselEvent::ReInit => "reInit",
                        CarouselEvent::SlidesChanged => "slidesChanged",
                        CarouselEvent::Resize => "resize",
                        _ => return Ok(()),
                    };
                    EVENTS.lock().unwrap().push(name);
                    Ok(())
                })),
                ..Default::default()
            },
        )?;
        let width = StateCell::new(Dimension::length(320.));
        self.carousel
            .root
            .position(absolute())
            .inset_left(px(80.))
            .inset_top(px(72.))
            .width(&width)
            .automation_id("carousel");
        let api = use_carousel(&self.carousel);
        let children = self.carousel.root.handle();
        let content_api = api.clone();
        let editor_theme = theme.clone();
        children.push_with::<CarouselContent, _>(move |content, ctx| {
            content.configure(ctx, &content_api, 16.)?;
            content.inner.root.automation_id("carousel-viewport");
            if vertical {
                content.inner.track.height(px(336.));
            }
            let slides = content.inner.track.handle();
            let count = if one { 1 } else { 5 };
            for index in 0..count {
                let slide_api = content_api.clone();
                let editor_theme = editor_theme.clone();
                slides
                    .push_with::<CarouselItem, _>(move |slide, ctx| {
                        slide.configure(
                            ctx,
                            &slide_api,
                            CarouselItemProps {
                                basis: Dimension::percent(if grouped || vertical || rtl {
                                    0.5
                                } else {
                                    1.
                                }),
                                accessible_name: Some(format!("Slide {}", index + 1)),
                                ..Default::default()
                            },
                        )?;
                        slide.root.automation_id(format!("slide-{index}"));
                        if editable && index == 0 {
                            let field = InputState::new("Editable text");
                            slide
                                .root
                                .handle()
                                .push_with::<Input, _>(move |input, ctx| {
                                    input.configure(
                                        ctx,
                                        &editor_theme,
                                        &field,
                                        InputProps {
                                            accessible_name: "Edit slide",
                                            ..Default::default()
                                        },
                                        InputEvents::default(),
                                    )?;
                                    input
                                        .root
                                        .root
                                        .automation_id("carousel-editor")
                                        .width(px(300.));
                                    Ok(())
                                })
                                .map_err(anyhow::Error::new)?;
                        }
                        slide
                            .root
                            .handle()
                            .push_with::<SlidePaint, _>(move |paint, _| {
                                paint.configure(tokens, index, vertical);
                                Ok(())
                            })
                            .map_err(anyhow::Error::new)?;
                        Ok(())
                    })
                    .map_err(anyhow::Error::new)?;
            }
            Ok(())
        })?;
        let previous_api = api.clone();
        let previous_theme = theme.clone();
        children.push_with::<CarouselPrevious, _>(move |button, ctx| {
            button.configure(
                ctx,
                &previous_theme,
                &previous_api,
                CarouselButtonProps::default(),
                ButtonEvents::default(),
            )
        })?;
        let next_api = api.clone();
        children.push_with::<CarouselNext, _>(move |button, ctx| {
            button.configure(
                ctx,
                &theme,
                &next_api,
                CarouselButtonProps::default(),
                ButtonEvents::default(),
            )
        })?;

        ctx.register_command(
            self.root.id(),
            &Command::new("carousel.resize", "Resize Carousel", move |_| {
                width.set(Dimension::length(264.));
                Ok(())
            }),
        )?;
        let advance = api.clone();
        ctx.register_command(
            self.root.id(),
            &Command::new("carousel.advance", "Advance Carousel", move |_| {
                advance.scroll_next(false)?;
                Ok(())
            }),
        )?;
        ctx.register_command(
            self.root.id(),
            &Command::new("carousel.read", "Read Carousel", move |_| {
                let state = api.snapshot()?;
                READING.lock().unwrap().replace(json!({
                    "selected":state.selected, "previous":state.previous,
                    "canPrevious":state.can_scroll_previous, "canNext":state.can_scroll_next,
                    "snaps":state.snaps, "progress":state.progress, "offset":state.offset,
                    "visible":state.slides_in_view, "loop":state.loop_active,
                    "moving":state.moving, "events":&*EVENTS.lock().unwrap(),
                }));
                Ok(())
            }),
        )?;
        Ok(())
    }
}
