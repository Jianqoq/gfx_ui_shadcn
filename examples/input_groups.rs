//! Actual native composition and pointer/keyboard evidence against the pinned official source.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, ModifiersState, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        text::TextStyle,
        var::{State, StateCell},
    },
    input::{Input, InputEvents, InputProps, InputState},
    input_group::{
        InputGroup, InputGroupAddon, InputGroupAddonEvents, InputGroupAddonProps, InputGroupAlign,
        InputGroupButton, InputGroupButtonEvents, InputGroupButtonProps, InputGroupButtonSize,
        InputGroupInput, InputGroupText, InputGroupTextarea,
    },
    style::Style,
    textarea::{Textarea, TextareaEvents, TextareaProps},
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{rc::Rc, time::Duration};
const PLUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5v14M5 12h14"/></svg>"#;
fn choice() -> (String, String, Value) {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let name = std::env::var("SHADCN_GROUP_CASE").unwrap_or_else(|_| "prefix".into());
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("../tests/fixtures/input-group-cases.json")).unwrap();
    (
        style,
        mode,
        cases
            .into_iter()
            .find(|s| s["name"] == name)
            .expect("known input group scene"),
    )
}
fn align(value: &Value) -> InputGroupAlign {
    match value.as_str().unwrap_or("inline-start") {
        "inline-end" => InputGroupAlign::InlineEnd,
        "block-start" => InputGroupAlign::BlockStart,
        "block-end" => InputGroupAlign::BlockEnd,
        _ => InputGroupAlign::InlineStart,
    }
}
fn increment(value: &State<String>) -> anyhow::Result<()> {
    let n = value.get_ref().parse::<u32>()?;
    value.set((n + 1).to_string());
    Ok(())
}
#[component(hierarchy:root {copy {text}})]
struct TextAddon {
    #[child]
    root: InputGroupAddon,
    #[child]
    copy: InputGroupText,
    #[child]
    text: gfx_ui::elements::Text,
}
#[component(hierarchy:root {action})]
struct ButtonAddon {
    #[child]
    root: InputGroupAddon,
    #[child]
    action: InputGroupButton,
}
#[component(hierarchy:root {group outside count addon_count})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    group: InputGroup,
    #[child]
    outside: Button,
    #[child]
    count: Rect,
    #[child]
    addon_count: Rect,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, spec) = choice();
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
        theme
            .motion
            .set(gfx_ui::animation::VisualTransition::Instant);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        ctx.provide_text_style(
            self.id(),
            TextStyle {
                family: Some(FONT_FAMILY),
                font_size: Some(14.),
                line_height: Some(20.),
                ..Default::default()
            },
        )?;
        self.group.configure(ctx, &theme)?;
        self.group
            .width(px(spec["width"].as_f64().unwrap() as f32))
            .automation_id("group")
            .accessible_name("Example group");
        let clicks = State::new("0".to_owned());
        let addon_clicks = State::new("0".to_owned());
        self.count
            .position(absolute())
            .width(px(0.))
            .height(px(0.))
            .automation_id("counts")
            .semantic_value(&clicks);
        self.addon_count
            .position(absolute())
            .width(px(0.))
            .height(px(0.))
            .automation_id("addon-counts")
            .semantic_value(&addon_clicks);
        for part in spec["children"].as_array().unwrap() {
            let part = part.clone();
            let theme = theme.clone();
            let handle = self.group.root.handle();
            if part["type"] == "addon" {
                let clicks = clicks.clone();
                let addon_clicks = addon_clicks.clone();
                let events = InputGroupAddonEvents {
                    on_click: part["override"].as_bool().unwrap_or(false).then(|| {
                        Rc::new(
                            move |_: &mut gfx_ui::scene::event_ctx::EventCtx<
                                gfx_ui::interaction::component_event::Clicked,
                            >| increment(&addon_clicks),
                        ) as _
                    }),
                };
                if part["button"].as_bool().unwrap_or(false) {
                    handle.push_with::<ButtonAddon, _>(move |a, ctx| {
                        a.root.configure(
                            ctx,
                            &theme,
                            InputGroupAddonProps {
                                align: align(&part["align"]),
                                ..Default::default()
                            },
                            events,
                        )?;
                        a.root.automation_id(part["id"].as_str().unwrap());
                        let size = match part["size"].as_str().unwrap_or("xs") {
                            "sm" => InputGroupButtonSize::Sm,
                            "icon-xs" => InputGroupButtonSize::IconXs,
                            "icon-sm" => InputGroupButtonSize::IconSm,
                            _ => InputGroupButtonSize::Xs,
                        };
                        let icon = matches!(
                            size,
                            InputGroupButtonSize::IconXs | InputGroupButtonSize::IconSm
                        );
                        let disabled = StateCell::new(part["disabled"].as_bool().unwrap_or(false));
                        a.action.configure(
                            ctx,
                            &theme,
                            InputGroupButtonProps {
                                label: if icon { "" } else { "Send" },
                                size,
                                disabled: Some(&disabled),
                                leading_icon: icon.then_some(PLUS),
                                accessible_name: Some("Send"),
                                ..Default::default()
                            },
                            InputGroupButtonEvents::new(move |_| increment(&clicks)),
                        )?;
                        a.action.automation_id("action");
                        if part["nested"].as_bool().unwrap_or(false) {
                            a.action.root.label.automation_id("button-label");
                        }
                        Ok(())
                    })?;
                } else {
                    handle.push_with::<TextAddon, _>(move |a, ctx| {
                        a.root.configure(
                            ctx,
                            &theme,
                            InputGroupAddonProps {
                                align: align(&part["align"]),
                                ..Default::default()
                            },
                            events,
                        )?;
                        a.root.automation_id(part["id"].as_str().unwrap());
                        a.copy.configure(ctx, &theme)?;
                        a.text.text(part["text"].as_str().unwrap_or("").to_owned());
                        Ok(())
                    })?;
                }
                continue;
            }
            let state = InputState::new(part["value"].as_str().unwrap_or(""));
            state
                .disabled
                .set(part["disabled"].as_bool().unwrap_or(false));
            state
                .read_only
                .set(part["readOnly"].as_bool().unwrap_or(false));
            state
                .invalid
                .set(part["invalid"].as_bool().unwrap_or(false));
            macro_rules! mount {
                ($widget:ty,$props:ident,$events:ident) => {
                    handle.push_with::<$widget, _>(move |control, ctx| {
                        let id = part["id"].as_str().unwrap();
                        control.configure(
                            ctx,
                            &theme,
                            &state,
                            $props {
                                accessible_name: id,
                                placeholder: "Enter a value",
                            },
                            $events::default(),
                        )?;
                        control.automation_id(id);
                        Ok(())
                    })?;
                };
            }
            match (
                part["type"].as_str().unwrap(),
                part["raw"].as_bool().unwrap_or(false),
            ) {
                ("textarea", false) => {
                    mount!(InputGroupTextarea, TextareaProps, TextareaEvents);
                }
                ("textarea", true) => {
                    mount!(Textarea, TextareaProps, TextareaEvents);
                }
                (_, true) => {
                    mount!(Input, InputProps, InputEvents);
                }
                _ => {
                    mount!(InputGroupInput, InputProps, InputEvents);
                }
            }
        }
        self.outside.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Next",
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.outside
            .position(absolute())
            .inset_left(px(600.))
            .inset_top(px(400.))
            .width(px(40.))
            .height(px(24.))
            .automation_id("outside");
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct GroupApp {
    window: Window<Scene>,
}
async fn read(ui: &UiAutomation, spec: &Value) -> anyhow::Result<Value> {
    let mut focused = None;
    let mut parts = serde_json::Map::new();
    let ids = spec["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .chain(["group", "outside"])
        .chain(
            spec["children"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|p| p["button"].as_bool().unwrap_or(false))
                .map(|_| "action"),
        )
        .chain(
            spec["children"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|p| p["nested"].as_bool().unwrap_or(false))
                .map(|_| "button-label"),
        );
    for id in ids {
        let n = ui.find_by_id(id).await?.snapshot().await?;
        let b = n.bounds;
        if n.focused {
            focused = Some(id.to_owned());
        }
        parts.insert(id.to_owned(),json!({"box":{"x":b.x,"y":b.y,"width":b.width,"height":b.height},"disabled":n.disabled,"invalid":n.invalid,"readOnly":n.read_only,"value":match n.value {Some(AutomationValue::Text(v))=>Some(v),_=>None}}));
    }
    async fn count(ui: &UiAutomation, id: &str) -> anyhow::Result<u32> {
        match ui.find_by_id(id).await?.snapshot().await?.value {
            Some(AutomationValue::Text(v)) => Ok(v.parse()?),
            _ => anyhow::bail!("Missing count"),
        }
    }
    Ok(
        json!({"focused":focused,"counts":{"clicks":count(ui,"counts").await?,"addonClicks":count(ui,"addon-counts").await?},"parts":parts}),
    )
}
async fn record(
    ui: &UiAutomation,
    spec: &Value,
    prefix: &str,
    op: &str,
    phases: &mut Vec<Value>,
) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let frame = format!("{prefix}-{}.png", phases.len());
    ui.screenshot_full().await?.save(&frame)?;
    phases.push(json!({"op":op,"frame":frame,"state":read(ui,spec).await?}));
    Ok(())
}
async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, spec) = choice();
    let name = spec["name"].as_str().unwrap();
    let prefix = format!("artifacts/native-input-group-{style}-{mode}-{name}");
    ui.wait_for_id("group").visible().await?;
    ui.move_mouse((700., 500.)).await?;
    let mut phases = Vec::new();
    record(&ui, &spec, &prefix, "initial", &mut phases).await?;
    if let Some(addon) = spec["children"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["type"] == "addon")
    {
        let n = ui
            .find_by_id(addon["id"].as_str().unwrap())
            .await?
            .snapshot()
            .await?;
        let b = n.bounds;
        ui.click(
            (
                if addon["align"] == "inline-end" {
                    b.x + b.width - 1.
                } else {
                    b.x + 1.
                },
                b.y + b.height / 2.,
            ),
            MouseButton::Left,
        )
        .await?;
        record(&ui, &spec, &prefix, "addon", &mut phases).await?;
    }
    ui.find_by_id("outside").await?.click().await?;
    record(&ui, &spec, &prefix, "outside", &mut phases).await?;
    if let Some(button) = spec["children"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["button"].as_bool().unwrap_or(false))
        && !button["disabled"].as_bool().unwrap_or(false)
    {
        if button["nested"].as_bool().unwrap_or(false) {
            // A span/text label is not itself a semantic action. Click its actual bounds so
            // the native hit route resolves the owning button, as a browser pointer does.
            let b = ui
                .find_by_id("button-label")
                .await?
                .snapshot()
                .await?
                .bounds;
            ui.click((b.x + b.width / 2., b.y + b.height / 2.), MouseButton::Left)
                .await?;
        } else {
            ui.find_by_id("action").await?.click().await?;
        }
        record(&ui, &spec, &prefix, "button", &mut phases).await?;
        ui.find_by_id("outside").await?.click().await?;
    }
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    record(&ui, &spec, &prefix, "shift-tab", &mut phases).await?;
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"case":name,"phases":phases,"capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read("tests/fixtures/input-group-browser.json")?)),"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Input Group".into(),
        width: 760,
        height: 540,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("input-groups").step(
                "Actual composition, pointer focusing and Tab order",
                capture,
            ),
        );
    }
    AppRunner::new(GroupApp { window }).run(())
}
