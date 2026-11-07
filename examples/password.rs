//! Actual native password windows against the independent official Input reference.
use gfx_ui_shadcn::{
    form::{FieldProps, Form},
    gfx_ui::{
        self, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Ime, Key, ModifiersState, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        var::State,
    },
    input::{Input, InputEvents, InputProps, InputState},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{cell::RefCell, rc::Rc, time::Duration};
fn choice() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_PASSWORD_CASE").unwrap_or_else(|_| "family".into()),
    )
}
fn spec() -> anyhow::Result<Value> {
    let (_, _, name) = choice();
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("../tests/fixtures/password-cases.json"))?;
    cases
        .into_iter()
        .find(|case| case["name"] == name)
        .ok_or_else(|| anyhow::anyhow!("Unknown password case {name}"))
}
#[component(hierarchy:root {form {input} status},prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    input: Input,
    #[child]
    status: Rect,
    #[default(InputState::default())]
    state: InputState,
    #[default(Rc::new(RefCell::new(Vec::new())))]
    events: Rc<RefCell<Vec<String>>>,
    #[default(State::new(String::new()))]
    status_value: State<String>,
}
impl Scene {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let text = self.input.root.text.get_buffer().lines[0].text().to_owned();
        let range = self.input.root.text.selection_handle().get();
        let anchor = range.anchor().unwrap_or_default().index.min(text.len());
        let active = range.active().unwrap_or_default().index.min(text.len());
        self.status_value.set_if_changed(json!({
            "value":*self.state.value.get_ref(), "dom_value":text,
            "hidden":self.state.obscured.get_val(),
            "selection":[text[..anchor.min(active)].encode_utf16().count(),text[..anchor.max(active)].encode_utf16().count(),if anchor<=active {"forward"}else{"backward"}],
            "events":*self.events.borrow(), "entries":self.form.context().data(ctx)?.entries,
        }).to_string());
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, _) = choice();
        let source = spec()?;
        let theme = Theme::new(
            if mode == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if style == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        self.state = InputState::password(source["value"].as_str().unwrap());
        self.state
            .disabled
            .set(source["disabled"].as_bool().unwrap_or(false));
        self.state
            .read_only
            .set(source["readOnly"].as_bool().unwrap_or(false));
        self.state
            .required
            .set(source["required"].as_bool().unwrap_or(false));
        self.root
            .display(gfx_ui::lib::taffy::Display::Block)
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background)
            .automation_id("page");
        self.root.interaction_handle().set_focus_target(true);
        self.form
            .display(gfx_ui::lib::taffy::Display::Block)
            .width(pct(100.))
            .height(pct(100.));
        let events = self.events.clone();
        self.input.configure(
            ctx,
            &theme,
            &self.state,
            InputProps {
                accessible_name: "Password",
                ..Default::default()
            },
            InputEvents::new(move |event| {
                events.borrow_mut().push(event.value.to_owned());
                Ok(())
            }),
        )?;
        self.input
            .position(absolute())
            .inset_left(px(32.))
            .inset_top(px(48.))
            .width(px(320.))
            .automation_id("password");
        self.form.context().bind(
            ctx,
            self.input.as_ref(),
            FieldProps {
                name: Some("credential"),
            },
        )?;
        self.status
            .position(absolute())
            .width(px(1.))
            .height(px(1.))
            .color(gfx_ui::Color::TRANSPARENT)
            .automation_id("status")
            .semantic_value(&self.status_value);
        let state = self.state.clone();
        let toggle = Command::new(
            "password.toggle",
            "Toggle password presentation",
            move |_| {
                state.obscured.set(!state.obscured.get_val());
                Ok(())
            },
        );
        let form = self.form.context();
        let state = self.state.clone();
        let reset = Command::new(
            "password.reset",
            "Clear the password form draft",
            move |event| {
                state.default_value.set(String::new());
                form.reset(event)?;
                Ok(())
            },
        );
        let selection = self.input.root.text.selection_handle();
        let start = Command::new(
            "password.start",
            "Match official explicit start selection",
            move |_| {
                selection.collapse_to_start();
                Ok(())
            },
        );
        let owner = self.root.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            ctx.register_command(owner, &toggle)?;
            ctx.register_command(owner, &reset)?;
            ctx.register_command(owner, &start)?;
            Ok(())
        });
        Ok(())
    }
}
async fn key(ui: &UiAutomation, key: NamedKey, modifiers: ModifiersState) -> anyhow::Result<()> {
    ui.set_modifiers(modifiers).await?;
    ui.press_key(Key::Named(key)).await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    Ok(())
}
async fn history(ui: &UiAutomation, redo: bool) -> anyhow::Result<()> {
    ui.set_modifiers(if redo {
        ModifiersState::CONTROL | ModifiersState::SHIFT
    } else {
        ModifiersState::CONTROL
    })
    .await?;
    ui.press_key(Key::Character("z".into())).await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    Ok(())
}
async fn reading(ui: &UiAutomation) -> anyhow::Result<Value> {
    // Focused inputs deliberately retain a blinking caret; an idle-animation wait would never
    // finish. The automation snapshot settles the current transaction without stopping motion.
    let snapshot = ui.semantics_snapshot().await?;
    let status = snapshot
        .unique_node_by_automation_id("status")
        .ok_or_else(|| anyhow::anyhow!("Missing password status"))?;
    let Some(AutomationValue::Text(text)) = &status.value else {
        anyhow::bail!("Missing password state")
    };
    let mut data: Value = serde_json::from_str(text)?;
    let field = snapshot
        .unique_node_by_automation_id("password")
        .ok_or_else(|| anyhow::anyhow!("Missing password field"))?;
    data["box"] = json!({"x":field.bounds.x,"y":field.bounds.y,"width":field.bounds.width,"height":field.bounds.height});
    data["focused"] = json!(field.focused);
    data["disabled"] = json!(field.disabled);
    data["read_only"] = json!(field.read_only);
    data["protected"] = json!(field.protected);
    data["value_settable"] = json!(field.value_settable);
    data["accessible_value"] = json!(match &field.value {
        Some(AutomationValue::Text(value)) => Some(value),
        _ => None,
    });
    data["id"] = json!(format!("{:?}", field.id));
    let copy_enabled = ui.invoke_command("edit.copy").await.is_ok();
    let cut_enabled = ui.invoke_command("edit.cut").await.is_ok();
    data["copy_enabled"] = json!(copy_enabled);
    data["cut_enabled"] = json!(cut_enabled);
    // Every reference phase is hidden or has no exportable range. These invocations never
    // write the clipboard; a wrong availability bit is caught even when the action is a no-op.
    anyhow::ensure!(
        !copy_enabled && !cut_enabled,
        "Copy/Cut must be unavailable for a concealed or empty selection"
    );
    Ok(data)
}
async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, name) = choice();
    let source = spec()?;
    let prefix = format!("artifacts/native-password-{style}-{mode}-{name}");
    ui.wait_for_id("password").visible().await?;
    ui.find_by_id("page").await?.focus().await?;
    ui.move_mouse((580., 220.)).await?;
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    let picture = format!("{prefix}.png");
    ui.screenshot_full().await?.save(&picture)?;
    if !source["disabled"].as_bool().unwrap_or(false) {
        ui.find_by_id("password").await?.focus().await?;
        // The source capture explicitly selects offset zero after focusing enabled controls,
        // including readonly inputs. Disabled controls retain their natural initial end.
        ui.invoke_command("password.start").await?;
        key(&ui, NamedKey::Home, ModifiersState::empty()).await?;
    }
    let mut phases = vec![json!({"op":"initial","state":reading(&ui).await?})];
    let mut arrows = Vec::new();
    if !source["disabled"].as_bool().unwrap_or(false) {
        for _ in 0..(source["value"].as_str().unwrap().encode_utf16().count() + 2).min(20) {
            key(&ui, NamedKey::ArrowRight, ModifiersState::empty()).await?;
            arrows.push(reading(&ui).await?["selection"].clone());
        }
        key(&ui, NamedKey::Home, ModifiersState::empty()).await?;
        key(&ui, NamedKey::ArrowRight, ModifiersState::CONTROL).await?;
        phases.push(json!({"op":"word-right","state":reading(&ui).await?}));
    }
    ui.invoke_command("password.toggle").await?;
    phases.push(json!({"op":"revealed","state":reading(&ui).await?}));
    if source["readOnly"].as_bool().unwrap_or(false) {
        key(&ui, NamedKey::Home, ModifiersState::empty()).await?;
        key(&ui, NamedKey::ArrowRight, ModifiersState::empty()).await?;
        phases.push(json!({"op":"revealed-navigation","state":reading(&ui).await?}));
    }
    ui.invoke_command("password.toggle").await?;
    phases.push(json!({"op":"concealed","state":reading(&ui).await?}));
    if !source["disabled"].as_bool().unwrap_or(false) {
        ui.set_modifiers(ModifiersState::CONTROL).await?;
        ui.press_key(Key::Character("a".into())).await?;
        ui.set_modifiers(ModifiersState::empty()).await?;
        phases.push(json!({"op":"select-all","state":reading(&ui).await?}));
        key(&ui, NamedKey::End, ModifiersState::empty()).await?;
        key(&ui, NamedKey::Backspace, ModifiersState::empty()).await?;
        phases.push(json!({"op":"backspace","state":reading(&ui).await?}));
        key(&ui, NamedKey::Backspace, ModifiersState::empty()).await?;
        phases.push(json!({"op":"backspace-again","state":reading(&ui).await?}));
        history(&ui, false).await?;
        phases.push(json!({"op":"undo","state":reading(&ui).await?}));
        history(&ui, false).await?;
        phases.push(json!({"op":"undo-again","state":reading(&ui).await?}));
    }
    let reference: Value =
        serde_json::from_str(include_str!("../tests/fixtures/password-browser.json"))?;
    let scene = reference["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["style"] == style && row["mode"] == mode && row["name"] == name)
        .unwrap();
    let mut hits = Vec::new();
    for point in scene["hits"].as_array().unwrap() {
        key(&ui, NamedKey::Home, ModifiersState::empty()).await?;
        ui.click(
            (
                point["x"].as_f64().unwrap() as f32,
                point["y"].as_f64().unwrap() as f32,
            ),
            MouseButton::Left,
        )
        .await?;
        hits.push(
            json!({"x":point["x"],"y":point["y"],"selection":reading(&ui).await?["selection"]}),
        );
    }
    let mut extensions = Vec::new();
    if !source["disabled"].as_bool().unwrap_or(false)
        && !source["readOnly"].as_bool().unwrap_or(false)
    {
        ui.invoke_command("password.reset").await?;
        ui.ime(Ime::Preedit("秘密".into(), Some((6, 6)))).await?;
        let preedit = reading(&ui).await?;
        anyhow::ensure!(
            preedit["value"] == ""
                && preedit["dom_value"] == "秘密"
                && preedit["accessible_value"] == "••",
            "IME preview must stay protected"
        );
        extensions.push(json!({"op":"preedit-after-reset","state":preedit}));
        ui.invoke_command("password.reset").await?;
        let cleared = reading(&ui).await?;
        anyhow::ensure!(
            cleared["dom_value"] == "" && cleared["accessible_value"] == "",
            "reset must clear hidden preedit"
        );
        extensions.push(json!({"op":"same-value-reset","state":cleared}));
        history(&ui, false).await?;
        let after_undo = reading(&ui).await?;
        anyhow::ensure!(
            after_undo["dom_value"] == "" && after_undo["value"] == "",
            "Undo must not restore a reset password"
        );
        extensions.push(json!({"op":"undo-after-reset","state":after_undo}));
    }
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_vec_pretty(&json!({
            "capture_completed":true,"capture_id":std::env::var("SHADCN_CAPTURE_ID").unwrap_or_else(|_|"manual-run".into()),"full_component_parity":false,"style":style,"mode":mode,"name":name,
            "arrows":arrows,"phases":phases,"hits":hits,"extensions":extensions,"picture":picture,
            "reference_sha256":format!("{:x}",Sha256::digest(include_bytes!("../tests/fixtures/password-browser.json"))),
            "optical_none_reference_sha256":format!("{:x}",Sha256::digest(include_bytes!("../tests/fixtures/password-browser-optical-none.json"))),
            "native_executable_sha256":format!("{:x}",Sha256::digest(std::fs::read(std::env::current_exe()?)?)),
        }))?,
    )?;
    Ok(())
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native password Input".into(),
        width: 600,
        height: 240,
        pixel_align: false,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("password-input").step("Native password editing", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
