//! Native window acceptance for the pinned shadcn Base Toast wrapper.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, AutomationSelector, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, ModifiersState, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::AutomationValue,
        var::{State, StateCell},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
    toast::*,
};
use serde_json::{Value, json};
use std::{rc::Rc, time::Duration};

struct Case {
    name: String,
    style: Style,
    mode: Mode,
    width: u32,
}
impl Case {
    fn current() -> Self {
        let name = std::env::var("SHADCN_TOAST").unwrap_or_else(|_| "nova-light-820".into());
        let mut segments = name.split('-');
        let style = if segments.next() == Some("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let mode = if segments.next() == Some("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let width = segments.next().and_then(|s| s.parse().ok()).unwrap_or(820);
        Self {
            name,
            style,
            mode,
            width,
        }
    }
}
#[component(hierarchy:root {outside})]
struct Page {
    #[child]
    root: Rect,
    #[child]
    outside: Button,
}
#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: Toaster<Page>,
}
fn increment(count: &StateCell<[u32; 4]>, index: usize) {
    let mut totals = count.get_val();
    totals[index] += 1;
    count.set(totals);
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let case = Case::current();
        let theme = Theme::new(case.mode, case.style);
        if std::env::var_os("SHADCN_TOAST_MOTION").is_none() {
            theme.motion.set(MotionPolicy::Instant);
        }
        let manager = create_toast_manager();
        self.root.configure(
            ctx,
            &theme,
            ToastProviderProps {
                manager: Some(&manager),
                limit: 2,
                ..Default::default()
            },
        )?;
        self.root.width(pct(100.0)).height(pct(100.0));
        self.root
            .content
            .root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        self.root.content.outside.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Outside control",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.root.content.outside.automation_id("outside");
        self.root.portal.content.automation_id("viewport");
        let totals = StateCell::new([0; 4]);
        for (name, id, title, description, kind) in [
            (
                "toast.save",
                "save",
                "Backtest saved",
                "October replay is in your run library.",
                ToastKind::Success,
            ),
            (
                "toast.warn",
                "warning",
                "Data warning",
                "A price update arrived late.",
                ToastKind::Warning,
            ),
            (
                "toast.fail",
                "error",
                "Order rejected",
                "The session has already closed.",
                ToastKind::Error,
            ),
            (
                "toast.loading",
                "loading",
                "Importing prices",
                "Reading the history file.",
                ToastKind::Loading,
            ),
            (
                "toast.timed",
                "timed",
                "Temporary message",
                "Hover to pause.",
                ToastKind::Info,
            ),
        ] {
            let count = totals.clone();
            let notifications = manager.clone();
            ctx.register_command(
                self.id(),
                &Command::new(name, title, move |_| {
                    let mut patch = ToastUpdate {
                        title: Some(title.into()),
                        description: Some(description.into()),
                        kind: Some(kind),
                        timeout: Some(if id == "timed" {
                            ToastTimeout::After(Duration::from_millis(1300))
                        } else {
                            ToastTimeout::Persistent
                        }),
                        ..Default::default()
                    };
                    if id == "save" {
                        let count = count.clone();
                        patch.action = Some(Some(ToastActionSpec::new("Undo", move || {
                            increment(&count, 0);
                            Ok(())
                        })));
                    }
                    if id == "error" {
                        let closed = count.clone();
                        let removed = count.clone();
                        patch.on_close = Some(Some(Rc::new(move || increment(&closed, 1))));
                        patch.on_remove = Some(Some(Rc::new(move || increment(&removed, 2))));
                    }
                    if id == "timed" {
                        let count = count.clone();
                        patch.on_remove = Some(Some(Rc::new(move || increment(&count, 3))));
                    }
                    notifications.add(ToastOptions {
                        id: Some(ToastId::new(id)),
                        content: patch,
                    });
                    Ok(())
                }),
            )?;
        }
        let loading = manager.clone();
        ctx.register_command(
            self.id(),
            &Command::new("toast.loaded", "Finish importing", move |_| {
                loading.update(
                    &ToastId::new("loading"),
                    ToastUpdate {
                        kind: Some(ToastKind::Success),
                        title: Some("Prices imported".into()),
                        ..Default::default()
                    },
                );
                Ok(())
            }),
        )?;
        let updates = manager.clone();
        ctx.register_command(self.id(),&Command::new("toast.update","Update notification",move |_| {
            updates.update(&ToastId::new("warning"),ToastUpdate {
                description:Some("Three price updates arrived late. Verify the historical data before running the backtest again.".into()),
                ..Default::default()
            });
            Ok(())
        }))?;
        ctx.register_command(
            self.id(),
            &Command::new("toast.clear", "Clear notifications", move |_| {
                manager.close_all();
                Ok(())
            }),
        )?;
        let report = State::new(String::new());
        self.root.automation_id("page").semantic_value(&report);
        let context = self.root.context();
        ctx.register_command(
            self.id(),
            &Command::new("toast.read", "Read notification state", move |_| {
                let entries: Vec<_> = context
                    .entries()?
                    .into_iter()
                    .filter(|entry| entry.phase != ToastPhase::Ending && !entry.limited)
                    .map(|entry| entry.id.to_string())
                    .collect();
                report.set(json!({"ids":entries,"counts":totals.get_val()}).to_string());
                Ok(())
            }),
        )?;
        Ok(())
    }
}
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.invoke_command("toast.read").await?;
    let state = ui.find_by_id("page").await?.snapshot().await?;
    match state.value {
        Some(AutomationValue::Text(text)) => Ok(serde_json::from_str(&text)?),
        _ => anyhow::bail!("Missing Toast report"),
    }
}
async fn save(
    ui: &UiAutomation,
    states: &mut Vec<Value>,
    phase: &str,
    capture: bool,
) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    let report = read(ui).await?;
    let tree = ui.semantics_snapshot().await?;
    let bounds = |id: &str| -> anyhow::Result<Value> {
        let bounds = tree
            .unique_node_by_automation_id(id)
            .ok_or_else(|| anyhow::anyhow!("Missing {id}"))?
            .bounds;
        Ok(json!({"x":bounds.x,"y":bounds.y,"width":bounds.width,"height":bounds.height}))
    };
    let mut boxes = serde_json::Map::new();
    for id in report["ids"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
    {
        boxes.insert(id.to_owned(), bounds(&format!("toast-{id}"))?);
    }
    let focus = tree
        .nodes
        .iter()
        .find(|node| node.focused)
        .and_then(|node| node.automation_id.as_deref());
    let snapshot =
        json!({"phase":phase,"boxes":boxes,"viewport":bounds("viewport")?,"focus":focus});
    states.push(snapshot.clone());
    if capture {
        let path = format!(
            "artifacts/native-toast-{}-{phase}.png",
            Case::current().name
        );
        ui.screenshot_full().await?.save(path)?;
    }
    Ok(snapshot)
}
async fn verify(ui: UiAutomation) -> anyhow::Result<()> {
    let mut states = Vec::new();
    ui.invoke_command("toast.save").await?;
    ui.wait_for_id("toast-save").visible().await?;
    save(&ui, &mut states, "single", true).await?;
    ui.invoke_command("toast.warn").await?;
    ui.invoke_command("toast.fail").await?;
    ui.wait_for_id("toast-error").visible().await?;
    let collapsed = save(&ui, &mut states, "collapsed", true).await?;
    anyhow::ensure!(collapsed["boxes"]["save"].is_null(), "Limit failed");
    let top = ui.find_by_id("toast-error").await?.snapshot().await?.bounds;
    ui.move_mouse((top.x + 50.0, top.y + top.height / 2.0))
        .await?;
    let expanded = save(&ui, &mut states, "expanded", true).await?;
    anyhow::ensure!(
        expanded["boxes"]["warning"]["y"].as_f64().unwrap() + 30.0
            < collapsed["boxes"]["warning"]["y"].as_f64().unwrap(),
        "Hover did not expand: {expanded}"
    );
    ui.invoke_command("toast.update").await?;
    save(&ui, &mut states, "updated", true).await?;
    ui.find(AutomationSelector::by_id("toast-close").within("toast-error"))
        .await?
        .click()
        .await?;
    ui.wait_for_id_absent("toast-error").await?;
    ui.find_by_id("outside").await?.click().await?;
    ui.move_mouse((4.0, 4.0)).await?;
    let promoted = save(&ui, &mut states, "promoted", true).await?;
    anyhow::ensure!(
        promoted["boxes"]["save"].is_object() && read(&ui).await?["counts"] == json!([0, 1, 1, 0])
    );
    ui.press_key(Key::Named(NamedKey::F6)).await?;
    anyhow::ensure!(save(&ui, &mut states, "keyboard", false).await?["focus"] == "viewport");
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    anyhow::ensure!(
        ui.find_by_id("outside").await?.snapshot().await?.focused,
        "Focus did not return"
    );
    let warning = ui
        .find_by_id("toast-warning")
        .await?
        .snapshot()
        .await?
        .bounds;
    ui.move_mouse((warning.x + 50.0, warning.y + warning.height / 2.0))
        .await?;
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    ui.find(AutomationSelector::by_id("toast-action").within("toast-save"))
        .await?
        .click()
        .await?;
    anyhow::ensure!(read(&ui).await?["counts"] == json!([1, 1, 1, 0]));
    ui.find_by_id("outside").await?.click().await?;
    ui.move_mouse((4.0, 4.0)).await?;
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    let warning = ui
        .find_by_id("toast-warning")
        .await?
        .snapshot()
        .await?
        .bounds;
    let y = warning.y + warning.height / 2.0;
    ui.move_mouse((warning.x + 72.0, y)).await?;
    ui.mouse_down(MouseButton::Left).await?;
    for dx in [90.0, 116.0, 136.0, 158.0] {
        ui.move_mouse((warning.x + dx, y)).await?;
    }
    ui.mouse_up(MouseButton::Left).await?;
    ui.wait_for_id_absent("toast-warning").await?;
    ui.move_mouse((4.0, 4.0)).await?;
    anyhow::ensure!(save(&ui, &mut states, "swiped", true).await?["boxes"]["save"].is_object());
    ui.find_by_id("toast-save").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    ui.wait_for_id_absent("toast-save").await?;
    anyhow::ensure!(
        save(&ui, &mut states, "empty", false).await?["focus"] == "outside",
        "Closing the final focused toast did not return focus"
    );
    if Case::current().name == "nova-light-820" {
        if std::env::var_os("SHADCN_TOAST_MOTION").is_some() {
            ui.invoke_command("toast.loading").await?;
            ui.wait_for_id("toast-loading").visible().await?;
            anyhow::ensure!(
                ui.wait_until_idle(Duration::from_millis(750))
                    .await
                    .is_err(),
                "Visible loading icon did not keep rotating"
            );
            ui.invoke_command("toast.loaded").await?;
            ui.wait_until_idle(Duration::from_secs(5)).await?;
            ui.invoke_command("toast.clear").await?;
            ui.wait_for_id_absent("toast-loading").await?;
        }
        ui.invoke_command("toast.timed").await?;
        let timed = ui
            .wait_for_id("toast-timed")
            .visible()
            .await?
            .snapshot()
            .await?
            .bounds;
        ui.move_mouse((timed.x + 50.0, timed.y + timed.height / 2.0))
            .await?;
        anyhow::ensure!(
            ui.wait_for_id_absent("toast-timed")
                .timeout(Duration::from_millis(1600))
                .await
                .is_err(),
            "Hover did not pause expiry"
        );
        ui.move_mouse((4.0, 4.0)).await?;
        ui.wait_for_id_absent("toast-timed").await?;
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        anyhow::ensure!(
            read(&ui).await?["counts"] == json!([1, 1, 1, 1]),
            "Timer did not remove its row"
        );
        ui.invoke_command("toast.fail").await?;
        ui.wait_for_id("toast-error").visible().await?;
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        let bounds = ui
            .find(AutomationSelector::by_id("toast-close").within("toast-error"))
            .await?
            .snapshot()
            .await?
            .bounds;
        let center = (
            bounds.x + bounds.width / 2.0,
            bounds.y + bounds.height / 2.0,
        );
        ui.drag(center, (center.0 + 42.0, center.1), 5).await?;
        anyhow::ensure!(
            read(&ui).await?["ids"] == json!(["error"]),
            "A drag started on Close must never swipe the toast"
        );
        ui.click((bounds.x - 4.0, center.1), MouseButton::Left)
            .await?;
        ui.wait_for_id_absent("toast-error").await?;
        anyhow::ensure!(
            read(&ui).await?["counts"] == json!([1, 2, 2, 1]),
            "The extended hit area did not activate Close once"
        );
    }
    std::fs::write(
        format!("artifacts/native-toast-{}.json", Case::current().name),
        serde_json::to_vec_pretty(&states)?,
    )?;
    println!("{}: {} stable states", Case::current().name, states.len());
    Ok(())
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let case = Case::current();
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Toast".into(),
        width: case.width,
        height: 560,
        pixel_align: true,
        base_color: Tokens::neutral(case.mode).background,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-toast").step("Use native Toast", verify),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
