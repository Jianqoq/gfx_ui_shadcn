//! Actual global Sonner actions while native modal isolation remains active.
use gfx_ui_shadcn::{
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        scene::focus_scope::{FocusScopeInitialFocus, FocusScopeOptions},
        semantics::{AutomationValue, SemanticRole},
        var::{State, StateCell},
    },
    sonner::*,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
};
use serde_json::json;
use std::time::Duration;

fn mode() -> Mode {
    if std::env::var("SHADCN_SONNER_MODAL").is_ok_and(|value| value == "dark") {
        Mode::Dark
    } else {
        Mode::Light
    }
}

#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: Toaster<Rect>,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let theme = Theme::new(mode(), Style::Nova);
        let manager = SonnerManager::new();
        self.root.configure(
            ctx,
            &theme,
            Some(&manager),
            ToasterProps {
                position: Position::TopCenter,
                close_button: true,
                ..Default::default()
            },
        )?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .automation_id("background");
        self.root
            .content
            .width(pct(100.))
            .height(pct(100.))
            .color(Tokens::neutral(mode()).background)
            .automation_id("modal")
            .semantic_role(SemanticRole::Dialog)
            .accessible_name("Chart settings");
        let modal = self.root.content.id();
        let strict = std::env::var_os("SHADCN_SONNER_MODAL_STRICT").is_some();
        self.root.content.on_mounted(ctx, move |event| {
            anyhow::ensure!(
                event.activate_focus_scope_with_options(
                    modal,
                    FocusScopeOptions {
                        restrict_focus_requests: strict,
                        block_background_pointer: strict,
                        initial_focus: FocusScopeInitialFocus::Preserve,
                        ..Default::default()
                    }
                ),
                "native modal failed to activate"
            );
            Ok(())
        });
        let copies = StateCell::new(0u32);
        let copy_count = copies.clone();
        let show = manager.clone();
        self.root.content.register_command(
            ctx,
            &Command::new("sonner-modal.show", "Save chart settings", move |_| {
                let count = copy_count.clone();
                show.message(
                    "Cannot save chart settings",
                    SonnerOptions {
                        id: Some("failure".into()),
                        description: Some("disk full".into()),
                        duration: Some(SonnerDuration::Persistent),
                        action: Some(SonnerAction::new("Copy", move || {
                            count.set(count.get_val() + 1);
                            Ok(ActionOutcome::KeepOpen)
                        })),
                        ..Default::default()
                    },
                );
                Ok(())
            }),
        )?;
        let report = State::new(String::new());
        self.root.content.semantic_value(&report);
        self.root.content.register_command(
            ctx,
            &Command::new("sonner-modal.read", "Read notification state", move |_| {
                report.set(
                    json!({"copies":copies.get_val(),"toasts":manager.get_toasts().len()})
                        .to_string(),
                );
                Ok(())
            }),
        )?;
        Ok(())
    }
}
async fn read(ui: &UiAutomation) -> anyhow::Result<serde_json::Value> {
    ui.invoke_command("sonner-modal.read").await?;
    let Some(AutomationValue::Text(value)) = ui.find_by_id("modal").await?.snapshot().await?.value
    else {
        anyhow::bail!("missing native modal report");
    };
    Ok(serde_json::from_str(&value)?)
}
async fn verify(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("modal").visible().await?;
    ui.invoke_command("sonner-modal.show").await?;
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    anyhow::ensure!(read(&ui).await?["toasts"] == 1);
    let tree = ui.semantics_snapshot().await?;
    ui.screenshot_full()
        .await?
        .save("artifacts/native-sonner-modal-before-action.png")?;
    std::fs::write(
        "artifacts/native-sonner-modal-before-action.txt",
        format!("{tree:#?}"),
    )?;
    anyhow::ensure!(tree.unique_node_by_automation_id("modal").is_some());
    anyhow::ensure!(tree.unique_node_by_automation_id("background").is_none());
    // A visible portal is an independent global notification branch, not background content.
    anyhow::ensure!(
        tree.unique_node_by_automation_id("sonner-failure")
            .is_some(),
        "visible Sonner notification is missing from the modal semantic domain"
    );
    ui.find_by_id("sonner-action").await?.click().await?;
    anyhow::ensure!(read(&ui).await? == json!({"copies":1,"toasts":1}));
    ui.find_by_id("sonner-close").await?.click().await?;
    ui.wait_for_id_absent("sonner-failure").await?;
    anyhow::ensure!(read(&ui).await? == json!({"copies":1,"toasts":0}));
    anyhow::ensure!(
        ui.semantics_snapshot()
            .await?
            .unique_node_by_automation_id("modal")
            .is_some()
    );
    println!("Native modal retains isolation; Sonner Copy and Close passed");
    Ok(())
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    std::fs::create_dir_all("artifacts")?;
    let mut window = Window::new(WindowConfig {
        title: "Native Sonner modal branch".into(),
        width: 820,
        height: 560,
        pixel_align: false,
        base_color: Tokens::neutral(mode()).background,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-sonner-modal")
                .step("Copy and Close with modal isolation", verify),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
