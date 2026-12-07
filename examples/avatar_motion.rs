//! Native image entry, exit and interrupted-exit acceptance.
use anyhow::{Result, ensure};
use gfx_ui_shadcn::{
    avatar::{
        Avatar, AvatarFallback, AvatarFallbackProps, AvatarImage, AvatarImageEvents,
        AvatarImageProps, AvatarImageSource, AvatarImageState, AvatarProps,
    },
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Text},
        layout::StyleExt,
        macros::{app, component},
        motion::{Ease, MotionProps, tween, visual},
        prelude::*,
        utils::brush::ImageBrush,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::{cell::Cell, time::Duration};

#[component(hierarchy:root {avatar {image fallback} change})]
struct Scene {
    #[child]
    root: DynChildren,
    #[child]
    avatar: Avatar,
    #[child]
    image: AvatarImage,
    #[child]
    fallback: AvatarFallback,
    #[child]
    change: Button,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> Result<()> {
        let (style, mode) = profile();
        let theme = Theme::new(mode, style);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(20.))
            .gap(px(12.))
            .flex_direction(flex_column());
        self.root
            .surface_mut()
            .color(theme.tokens.get_val().background);
        self.avatar.configure(ctx, &theme, AvatarProps::default())?;
        self.avatar.automation_id("avatar-motion");
        let context = self.avatar.context();
        let source = AvatarImageState::default();
        source
            .source
            .set(AvatarImageSource::Ready(ImageBrush::from_rgba8(
                64,
                64,
                [255, 0, 0, 255].repeat(64 * 64),
            )?));
        self.image.set_motion(
            ctx,
            MotionProps::new()
                .initial(visual().opacity(0.0))
                .animate(visual().opacity(1.0))
                .exit(visual().opacity(0.0))
                .transition(tween(800.0).easing(Ease::Linear)),
        )?;
        self.image.configure(
            ctx,
            &context,
            &source,
            AvatarImageProps {
                alt: Some("Portrait"),
                automation_id: Some("portrait"),
            },
            AvatarImageEvents::default(),
        )?;
        self.fallback.configure(
            ctx,
            &context,
            &theme,
            AvatarFallbackProps {
                automation_id: Some("avatar-motion-fallback"),
                ..Default::default()
            },
            |root, _| {
                root.handle()
                    .push_with::<Text, _>(|label, _| {
                        label.text("AL".to_owned());
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            },
        )?;
        // The green stripes lie outside the centered square crop of the wide replacement.
        let row = [
            [0, 255, 0, 255].repeat(16),
            [0, 0, 255, 255].repeat(64),
            [0, 255, 0, 255].repeat(16),
        ]
        .concat();
        let blue = ImageBrush::from_rgba8(96, 64, row.repeat(64))?;
        let step = Cell::new(0);
        self.change.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Change image source",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                let next = step.get() + 1;
                step.set(next);
                source.source.set(match next {
                    1 => AvatarImageSource::Loading,
                    2 => AvatarImageSource::Ready(blue.clone()),
                    _ => AvatarImageSource::Error,
                });
                Ok(())
            }),
        )?;
        self.change.automation_id("change-source");
        Ok(())
    }
}

