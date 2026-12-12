//! Actual native HTML-select recipe paint and keyboard actions, driven by official-source cases.
#[path = "support/native_select_direction.rs"]
mod direction;
#[path = "support/native_select_fixture.rs"]
mod fixture;
#[path = "support/native_select_listbox.rs"]
mod listbox;
#[path = "support/native_select_long.rs"]
mod long;
#[path = "support/native_select_placement.rs"]
mod placement;
#[path = "support/native_select_popup.rs"]
mod popup;
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, WidgetInit},
        input::{Key, ModifiersState, NamedKey},
        macros::{app, component},
        semantics::AutomationValue,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
fn selection() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_NATIVE_SELECT").unwrap_or_else(|_| "single-default".into()),
    )
}
#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: LayoutDirectionProvider<fixture::Case>,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, name) = selection();
        let cases: Value =
            serde_json::from_str(include_str!("../tests/fixtures/native-select-cases.json"))?;
        let popup = popup::scene()?;
        let listbox = listbox::scene()?;
        let spec = popup
            .as_ref()
            .or(listbox.as_ref())
            .map(|r| &r["spec"])
            .or_else(|| cases.as_array().unwrap().iter().find(|c| c["name"] == name))
            .ok_or_else(|| anyhow::anyhow!("Unknown native select case {name}"))?;
        let long_font = long::font()?;
        let long_case = long_font.map(|_| long::case(spec));
        let spec = long_case.as_ref().unwrap_or(spec);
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
        let capture_direction = direction::profile()?;
        let authored_direction =
            capture_direction.or_else(|| (spec["dir"] == "rtl").then_some(LayoutDirection::Rtl));
        if let Some(direction) = authored_direction {
            self.root.configure(ctx, direction)?;
        }
        let case = &mut self.root.root;
        case.root
            .surface_mut()
            .color(theme.tokens.get_val().background);
        case.configure(ctx, &theme, spec)?;
        if let Some(font) = long_font {
            long::set_font(ctx, &case.select, font)?;
            long::place(&mut case.select)?;
        } else if let Some((_, top)) = placement::edge()? {
            placement::place(&mut case.select, top);
        } else if authored_direction.is_some() {
            placement::place(&mut case.select, 24.);
        }
        if capture_direction.is_some() {
            use gfx_ui::{layout::StyleExt, prelude::px};
            case.select.width(px(204.));
        }
        if popup.is_some() {
            let changes = case.popup_mutations.clone();
            case.root
                .surface_mut()
                .on_set_value_requested(ctx, move |event| {
                    let AutomationValue::Text(op) = &event.event.value else {
                        anyhow::bail!("Expected fixture mutation name");
                    };
                    let change = changes
                        .borrow()
                        .get(op)
                        .cloned()
                        .ok_or_else(|| anyhow::anyhow!("Unknown fixture mutation {op}"))?;
                    change()
                });
            use gfx_ui::build::Widget;
            use gfx_ui::layout::StyleExt;
            use gfx_ui::prelude::*;
            case.root
                .handle()
                .push_with::<gfx_ui::elements::Rect, _>(|sink, _| {
                    // Programmatic focus transfer exercises real Blurred delivery without adding ink.
                    sink.position(absolute())
                        .inset_left(px(700.))
                        .inset_top(px(400.))
                        .width(px(1.))
                        .height(px(1.))
                        .automation_id("focus-sink");
                    sink.interaction_handle().set_focus_target(true);
                    sink.interaction_handle().set_tab_stop(false);
                    Ok(())
                })?;
        }
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    let node = ui.find_by_id("case").await?.snapshot().await?;
    let Some(AutomationValue::Text(value)) = node.value else {
        anyhow::bail!("Missing native select state")
    };
    let mut value: Value = serde_json::from_str(&value)?;
    let control = ui.find_by_id("select").await?.snapshot().await?;
    value["focused"] = json!(control.focused);
    value["open"] = json!(control.expanded.unwrap_or(false));
    value["wrapper"] = json!({"box":{"x":control.bounds.x,"y":control.bounds.y,"width":control.bounds.width,"height":control.bounds.height}});
    Ok(value)
}
fn parse_key(chord: &str) -> (Key, ModifiersState) {
    let mut parts = chord.rsplit('+');
    let key = parts.next().unwrap();
    let mut modifiers = ModifiersState::empty();
    for modifier in parts {
        modifiers |= match modifier {
            "Control" => ModifiersState::CONTROL,
            "Shift" => ModifiersState::SHIFT,
            "Alt" => ModifiersState::ALT,
            _ => ModifiersState::empty(),
        };
    }
    let named = match key {
        "Tab" => Some(NamedKey::Tab),
        "ArrowDown" => Some(NamedKey::ArrowDown),
        "ArrowUp" => Some(NamedKey::ArrowUp),
        "ArrowLeft" => Some(NamedKey::ArrowLeft),
        "ArrowRight" => Some(NamedKey::ArrowRight),
        "Home" => Some(NamedKey::Home),
        "End" => Some(NamedKey::End),
        "PageUp" => Some(NamedKey::PageUp),
        "PageDown" => Some(NamedKey::PageDown),
        "Enter" => Some(NamedKey::Enter),
        "Escape" => Some(NamedKey::Escape),
        "F4" => Some(NamedKey::F4),
        "Space" => Some(NamedKey::Space),
        _ => None,
    };
    (
        named.map_or_else(|| Key::Character(key.into()), Key::Named),
        modifiers,
    )
}
async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    if let Some(direction) = direction::profile()? {
        return direction::capture(&ui, direction).await;
    }
    if let Some(font) = long::font()? {
        return long::capture(&ui, font).await;
    }
    if let Some((edge, _)) = placement::edge()? {
        return placement::capture(&ui, edge).await;
    }
    if let Some(scene) = popup::scene()? {
        return popup::capture(&ui, &scene).await;
    }
    if let Some(scene) = listbox::scene()? {
        return listbox::capture(&ui, &scene).await;
    }
    let (style, mode, name) = selection();
    let prefix = format!("artifacts/native-html-select-{style}-{mode}-{name}");
    ui.wait_for_id("select").visible().await?;
    ui.move_mouse((740., 520.)).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let mut phases = Vec::new();
    for op in ["initial", "hover", "focus"] {
        if op == "hover" {
            let b = ui.find_by_id("select").await?.snapshot().await?.bounds;
            ui.move_mouse((b.x + b.width / 2., b.y + b.height / 2.))
                .await?;
        }
        if op == "focus" {
            ui.move_mouse((740., 520.)).await?;
            ui.press_key(Key::Named(NamedKey::Tab)).await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let frame = format!("{prefix}-{op}.png");
        ui.screenshot_full().await?.save(&frame)?;
        phases.push(json!({"op":op,"frame":frame,"state":read(&ui).await?}));
    }
    let mut keyboard = vec![json!({"op":"initial-after-tab","state":read(&ui).await?})];
    if std::env::var_os("SHADCN_NATIVE_KEYS").is_some() {
        for op in [
            "ArrowDown",
            "ArrowUp",
            "Home",
            "End",
            "PageUp",
            "PageDown",
            "b",
            "b",
            "a",
            "Shift+ArrowDown",
            "Control+ArrowDown",
            "Control+Space",
            "ArrowUp",
        ] {
            let (key, modifiers) = parse_key(op);
            ui.set_modifiers(modifiers).await?;
            ui.press_key(key).await?;
            ui.set_modifiers(ModifiersState::empty()).await?;
            ui.wait_until_idle(Duration::from_secs(3)).await?;
            keyboard.push(json!({"op":op,"state":read(&ui).await?}));
        }
        ui.screenshot_full()
            .await?
            .save(format!("{prefix}-keyboard.png"))?;
    }
    let mut pointer = Vec::new();
    if std::env::var_os("SHADCN_NATIVE_POINTER").is_some() {
        let control = ui.find_by_id("select").await?;
        let b = control.snapshot().await?.bounds;
        ui.click(
            (b.x + b.width / 2., b.y + b.height / 2.),
            gfx_ui::input::MouseButton::Left,
        )
        .await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.wait_for_id("b").visible().await?;
        let b = ui.find_by_id("b").await?.snapshot().await?;
        let id = b.id;
        ui.screenshot_full()
            .await?
            .save(format!("{prefix}-open.png"))?;
        pointer.push(json!({"op":"open","state":read(&ui).await?}));
        ui.click(
            (
                b.bounds.x + b.bounds.width / 2.,
                b.bounds.y + b.bounds.height / 2.,
            ),
            gfx_ui::input::MouseButton::Left,
        )
        .await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let chosen = read(&ui).await?;
        anyhow::ensure!(
            chosen["value"] == "b" && chosen["open"] == false && chosen["focused"] == true,
            "Native option pointer commit must choose b, close, and retain select focus"
        );
        pointer.push(json!({"op":"choose-b","state":chosen}));
        let b = control.snapshot().await?.bounds;
        ui.click(
            (b.x + b.width / 2., b.y + b.height / 2.),
            gfx_ui::input::MouseButton::Left,
        )
        .await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        anyhow::ensure!(
            ui.find_by_id("b").await?.snapshot().await?.id == id,
            "Opening must retain the original option node"
        );
        ui.press_key(Key::Named(NamedKey::Escape)).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        pointer
            .push(json!({"op":"reopen-escape","same_option_node":true,"state":read(&ui).await?}));
    }
    let scroll = if std::env::var_os("SHADCN_NATIVE_SCROLL").is_some() {
        capture_scroll(&ui).await?
    } else {
        Vec::new()
    };
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"name":name,"case_sha256":format!("{:x}",Sha256::digest(include_bytes!("../tests/fixtures/native-select-cases.json"))),"phases":phases,"keyboard":keyboard,"pointer":pointer,"scroll":scroll,"all_assertions_completed":true,"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
// A real window drives element-targeted and routed pointer wheel input over retained rows.
async fn capture_scroll(ui: &UiAutomation) -> anyhow::Result<Vec<Value>> {
    anyhow::ensure!(
        selection() == ("nova".into(), "light".into(), "multiple".into()),
        "scroll capture uses the corresponding three-option reference"
    );
    let oracle: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/native-select-scroll-browser.json"
    ))?;
    let phases = oracle["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["spec"]["name"] == "short")
        .unwrap()["phases"]
        .as_array()
        .unwrap();
    let mut reports = Vec::new();
    let id = ui.find_by_id("a").await?.snapshot().await?.id;
    ui.press_key(Key::Named(NamedKey::End)).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let selection_before = read(ui).await?;
    for (op, reference) in [
        ("end", "End"),
        ("element-wheel-up", "scroll-0"),
        ("element-wheel-step", "scroll-12"),
        ("element-wheel-end", "scroll-10000"),
        ("wheel-up", "scroll-0"),
        ("wheel-down", "scroll-10000"),
    ] {
        let control = ui.find_by_id("select").await?;
        match op {
            "element-wheel-up" => control.scroll(0., 100.).await?,
            "element-wheel-step" => control.scroll(0., -0.3).await?,
            "element-wheel-end" => control.scroll(0., -10000.).await?,
            "wheel-up" | "wheel-down" => {
                let b = control.snapshot().await?.bounds;
                // The icon/right-padding area must route scrolling through the control too.
                ui.move_mouse((b.x + b.width - 5., b.y + b.height * 0.5))
                    .await?;
                ui.scroll(0., if op == "wheel-up" { 1. } else { -1. })
                    .await?;
            }
            _ => {}
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let expected = &phases.iter().find(|p| p["op"] == reference).unwrap()["state"];
        let node = ui.find_by_id("a").await?.snapshot().await?;
        let bounds = control.snapshot().await?.bounds;
        let top = node.bounds.y - bounds.y;
        let expected_top = expected["rows"][0]["top"].as_f64().unwrap();
        anyhow::ensure!(
            (f64::from(top) - expected_top).abs() < 0.03,
            "{op} row position: {top}, browser {expected_top}"
        );
        anyhow::ensure!(node.id == id, "scrolling remounted an option");
        let state = read(ui).await?;
        anyhow::ensure!(
            state["value"] == selection_before["value"]
                && state["events"] == selection_before["events"],
            "scrolling changed selection or emitted input/change"
        );
        reports.push(json!({"op":op,"top":top,"browser_top":expected_top,"same_option_node":true,"state":state}));
        ui.screenshot_full()
            .await?
            .save(format!("artifacts/native-select-scroll-{op}.png"))?;
    }
    Ok(reports)
}
fn main() -> anyhow::Result<()> {
    let (width, height) = if long::font()?.is_some() {
        long::VIEWPORT
    } else if placement::edge()?.is_some() || direction::profile()?.is_some() {
        placement::VIEWPORT
    } else {
        (760, 540)
    };
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native HTML Select".into(),
        width,
        height,
        default_font: Some(FONT_FAMILY),
        pixel_align: true,
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-html-select")
                .step("actual native HTML select paint and keys", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
