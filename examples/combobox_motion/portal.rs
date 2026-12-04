use super::*;
use gfx_ui::Command;
use gfx_ui_shadcn::combobox::{ComboboxInputProps, ComboboxTrigger, ComboboxTriggerProps};
use serde_json::Value;
use std::cell::Cell;

#[component(hierarchy:root {combo trigger})]
struct PortalScene {
    #[child]
    root: Rect,
    #[child]
    combo: Combobox,
    #[child]
    trigger: ComboboxTrigger,
}

#[component(hierarchy:root {editor list})]
struct PortalBody {
    #[child]
    root: Rect,
    #[child]
    editor: ComboboxInput,
    #[child]
    list: ComboboxList,
}

impl WidgetInit for PortalScene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let theme = Theme::default();
        theme.provide_window_text_style(ctx)?;
        let sample = State::new(String::new());
        let completion = State::new(Vec::<bool>::new());
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background)
            .automation_id("portal-sample")
            .semantic_value(&sample);
        let state = ComboboxState::multiple_values(vec![]);
        let state = if manual_unmount() {
            state.with_manual_unmount()
        } else {
            state
        };
        let rows = ["Apple", "Banana", "Cherry"];
        let items = State::new(rows.map(str::to_owned).into());
        let notify = completion.clone();
        self.combo.configure(
            ctx,
            &state,
            ComboboxEvents {
                on_open_change_complete: Some(Rc::new(move |open| {
                    let mut updated = notify.get_ref().clone();
                    updated.push(open);
                    notify.set(updated);
                    Ok(())
                })),
                ..Default::default()
            },
            Some(&items),
            Some("en-US"),
        )?;
        let combo = self.combo.context();
        self.trigger.configure(
            ctx,
            &theme,
            &combo,
            ComboboxTriggerProps {
                accessible_name: Some("Fruit"),
                ..Default::default()
            },
        )?;
        let trigger = self.trigger.root_mut();
        trigger
            .position(absolute())
            .inset_left(px(390.))
            .inset_top(px(280.))
            .width(px(57.))
            .height(px(36.))
            .automation_id("trigger");

        let popup_id = Rc::new(Cell::new(None));
        let input_id = Rc::new(Cell::new(None));
        let popup_observer = popup_id.clone();
        let input_observer = input_id.clone();
        let popup_theme = theme.clone();
        self.combo.set_content::<PortalBody, _>(
            ctx,
            &theme,
            Default::default(),
            move |popup, ctx, combo| {
                popup_observer.set(Some(popup.popup_id()));
                let body = popup.body_mut();
                body.root.flex_direction(flex_column());
                body.editor.configure(
                    ctx,
                    &popup_theme,
                    combo,
                    ComboboxInputProps {
                        show_trigger: false,
                        ..Default::default()
                    },
                )?;
                input_observer.set(Some(body.editor.editor_mut().id()));
                body.editor.editor_mut().automation_id("editor");
                populate(ctx, &popup_theme, combo, &mut body.list, rows)
            },
        )?;
        let trigger_id = trigger.id();
        let scope = self.root.id();
        let opened = state.open.clone();
        let query = state.input_value.clone();
        let commands = [
            Command::new("portal-motion.sample", "Read portal motion state", {
                let popup_id = popup_id.clone();
                move |event| {
                    let focus = event.focused_element();
                    let editor = input_id.get();
                    let ctx = event.build_context()?;
                    let mounted = popup_id.get().is_some_and(|id| ctx.tree.has_node(id));
                    let result = serde_json::json!({
                        "editor": mounted.then(|| query.get_ref().clone()),
                        "focus": match focus {
                            Some(id) if Some(id) == editor => Some("editor"),
                            Some(id) if id == trigger_id => Some("trigger"),
                            _ => None,
                        },
                        "mounted": mounted,
                        "expanded": opened.get_val(),
                        "completions": *completion.get_ref(),
                    });
                    sample.set(result.to_string());
                    Ok(())
                }
            }),
            Command::new("portal-motion.unmount", "Release the popup", move |_| {
                combo.unmount()
            }),
            track_command(
                "portal-motion.hold",
                "Hold exit at 40 ms",
                popup_id.clone(),
                false,
            ),
            track_command("portal-motion.finish", "Complete exit", popup_id, true),
        ];
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            for command in &commands {
                ctx.register_command(scope, command)?;
            }
            Ok(())
        });
        Ok(())
    }
}

fn track_command(
    name: &str,
    label: &str,
    popup_id: Rc<Cell<Option<gfx_ui::ids::ElementId>>>,
    finish: bool,
) -> Command {
    Command::new(name, label, move |event| {
        let ctx = event.build_context()?;
        let popup = popup_id.get().context("mounted portal animation")?;
        ctx.motion_manager.update_animations()?;
        let bindings = ctx.motion_manager.get_component_animations(&popup);
        ensure!(bindings.len() == 1, "portal owns one motion binding");
        let time = if finish {
            ctx.motion_manager.resume_animation(bindings[0]);
            100
        } else {
            ctx.motion_manager.pause_animation(bindings[0]);
            40
        };
        ctx.motion_manager
            .seek_component_animations(&popup, Duration::from_millis(time))?;
        ctx.motion_manager.update_animations()?;
        Ok(())
    })
}

