//! Independent native composition of the same immutable Avatar source cases.
use gfx_ui_shadcn::{
    avatar::*,
    data::{Attributes, DataAttributes},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{DynChildren, DynChildrenHandle, Text},
        layout::StyleExt,
        lib::taffy::{self, GridPlacement, Line},
        motion::{Motion, MotionProps, visual},
        prelude::*,
        utils::brush::ImageBrush,
        var::State,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;
pub const ICON: &str = r#"<svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 8h8M8 4v8"/></svg>"#;
pub const HEIGHT: u32 = 1080;
pub fn cases() -> Value {
    serde_json::from_str(include_str!("../../tests/fixtures/avatar-cases.json")).unwrap()
}
fn text(
    host: &DynChildrenHandle,
    value: &str,
    id: Option<String>,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    let value = value.to_owned();
    host.push_with::<Text, _>(move |t, _| {
        t.text(value);
        if let Some(id) = id {
            t.automation_id(id);
        }
        Ok(())
    })
    .map_err(anyhow::Error::from)?;
    Ok(())
}
fn motion_props(node: &Value) -> Option<MotionProps> {
    let translate_x = node["translate_x"].as_f64();
    let blur = node["blur"].as_f64();
    let opacity = node["opacity"].as_f64();
    if translate_x.is_none() && blur.is_none() && opacity.is_none() {
        return None;
    }
    let mut target = visual();
    if let Some(x) = translate_x {
        target = target.x(x);
    }
    if let Some(radius) = blur {
        target = target.blur(radius);
    }
    if let Some(alpha) = opacity {
        target = target.opacity(alpha);
    }
    // Static browser declarations are already at their target on the first frame.
    Some(MotionProps::new().initially_target().animate(target))
}

fn node(
    host: &DynChildrenHandle,
    value: &Value,
    theme: &Theme,
    mode: &str,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    let v = value.clone();
    let theme = theme.clone();
    let mode = mode.to_owned();
    let id = format!("{mode}-{}", v["id"].as_str().unwrap());
    match v["kind"].as_str().unwrap() {
        "row" => {
            let motion_props = motion_props(&v);
            let configure = move |row: &mut Box<DynChildren>, _: &mut BuildContext<'_>| {
                row.flex_direction(flex_row())
                    .width(px(v["width"].as_f64().unwrap_or(56.0) as f32))
                    .height(px(v["height"].as_f64().unwrap_or(32.0) as f32));
                row.clip_children(v["clip"] == true).automation_id(id);
                for child in v["children"].as_array().unwrap() {
                    node(&row.handle(), child, &theme, &mode)?;
                }
                Ok(())
            };
            if let Some(props) = motion_props {
                host.push_with::<Motion<DynChildren>, _>(move |motion, ctx| {
                    configure(&mut motion.view, ctx)?;
                    motion.configure_motion(ctx, props)?;
                    Ok(())
                })
            } else {
                host.push_with::<DynChildren, _>(configure)
            }
            .map_err(anyhow::Error::from)?;
        }
        "group" => {
            let direction = match v["direction"].as_str() {
                Some("ltr") => Some(LayoutDirection::Ltr),
                Some("rtl") => Some(LayoutDirection::Rtl),
                _ => None,
            };
            let configure = move |g: &mut Box<AvatarGroup>, ctx: &mut BuildContext<'_>| {
                g.configure(ctx, &theme)?;
                g.automation_id(id);
                if let Some(width) = v["width"].as_f64() {
                    g.width(px(width as f32));
                }
                if let Some(margin) = v["margin_right"].as_f64() {
                    g.margin_right(px(margin as f32));
                }
                for child in v["children"].as_array().unwrap() {
                    node(&g.root.handle(), child, &theme, &mode)?;
                }
                Ok(())
            };
            if let Some(direction) = direction {
                host.push_with::<LayoutDirectionProvider<AvatarGroup>, _>(move |provider, ctx| {
                    configure(&mut provider.root, ctx)?;
                    provider.configure(ctx, direction)?;
                    Ok(())
                })
            } else {
                host.push_with::<AvatarGroup, _>(configure)
            }
            .map_err(anyhow::Error::from)?;
        }
        "wrapper" => {
            host.push_with::<DataAttributes<DynChildren>, _>(move |wrapper, ctx| {
                wrapper.automation_id(id);
                let attributes = State::new(
                    Attributes::default().with("size", v["data_size"].as_str().unwrap()),
                );
                wrapper.configure(ctx, &attributes)?;
                for child in v["children"].as_array().unwrap() {
                    node(&wrapper.root.handle(), child, &theme, &mode)?;
                }
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
        }
        "count" => {
            host.push_with::<AvatarGroupCount, _>(move |c, ctx| {
                c.configure(ctx, &theme)?;
                c.automation_id(id.clone());
                if v["icon"] == true {
                    c.root
                        .handle()
                        .push_with::<AvatarIcon, _>(move |i, ctx| {
                            i.configure(ctx, ICON)?;
                            i.automation_id(format!("{id}-icon"));
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                } else {
                    text(&c.root.handle(), v["text"].as_str().unwrap(), None)?;
                }
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
        }
        "avatar" => {
            let motion_props = motion_props(&v);
            let configure = move |a: &mut Box<Avatar>, ctx: &mut BuildContext<'_>| {
                let size = match v["size"].as_str().unwrap() {
                    "sm" => AvatarSize::Sm,
                    "lg" => AvatarSize::Lg,
                    _ => AvatarSize::Default,
                };
                a.configure(
                    ctx,
                    &theme,
                    AvatarProps {
                        size,
                        ..Default::default()
                    },
                )?;
                a.automation_id(id.clone());
                if let Some(margin) = v["margin_right"].as_f64() {
                    a.margin_right(px(margin as f32));
                }
                if v["hidden"] == true {
                    a.visible(false);
                }
                if let Some(image) = v["image"].as_str() {
                    let state = AvatarImageState::default();
                    state.source.set(match image {
                        "portrait" | "wide" => AvatarImageSource::Ready(ImageBrush::new(format!(
                            "assets/avatar-{image}.png"
                        ))),
                        "missing" => {
                            AvatarImageSource::Ready(ImageBrush::new("assets/avatar-missing.png"))
                        }
                        _ => AvatarImageSource::Missing,
                    });
                    let context = a.context();
                    let image_id = format!("{id}-image");
                    a.handle()
                        .push_with::<AvatarImage, _>(move |image, ctx| {
                            image.configure(
                                ctx,
                                &context,
                                &state,
                                AvatarImageProps {
                                    alt: Some("Profile picture"),
                                    automation_id: Some(&image_id),
                                },
                                AvatarImageEvents::default(),
                            )
                        })
                        .map_err(anyhow::Error::from)?;
                }
                let context = a.context();
                let fallback_id = format!("{id}-fallback");
                let t = theme.clone();
                let value = v["fallback"].as_str().unwrap().to_owned();
                a.handle()
                    .push_with::<AvatarFallback, _>(move |f, ctx| {
                        f.configure(
                            ctx,
                            &context,
                            &t,
                            AvatarFallbackProps {
                                automation_id: Some(&fallback_id),
                                ..Default::default()
                            },
                            move |body, _| text(&body.handle(), &value, None),
                        )
                    })
                    .map_err(anyhow::Error::from)?;
                if v["badge"] == true {
                    a.handle()
                        .push_with::<AvatarBadge, _>(move |b, ctx| {
                            b.configure(ctx, &theme)?;
                            b.automation_id(format!("{id}-badge"));
                            if v["icon"] == true {
                                b.root
                                    .handle()
                                    .push_with::<AvatarIcon, _>(move |i, ctx| {
                                        i.configure(ctx, ICON)?;
                                        i.automation_id(format!("{id}-badge-icon"));
                                        Ok(())
                                    })
                                    .map_err(anyhow::Error::from)?;
                            }
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            };
            if let Some(props) = motion_props {
                host.push_with::<Motion<Avatar>, _>(move |motion, ctx| {
                    configure(&mut motion.view, ctx)?;
                    motion.configure_motion(ctx, props)?;
                    Ok(())
                })
            } else {
                host.push_with::<Avatar, _>(configure)
            }
            .map_err(anyhow::Error::from)?;
        }
        _ => unreachable!(),
    }
    Ok(())
}
pub fn populate(root: &mut DynChildren, style: Style) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    root.width(px(1040.0))
        .min_height(px(HEIGHT as f32))
        .flex_direction(flex_row())
        .align_items(align_stretch());
    for (mode, prefix) in [(Mode::Light, "light"), (Mode::Dark, "dark")] {
        let theme = Theme::new(mode, style);
        root.handle()
            .push_with::<DynChildren, _>(move |panel, _ctx| {
                panel
                    .width(px(520.0))
                    .min_height(px(HEIGHT as f32))
                    .flex_direction(flex_column())
                    .align_items(align_start());
                panel.surface_mut().color(theme.tokens.get_val().background);
                panel
                    .handle()
                    .push_with::<DynChildren, _>(move |panel, ctx| {
                        panel
                            .width(pct(100.0))
                            .pad(px(24.0))
                            .display(taffy::Display::Grid)
                            .gap(px(24.0));
                        let track =
                            taffy::GridTemplateComponent::Single(taffy::TrackSizingFunction {
                                min: taffy::MinTrackSizingFunction::length(0.0),
                                max: taffy::MaxTrackSizingFunction::fr(1.0),
                            });
                        panel.grid_template_columns(vec![track; 3]);
                        panel.surface_mut().color(theme.tokens.get_val().background);
                        theme.provide_text_style(ctx, panel.id())?;
                        for v in cases().as_array().unwrap() {
                            let (v, t) = (v.clone(), theme.clone());
                            panel
                                .handle()
                                .push_with::<DynChildren, _>(move |section, _| {
                                    section
                                        .flex_direction(flex_column())
                                        .align_items(align_start())
                                        .gap(px(8.0));
                                    if v["kind"] == "group" {
                                        section.grid_column(Line {
                                            start: GridPlacement::Auto,
                                            end: GridPlacement::Span(3),
                                        });
                                    }
                                    let title = v["id"].as_str().unwrap().to_owned();
                                    section
                                        .handle()
                                        .push_with::<Text, _>(move |label, _| {
                                            label.text(title).font_size(12.0).line_height(16.0);
                                            Ok(())
                                        })
                                        .map_err(anyhow::Error::from)?;
                                    node(&section.handle(), &v, &t, prefix)
                                })
                                .map_err(anyhow::Error::from)?;
                        }
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
    }
    Ok(())
}