fn profile() -> (Style, Mode) {
    let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        Style::Vega
    } else {
        Style::Nova
    };
    let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
        Mode::Dark
    } else {
        Mode::Light
    };
    (style, mode)
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> Result<()> {
    let window = Window::new(WindowConfig {
        title: "Avatar image motion".into(),
        width: 360,
        height: 185,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    let window = if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts/avatar-loading")?;
        window.spawn_automation_test(1, AutomationScenario::new("avatar-image-motion").step(
            "animate the same image through loading, reversal and final removal",
            |ui| async move {
                let timeout = Duration::from_secs(4);
                ui.wait_for_id("portrait").visible().await?;
                ui.wait_until_idle(timeout).await?;
                let ready = ui.semantics_snapshot().await?;
                let id = ready.unique_node_by_automation_id("portrait").unwrap().id;
                let avatar = ready.unique_node_by_automation_id("avatar-motion").unwrap().bounds;
                let region = (avatar.x as u32, avatar.y as u32, avatar.width as u32, avatar.height as u32);
                let change = ui.find_by_id("change-source").await?;
                change.click().await?;
                ui.wait_for_id("avatar-motion-fallback").visible().await?;
                let exiting = ui.semantics_snapshot().await?;
                ensure!(exiting.unique_node_by_automation_id("portrait").is_some_and(|node| {
                    node.id == id && node.name.as_deref() == Some("Portrait")
                        && !node.focusable && !node.clickable && !node.invokable
                }), "the painted portrait must stay readable during exit without input actions");
                ensure!(exiting.nodes.iter().any(|node| node.name.as_deref() == Some("AL")),
                    "the fallback initials must be accessible alongside the exiting portrait");
                let exit_fallback = exiting.unique_node_by_automation_id("avatar-motion-fallback").unwrap().bounds;
                ensure!((exit_fallback.x - avatar.x - avatar.width).abs() < 0.02,
                    "the outgoing image lost its intrinsic width and moved the fallback");
                let exit = ui.screenshot_logical((
                    region.0,
                    region.1,
                    (avatar.width + exit_fallback.width).ceil() as u32,
                    region.3,
                )).await?;
                ensure!(exit.rgba8().as_chunks::<4>().0.iter().any(|pixel| pixel[0].saturating_sub(pixel[1]) > 35),
                    "the previous decoded image lost its paint before the exit finished");

                change.click().await?;
                ui.wait_until_idle(timeout).await?;
                let resumed = ui.semantics_snapshot().await?;
                ensure!(resumed.unique_node_by_automation_id("portrait").is_some_and(|node| node.id == id),
                    "the decoded replacement remounted the exiting image");
                ensure!(resumed.unique_node_by_automation_id("avatar-motion-fallback").is_none(),
                    "the fallback must be gone when the replacement image is ready");
                let ready = ui.screenshot_logical(region).await?;
                ensure!(ready.rgba8().as_chunks::<4>().0.iter().any(|pixel| pixel[2].saturating_sub(pixel[0]) > 100),
                    "the retained image did not paint the replacement brush");
                ensure!(!ready.rgba8().as_chunks::<4>().0.iter().any(|pixel| pixel[1].saturating_sub(pixel[2]) > 100),
                    "the wide replacement was stretched instead of cropped");

                change.click().await?;
                ui.wait_for_id("avatar-motion-fallback").visible().await?;
                ui.wait_until_idle(timeout).await?;
                let finished = ui.semantics_snapshot().await?;
                ensure!(finished.unique_node_by_automation_id("portrait").is_none());
                let settled_fallback = finished.unique_node_by_automation_id("avatar-motion-fallback").unwrap().bounds;
                ensure!((settled_fallback.x - avatar.x).abs() < 0.02
                    && (settled_fallback.width - avatar.width).abs() < 0.02,
                    "the remaining fallback must fill the avatar once the exit completes");
                let fallback = ui.screenshot_logical(region).await?;
                ensure!(!fallback.rgba8().as_chunks::<4>().0.iter().any(|pixel| pixel[2].saturating_sub(pixel[0]) > 80),
                    "the exit left an old image in the fallback");
                let (style, mode) = profile();
                let name = format!("{style:?}-{mode:?}").to_lowercase();
                exit.save(format!("artifacts/avatar-loading/native-motion-{name}-exit.png"))?;
                ready.save(format!("artifacts/avatar-loading/native-motion-{name}-resumed.png"))?;
                fallback.save(format!("artifacts/avatar-loading/native-motion-{name}-fallback.png"))?;
                println!(
                    "Avatar image motion: {name} retained paint, reversal identity and final removal passed. Exit fallback x: {:.3}, width: {:.3}",
                    exit_fallback.x - avatar.x,
                    exit_fallback.width
                );
                Ok(())
            },
        ))
    } else {
        window
    };
    AppRunner::new(Demo { window }).run(())
}
