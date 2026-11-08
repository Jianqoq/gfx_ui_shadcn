//! Real Empty root/content wrapping, including authored Auto and inheritance restoration.
use gfx_ui_shadcn::{
    empty::{Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyTitle},
    gfx_ui::{
        self, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        text::{TextStyle, TextWrapStyle},
        var::State,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;
#[component(hierarchy:root {heading empty {header {title {title_text} description {message}} content {detail}}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    empty: Empty,
    #[child]
    header: EmptyHeader,
    #[child]
    title: EmptyTitle,
    #[child]
    title_text: Text,
    #[child]
    description: EmptyDescription,
    #[child]
    message: Text,
    #[child]
    content: EmptyContent,
    #[child]
    detail: Text,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let theme = Theme::new(mode, style);
        theme.provide_text_style(ctx, self.root.id())?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        self.heading
            .text("Empty · balanced text".to_owned())
            .font_size(16.)
            .line_height(24.)
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(24.));
        self.empty.configure(ctx, &theme)?;
        // Theme foundation and component recipe may share the same aliased native owner.
        theme.provide_text_style(ctx, self.empty.id())?;
        self.empty
            .position(absolute())
            .inset_left(px(100.))
            .inset_top(px(80.))
            .width(px(400.))
            .height(px(320.))
            .automation_id("empty");
        self.header.configure(ctx, &theme)?;
        self.header.width(px(260.));
        self.title.configure(ctx, &theme)?;
        self.title_text.text("No tasks".to_owned());
        self.description.configure(ctx, &theme)?;
        self.description.width(px(260.));
        self.message
            .text("No tasks to show right now. Add a task to get started.".to_owned())
            .width(px(260.))
            .automation_id("message");
        self.content.configure(ctx, &theme)?;
        self.content.width(px(260.));
        self.detail
            .text("Your files will appear here when you upload a document.".to_owned())
            .width(px(260.))
            .automation_id("detail");
        let authored = State::new(TextStyle::default());
        ctx.provide_text_style(self.message.id(), &authored)?;
        ctx.provide_text_style(self.detail.id(), &authored)?;
        let auto_source = authored.clone();
        let auto = Command::new("empty-balance.auto", "Use authored Auto", move |_| {
            auto_source.set(TextStyle {
                wrap_style: Some(TextWrapStyle::Auto),
                ..Default::default()
            });
            Ok(())
        });
        let restore = Command::new(
            "empty-balance.restore",
            "Restore inherited Balance",
            move |_| {
                authored.set(TextStyle::default());
                Ok(())
            },
        );
        let owner = self.root.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            ctx.register_command(owner, &auto)?;
            ctx.register_command(owner, &restore)?;
            Ok(())
        });
        Ok(())
    }
}
async fn capture(ui: &UiAutomation, name: &str, phase: &str) -> anyhow::Result<serde_json::Value> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let image = ui.screenshot_full().await?;
    image.save(format!("artifacts/native-empty-balance-{name}-{phase}.png"))?;
    let mut rows = Vec::new();
    for id in ["empty", "message", "detail"] {
        let node = ui.find_by_id(id).await?.snapshot().await?;
        let b = node.bounds;
        rows.push(serde_json::json!({"id":id,"owner":format!("{:?}",node.id),"box":{"x":b.x,"y":b.y,"width":b.width,"height":b.height}}));
    }
    Ok(serde_json::json!({"phase":phase,"rows":rows}))
}
async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("message").visible().await?;
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let name = format!("{style}-{mode}");
    let mut phases = vec![capture(&ui, &name, "balanced").await?];
    ui.invoke_command("empty-balance.auto").await?;
    phases.push(capture(&ui, &name, "auto").await?);
    ui.invoke_command("empty-balance.restore").await?;
    phases.push(capture(&ui, &name, "restored").await?);
    for phase in phases.iter().skip(1) {
        for (before, after) in phases[0]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .zip(phase["rows"].as_array().unwrap())
        {
            anyhow::ensure!(
                before["owner"] == after["owner"],
                "text-style transition replaced native owner"
            );
        }
    }
    std::fs::write(
        format!("artifacts/native-empty-balance-{name}.json"),
        serde_json::to_string_pretty(
            &serde_json::json!({"style":style,"mode":mode,"phases":phases,"owners_retained":true}),
        )?,
    )?;
    Ok(())
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Empty balanced text".into(),
        width: 600,
        height: 460,
        default_font: Some(FONT_FAMILY),
        pixel_align: false,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("empty-balance")
                .step("Balanced, authored Auto, inherited restoration", run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
