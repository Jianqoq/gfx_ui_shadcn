//! Pixel acceptance for the title's shared gradient through composed native children.
use gfx_ui_shadcn::{
    attachment::{Attachment, AttachmentProps, AttachmentState, AttachmentTitle},
    gfx_ui::{
        Brush, Color, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Svg, Text},
        layout::StyleExt,
        macros::{app, component},
        motion::{MotionPolicy, binding::BindingState},
        prelude::{absolute, px},
        props::BorderWidths,
        text::TextStyle,
        var::StateCell,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;

struct Case {
    name: String,
    style: Style,
    mode: Mode,
    direction: LayoutDirection,
    reduced: bool,
}

fn case() -> anyhow::Result<Case> {
    let name = std::env::var("SHADCN_SHIMMER_CASE")?;
    let (style, mode, direction, reduced) = match name.as_str() {
        "nova-light-ltr" => (Style::Nova, Mode::Light, LayoutDirection::Ltr, false),
        "vega-dark-rtl" => (Style::Vega, Mode::Dark, LayoutDirection::Rtl, false),
        "nova-dark-reduce" => (Style::Nova, Mode::Dark, LayoutDirection::Ltr, true),
        "vega-light-reduce" => (Style::Vega, Mode::Light, LayoutDirection::Rtl, true),
        _ => anyhow::bail!("Unknown Attachment shimmer case {name}"),
    };
    Ok(Case {
        name,
        style,
        mode,
        direction,
        reduced,
    })
}

#[component(hierarchy:root {direction {attachment {title {lead trail icon}}}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    direction: LayoutDirectionProvider,
    #[child]
    attachment: Attachment,
    #[child]
    title: AttachmentTitle,
    #[child]
    lead: Text,
    #[child]
    trail: Text,
    #[child]
    icon: Svg,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let case = case()?;
        let state = StateCell::new(AttachmentState::Done);
        let theme = Theme::new(case.mode, case.style);
        if case.reduced {
            theme.motion.set(MotionPolicy::Instant);
        }
        let bg = theme.tokens.get_val().background;
        theme.provide_text_style(ctx, self.root.id())?;
        self.root.color(bg);
        self.direction.configure(ctx, case.direction)?;
        self.attachment.configure(
            ctx,
            &theme,
            AttachmentProps {
                state_source: Some(&state),
                ..Default::default()
            },
        )?;
        self.attachment
            .root
            .width(px(350.))
            .height(px(72.))
            .pad_left(px(0.))
            .pad_right(px(0.))
            .pad_top(px(0.))
            .pad_bottom(px(0.))
            .border(px(0.));
        self.attachment
            .root
            .surface_mut()
            .color(bg)
            .border_widths(BorderWidths::all(0.));
        self.title.configure(ctx, &theme)?;
        self.title
            .root
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(20.))
            .width(px(300.))
            .height(px(24.));
        ctx.provide_text_style(
            self.title.id(),
            TextStyle {
                color: Some(Brush::Solid(Color::rgb(132, 132, 132))),
                font_size: Some(14.),
                line_height: Some(20.0.into()),
                ..Default::default()
            },
        )?;
        for (text, x, color) in [
            (self.lead.as_mut(), 20., Color::rgb(150, 10, 20)),
            (self.trail.as_mut(), 224., Color::rgb(20, 25, 170)),
        ] {
            text.position(absolute())
                .inset_left(px(x))
                .inset_top(px(2.))
                .width(px(64.))
                .height(px(20.));
            text.text("MMMMM".to_owned()).color(color);
        }
        self.icon
            .position(absolute())
            .inset_left(px(143.))
            .inset_top(px(7.))
            .width(px(14.))
            .height(px(11.));
        self.icon.data(r#"<svg width="14" height="11" xmlns="http://www.w3.org/2000/svg"><rect width="14" height="11" fill="currentColor"/></svg>"#)?;
        self.icon.current_color(Color::rgb(30, 150, 60));
        self.root.automation_id("attachment-shimmer-scene");

        let mut commands = Vec::new();
        for (name, next) in [
            ("upload", AttachmentState::Uploading),
            ("process", AttachmentState::Processing),
            ("done", AttachmentState::Done),
        ] {
            let state = state.clone();
            commands.push(Command::new(
                format!("attachment-shimmer.{name}"),
                name,
                move |_| {
                    state.set(next);
                    Ok(())
                },
            ));
        }
        let title = self.title.id();
        for time in [500, 1000, 1500] {
            commands.push(Command::new(
                format!("attachment-shimmer.{time}"),
                "Seek title gradient",
                move |event| {
                    let ctx = event.build_context()?;
                    ctx.motion_manager.update_animations()?;
                    let ids = ctx.motion_manager.get_component_animations(&title);
                    anyhow::ensure!(ids.len() == 1, "Expected one title cycle");
                    let animation = ctx.motion_manager.get(ids[0]).unwrap();
                    if case.reduced {
                        anyhow::ensure!(
                            animation.state() == BindingState::Pending,
                            "Reduced motion started the title cycle"
                        );
                        return Ok(());
                    }
                    anyhow::ensure!(animation.duration == Duration::from_secs(2));
                    anyhow::ensure!(matches!(
                        animation.state(),
                        BindingState::Running | BindingState::Paused
                    ));
                    ctx.motion_manager.pause_animation(ids[0]);
                    ctx.motion_manager
                        .seek_component_animations(&title, Duration::from_millis(time))?;
                    ctx.motion_manager.update_animations()?;
                    Ok(())
                },
            ));
        }
        let owner = self.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            for command in &commands {
                ctx.register_command(owner, command)?;
            }
            Ok(())
        });
        Ok(())
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let case = case()?;
    ui.wait_for_id("attachment-shimmer-scene").visible().await?;
    for (name, command) in [
        ("before", None),
        ("early", Some("500")),
        ("middle", Some("1000")),
        ("late", Some("1500")),
        ("processing", Some("process")),
        ("after", Some("done")),
    ] {
        if name == "early" {
            ui.invoke_command("attachment-shimmer.upload").await?;
            ui.render_frame().await?;
        }
        if let Some(command) = command {
            ui.invoke_command(format!("attachment-shimmer.{command}"))
                .await?;
        }
        ui.render_frame().await?;
        ui.screenshot_logical((24, 20, 300, 24))
            .await?
            .save(format!(
                "artifacts/attachment-title-shimmer/native-{}-{name}.png",
                case.name,
            ))?;
    }
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    std::fs::create_dir_all("artifacts/attachment-title-shimmer")?;
    let window = Window::new(WindowConfig {
        title: "Attachment title shimmer".into(),
        width: 350,
        height: 72,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("attachment-title-shimmer")
            .step("Capture native title cycle", capture),
    );
    AppRunner::new(Demo { window }).run(())
}