async fn snapshot(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.invoke_command("portal-motion.sample").await?;
    let snapshot = ui.semantics_snapshot().await?;
    let value = snapshot
        .unique_node_by_automation_id("portal-sample")
        .and_then(|node| node.value.as_ref())
        .context("portal sample response")?;
    let AutomationValue::Text(value) = value else {
        anyhow::bail!("portal sample is not text")
    };
    Ok(serde_json::from_str(value)?)
}
async fn await_completions(ui: &UiAutomation, count: usize) -> anyhow::Result<()> {
    let start = Instant::now();
    loop {
        ui.render_frame().await?;
        let status = snapshot(ui).await?;
        if status["completions"]
            .as_array()
            .context("callback list")?
            .len()
            == count
        {
            return Ok(());
        }
        ensure!(
            start.elapsed() < Duration::from_secs(5),
            "completion {count}: {status}"
        );
    }
}

fn manual_unmount() -> bool {
    std::env::var_os("SHADCN_COMBOBOX_MANUAL_UNMOUNT").is_some()
}

async fn hold_exit(ui: &UiAutomation) -> anyhow::Result<()> {
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    ui.render_frame().await?;
    ui.invoke_command("portal-motion.hold").await?;
    ui.render_frame().await?;
    Ok(())
}

async fn verify_state(ui: &UiAutomation, expected: &Value) -> anyhow::Result<()> {
    let actual = snapshot(ui).await?;
    for key in ["editor", "focus", "expanded", "mounted", "completions"] {
        ensure!(
            actual[key] == expected[key],
            "{} {key}: {actual}, expected {}",
            expected["action"],
            expected[key]
        );
    }
    Ok(())
}

async fn replay_manual(ui: UiAutomation) -> anyhow::Result<()> {
    let source: Vec<Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/combobox-manual-unmount-browser.json"
    ))?;
    let frames = source
        .iter()
        .find(|entry| entry["mode"] == "portal")
        .and_then(|entry| entry["frames"].as_array())
        .context("manual portal frames")?;
    for expected in frames {
        let action = expected["action"]
            .as_str()
            .context("manual portal action")?;
        match action {
            "unmount-before-opening" | "unmount-again" | "unmount-while-open" => {
                ui.invoke_command("portal-motion.unmount").await?;
            }
            "filtered" => {
                ui.find_by_id("trigger").await?.click().await?;
                await_completions(&ui, 2).await?;
                ui.type_text("Ba").await?;
            }
            "exiting" => hold_exit(&ui).await?,
            "held-after-motion" => ui.invoke_command("portal-motion.finish").await?,
            "reopened-without-unmount" => ui.press_key(Key::Named(NamedKey::ArrowDown)).await?,
            "unmount-mid-animation" => {
                hold_exit(&ui).await?;
                ui.invoke_command("portal-motion.unmount").await?;
            }
            "fresh-open" => {
                ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
                await_completions(&ui, 6).await?;
                ui.type_text("Ba").await?;
            }
            _ => anyhow::bail!("unknown manual portal action {action}"),
        }
        let count = expected["completions"]
            .as_array()
            .context("official callbacks")?
            .len();
        await_completions(&ui, count).await?;
        verify_state(&ui, expected).await?;
    }
    println!("Native portal manual unmount matches nine browser focus and completion states");
    Ok(())
}

async fn replay(ui: UiAutomation) -> anyhow::Result<()> {
    if manual_unmount() {
        return replay_manual(ui).await;
    }
    let source: Vec<Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/combobox-portal-motion-browser.json"
    ))?;
    let frames = source[0]["frames"]
        .as_array()
        .context("portal browser frames")?;
    ui.find_by_id("trigger").await?.click().await?;
    await_completions(&ui, 1).await?;
    ui.type_text("Ba").await?;
    for expected in frames {
        let action = expected["action"].as_str().context("portal action")?;
        match action {
            "filtered" => ui.render_frame().await?,
            "exiting" => hold_exit(&ui).await?,
            "reopened" => {
                ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
                await_completions(&ui, 2).await?;
            }
            "unmounted" => {
                ui.press_key(Key::Named(NamedKey::Escape)).await?;
                await_completions(&ui, 3).await?;
            }
            _ => anyhow::bail!("unknown portal action {action}"),
        }
        verify_state(&ui, expected).await?;
    }
    println!("Native portal editor matches keyboard and completion focus in all four states");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct PortalDemo {
    window: Window<PortalScene>,
}

pub fn run() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Combobox portal motion replay".into(),
        width: 980,
        height: 660,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("combobox-portal-motion")
            .step("Portal keyboard and completion focus", replay),
    );
    AppRunner::new(PortalDemo { window }).run(())
}
