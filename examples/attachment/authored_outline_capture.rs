//! Actual keyboard-focus pixels for authored Attachment outlines and child paint order.
use gfx_ui_shadcn::{
    attachment::{
        Attachment, AttachmentGroup, AttachmentProps, AttachmentSize, AttachmentTrigger,
        AttachmentTriggerProps,
    },
    button::ButtonEvents,
    data::{Attributes, DataAttributes},
    gfx_ui::{
        Color,
        automation::{Screenshot, UiAutomation},
        build::Widget,
        elements::{DynChildren, Rect},
        input::{Key, NamedKey},
        layout::StyleExt,
        lib::taffy::LengthPercentageAuto,
        prelude::*,
        props::{BorderRadius, BorderWidths},
        var::State,
    },
    theme::Theme,
};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recipe {
    Default,
    Asymmetric,
    Border,
    Outside,
    Inside,
    Attachment,
    Flow,
    Positioned,
    Positive,
    Negative,
}

pub fn recipe() -> Option<Recipe> {
    match std::env::var("SHADCN_CAPTURE_ATTACHMENT_AUTHORED_OUTLINE").as_deref() {
        Ok("default") => Some(Recipe::Default),
        Ok("asymmetric") => Some(Recipe::Asymmetric),
        Ok("border") => Some(Recipe::Border),
        Ok("outside") => Some(Recipe::Outside),
        Ok("inside") => Some(Recipe::Inside),
        Ok("attachment") => Some(Recipe::Attachment),
        Ok("in-flow") => Some(Recipe::Flow),
        Ok("positioned") => Some(Recipe::Positioned),
        Ok("positive-stack") => Some(Recipe::Positive),
        Ok("negative-stack") => Some(Recipe::Negative),
        _ => None,
    }
}
impl Recipe {
    fn offset(self) -> f32 {
        match self {
            Self::Outside => 3.,
            Self::Inside => -4.,
            Self::Attachment | Self::Flow | Self::Positioned | Self::Positive | Self::Negative => {
                -12.
            }
            _ => 0.,
        }
    }
    fn custom_child(self) -> bool {
        matches!(
            self,
            Self::Flow | Self::Positioned | Self::Positive | Self::Negative
        )
    }
}

pub fn configure(root: &DynChildren, theme: &Theme, recipe: Recipe) -> anyhow::Result<()> {
    root.handle()
        .push_with::<AttachmentTrigger, _>(|before, ctx| {
            before.configure(
                ctx,
                AttachmentTriggerProps {
                    accessible_name: "Before group",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            before
                .position(relative())
                .inset(LengthPercentageAuto::auto())
                .width(px(100.))
                .height(px(20.));
            before.automation_id("before-outline");
            Ok(())
        })?;
    let theme = theme.clone();
    root.handle()
        .push_with::<AttachmentGroup, _>(move |group, ctx| {
            group.configure_with_theme(ctx, &theme)?;
            group.automation_id("authored-outline-group");
            group.width(px(340.));
            group.focus_outline_offset(recipe.offset());
            let surface = group.inner.root.surface_mut();
            if matches!(recipe, Recipe::Asymmetric | Recipe::Border) {
                surface.border_radius(BorderRadius {
                    top_left: 12.,
                    top_right: 6.,
                    bottom_left: 16.,
                    bottom_right: 2.,
                });
            }
            if recipe == Recipe::Border {
                surface
                    .border_widths(BorderWidths::all(3.))
                    .border_color(Color::rgb(150, 167, 193));
            }
            let content = group.inner.content.handle();
            for _ in 0..3 {
                if recipe.custom_child() {
                    content
                        .push_with::<DataAttributes<Rect>, _>(move |item, ctx| {
                            item.configure(
                                ctx,
                                &State::new(Attributes::default().with("slot", "attachment")),
                            )?;
                            item.root.width(px(264.)).height(px(42.));
                            item.root.color(Color::rgb(232, 43, 121));
                            match recipe {
                                Recipe::Positioned => {
                                    item.root.positioned_paint(true);
                                }
                                Recipe::Positive => {
                                    item.root.paint_layer(5).positioned_paint(true);
                                }
                                Recipe::Negative => {
                                    item.root.paint_layer(-1).positioned_paint(true);
                                }
                                _ => {}
                            }
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                } else {
                    let theme = theme.clone();
                    content
                        .push_with::<Attachment, _>(move |item, ctx| {
                            item.configure(
                                ctx,
                                &theme,
                                AttachmentProps {
                                    size: AttachmentSize::Sm,
                                    ..Default::default()
                                },
                            )?;
                            item.width(px(264.)).height(px(47.));
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                }
            }
            Ok(())
        })?;
    Ok(())
}

pub async fn run(ui: UiAutomation, recipe: Recipe) -> anyhow::Result<()> {
    ui.find_by_id("before-outline").await?.focus().await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let bounds = snapshot
        .unique_node_by_automation_id("authored-outline-group")
        .ok_or_else(|| anyhow::anyhow!("Missing authored outline group"))?
        .bounds;
    let before = ui.screenshot_full().await?;

    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("authored-outline-group")
        .focused(true)
        .await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let after = ui.screenshot_full().await?;

    let scale = before.width() as f32 / 900.;
    anyhow::ensure!(
        scale == 1.,
        "Authored Outline reference uses the 1× physical baseline"
    );
    let x = bounds.x.round() as i32;
    let y = bounds.y.round() as i32;
    let width = (bounds.x + bounds.width).round() as i32 - x;
    let height = (bounds.y + bounds.height).round() as i32 - y;
    let middle: Vec<_> = (-2..height + 2)
        .filter(|&row| changed(&before, &after, x + width / 2, y + row))
        .collect();
    let first_top = (-2..19).find(|&col| changed(&before, &after, x + col, y));
    let dark = std::env::var("SHADCN_MODE").as_deref() == Ok("dark");
    let expected = match recipe {
        Recipe::Default | Recipe::Asymmetric => vec![0, height - 1],
        Recipe::Border => vec![0, 1, height - 2, height - 1],
        Recipe::Outside | Recipe::Attachment | Recipe::Positioned | Recipe::Positive => vec![],
        Recipe::Inside if dark => vec![2, 3, height - 4, height - 3],
        Recipe::Inside => vec![3, height - 4],
        Recipe::Flow | Recipe::Negative => vec![10, 11, 12, height - 13, height - 12, height - 11],
    };
    println!("{recipe:?} height {height}, middle {middle:?}, first top {first_top:?}");
    anyhow::ensure!(
        middle == expected,
        "{recipe:?} visible rows {middle:?}, expected {expected:?}"
    );
    if recipe == Recipe::Asymmetric {
        if dark {
            let profile = (x..x + 19)
                .map(|column| {
                    let index = ((y as usize * after.width() as usize) + column as usize) * 4;
                    after.rgba8()[index]
                })
                .collect::<Vec<_>>();
            println!("Asymmetric dark corner red: {profile:?}");
        }
        anyhow::ensure!(
            first_top.is_some_and(|x| (5..=10).contains(&x)),
            "Unexpected corner {first_top:?}"
        );
    }
    Ok(())
}

fn changed(before: &Screenshot, after: &Screenshot, x: i32, y: i32) -> bool {
    let index = ((y as usize * before.width() as usize) + x as usize) * 4;
    (0..3)
        .any(|channel| before.rgba8()[index + channel].abs_diff(after.rgba8()[index + channel]) > 4)
}
