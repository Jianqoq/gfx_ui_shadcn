//! Compare native Combobox focus transitions with the pinned browser fixture.

use anyhow::{Context, ensure};
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    combobox::{
        Combobox, ComboboxChangeReason, ComboboxContext, ComboboxEvents, ComboboxFocusInteraction,
        ComboboxFocusTarget, ComboboxInput, ComboboxInputProps, ComboboxItem, ComboboxItemProps,
        ComboboxList, ComboboxPopupFocus, ComboboxState, ComboboxTrigger, ComboboxTriggerProps,
    },
    gfx_ui::{
        self, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::binding::BindingState,
        prelude::*,
        semantics::AutomationValue,
        var::{State, StateCell},
    },
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::{Duration, Instant},
};

const PORTAL_CASES: &str = include_str!("../tests/fixtures/combobox-popup-focus-browser.json");
const EXTERNAL_CASES: &str =
    include_str!("../tests/fixtures/combobox-external-popup-focus-browser.json");

#[component(hierarchy:root {outside combo trigger editor return_target})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    outside: Button,
    #[child]
    combo: Combobox,
    #[child]
    trigger: ComboboxTrigger,
    #[child]
    editor: ComboboxInput,
    #[child]
    return_target: Button,
}

#[component(hierarchy:root {alternate editor list})]
struct PopupBody {
    #[child]
    root: Rect,
    #[child]
    alternate: Button,
    #[child]
    editor: ComboboxInput,
    #[child]
    list: ComboboxList,
}

type Events = Rc<RefCell<Vec<Value>>>;

fn policy(
    mode: &str,
    phase: &'static str,
    target: gfx_ui::ids::ElementId,
    events: &Events,
) -> ComboboxPopupFocus {
    match mode {
        "auto" => ComboboxPopupFocus::Auto,
        "preserve" => ComboboxPopupFocus::Preserve,
        "ref" | "ref-editor" => ComboboxPopupFocus::Target(target),
        "resolve" | "resolve-default" | "resolve-preserve" => {
            let decision = match mode {
                "resolve-default" => ComboboxFocusTarget::Auto,
                "resolve-preserve" => ComboboxFocusTarget::Preserve,
                _ => ComboboxFocusTarget::Target(target),
            };
            let events = events.clone();
            ComboboxPopupFocus::Resolve(Rc::new(move |interaction| {
                let interaction = match interaction {
                    Some(ComboboxFocusInteraction::Keyboard) => "keyboard",
                    Some(ComboboxFocusInteraction::Mouse) => "mouse",
                    _ => "",
                };
                events.borrow_mut().push(json!([phase, interaction]));
                decision
            }))
        }
        _ => ComboboxPopupFocus::Default,
    }
}

fn place_button(
    button: &mut Box<Button>,
    ctx: &mut BuildContext,
    theme: &Theme,
    id: &'static str,
    label: &'static str,
) -> anyhow::Result<()> {
    button.configure(
        ctx,
        theme,
        ButtonProps {
            label,
            ..Default::default()
        },
        ButtonEvents::default(),
    )?;
    button.automation_id(id);
    Ok(())
}

fn configure_editor(
    editor: &mut ComboboxInput,
    ctx: &mut BuildContext,
    theme: &Theme,
    combo: &ComboboxContext,
) -> anyhow::Result<gfx_ui::ids::ElementId> {
    editor.configure(
        ctx,
        theme,
        combo,
        ComboboxInputProps {
            show_trigger: false,
            ..Default::default()
        },
    )?;
    let editor = editor.editor_mut();
    editor.automation_id("editor");
    Ok(editor.id())
}

impl WidgetInit for Scene {
    type Args<'a> = Value;

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, case: Value) -> anyhow::Result<()> {
        let theme = Theme::default();
        theme.provide_window_text_style(ctx)?;
        let events: Events = Rc::new(RefCell::new(Vec::new()));
        let sample = State::new(String::new());
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .gap(px(8.))
            .automation_id("sample")
            .semantic_value(&sample);
        place_button(&mut self.outside, ctx, &theme, "outside", "Outside")?;
        place_button(
            &mut self.return_target,
            ctx,
            &theme,
            "return",
            "Return target",
        )?;
        let outside_id = self.outside.id();
        let return_id = self.return_target.id();
        let state = ComboboxState::new(None).with_manual_unmount();
        let rows = ["Apple", "Banana", "Cherry"];
        let items = State::new(rows.map(str::to_owned).into());
        self.combo.configure(
            ctx,
            &state,
            ComboboxEvents {
                on_open_change: Some(Rc::new({
                    let events = events.clone();
                    move |change| {
                        let reason = match change.reason {
                            ComboboxChangeReason::Keyboard => "list-navigation",
                            ComboboxChangeReason::InputChange => "input-change",
                            ComboboxChangeReason::TriggerPress => "trigger-press",
                            ComboboxChangeReason::EscapeKey => "escape-key",
                            ComboboxChangeReason::OutsidePress => "outside-press",
                            ComboboxChangeReason::FocusOut => "focus-out",
                            _ => "other",
                        };
                        events
                            .borrow_mut()
                            .push(json!(["request", change.value, reason]));
                        Ok(())
                    }
                })),
                on_open_change_complete: Some(Rc::new({
                    let events = events.clone();
                    move |open| {
                        events.borrow_mut().push(json!(["complete", open]));
                        Ok(())
                    }
                })),
                ..Default::default()
            },
            Some(&items),
            Some("en-US"),
        )?;
        let combo = self.combo.context();
        let external = case["opening"] == "type";
        self.editor.visible(&StateCell::new(external));
        self.trigger.visible(&StateCell::new(!external));
        let external_editor = if external {
            self.editor.width(px(190.));
            Some(configure_editor(&mut self.editor, ctx, &theme, &combo)?)
        } else {
            self.trigger.configure(
                ctx,
                &theme,
                &combo,
                ComboboxTriggerProps {
                    accessible_name: Some("Fruit"),
                    ..Default::default()
                },
            )?;
            self.trigger
                .root_mut()
                .width(px(76.))
                .height(px(32.))
                .automation_id("trigger");
            None
        };
        let trigger_id = (!external).then(|| self.trigger.id());
        let portal = Rc::new(Cell::new(None));
        let editor = Rc::new(Cell::new(None));
        let alternate = Rc::new(Cell::new(None));
        self.combo
            .set_content::<PopupBody, _>(ctx, &theme, Default::default(), {
                let portal = portal.clone();
                let editor = editor.clone();
                let alternate = alternate.clone();
                let events = events.clone();
                let theme = theme.clone();
                let mode = case["mode"].as_str().context("focus mode")?.to_owned();
                move |popup, ctx, combo| {
                    portal.set(Some(popup.popup_id()));
                    let body = popup.body_mut();
                    body.root.flex_direction(flex_column());
                    place_button(&mut body.alternate, ctx, &theme, "alternate", "Alternate")?;
                    let alternate_id = body.alternate.id();
                    alternate.set(Some(alternate_id));
                    let editor_id = if let Some(editor_id) = external_editor {
                        body.editor.visible(&StateCell::new(false));
                        editor_id
                    } else {
                        configure_editor(&mut body.editor, ctx, &theme, combo)?
                    };
                    editor.set(Some(editor_id));
                    body.list.configure(ctx, &theme, combo)?;
                    for label in rows {
                        let theme = theme.clone();
                        let combo = combo.clone();
                        body.list
                            .body_mut()
                            .handle()
                            .push_with::<ComboboxItem, _>(move |item, ctx| {
                                item.configure(
                                    ctx,
                                    &theme,
                                    &combo,
                                    ComboboxItemProps::new(label.into(), label),
                                )
                            })
                            .map_err(anyhow::Error::from)?;
                    }
                    popup.set_popup_focus(
                        policy(
                            &mode,
                            "initial",
                            if mode == "ref-editor" {
                                editor_id
                            } else {
                                alternate_id
                            },
                            &events,
                        ),
                        policy(&mode, "final", return_id, &events),
                    );
                    Ok(())
                }
            })?;
        let scope = self.root.id();
        let sample_action = Command::new("popup-focus.sample", "Read popup focus", move |event| {
            let focused = event.focused_element();
            let ctx = event.build_context()?;
            let focus = focused.and_then(|id| {
                [
                    (trigger_id, "trigger"),
                    (Some(outside_id), "outside"),
                    (Some(return_id), "return"),
                    (editor.get(), "editor"),
                    (alternate.get(), "alternate"),
                ]
                .into_iter()
                .find_map(|(target, name)| (target == Some(id)).then_some(name))
            });
            let mounted = portal.get().is_some_and(|id| ctx.tree.has_node(id));
            let completed = portal.get().is_some_and(|id| {
                ctx.motion_manager
                    .get_component_animations(&id)
                    .into_iter()
                    .any(|id| {
                        ctx.motion_manager
                            .get(id)
                            .is_some_and(|binding| binding.state() == BindingState::Completed)
                    })
            });
            sample.set(
                json!({
                    "focus": focus,
                    "expanded": state.open.get_val(),
                    "mounted": mounted,
                    "events": *events.borrow(),
                    "motionCompleted": completed,
                })
                .to_string(),
            );
            Ok(())
        });
        let release = Command::new("popup-focus.release", "Release popup", move |_| {
            combo.unmount()
        });
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            ctx.register_command(scope, &sample_action)?;
            ctx.register_command(scope, &release)?;
            Ok(())
        });
        Ok(())
    }
}

async fn verify(ui: &UiAutomation, case: &Value, phase: &str) -> anyhow::Result<()> {
    let start = Instant::now();
    loop {
        ui.render_frame().await?;
        ui.invoke_command("popup-focus.sample").await?;
        let scene = ui.semantics_snapshot().await?;
        let Some(AutomationValue::Text(sample)) = scene
            .unique_node_by_automation_id("sample")
            .and_then(|node| node.value.as_ref())
        else {
            anyhow::bail!("missing native focus sample");
        };
        let mut actual: Value = serde_json::from_str(sample)?;
        let motion_completed = actual
            .as_object_mut()
            .context("focus sample object")?
            .remove("motionCompleted")
            == Some(Value::Bool(true));
        if actual == case[phase] && (phase != "held" || motion_completed) {
            return Ok(());
        }
        ensure!(
            start.elapsed() < Duration::from_secs(4),
            "{}/{}/{} {phase}: native {actual}, official {}",
            case["mode"],
            case["opening"],
            case["closing"],
            case[phase]
        );
    }
}

async fn replay(ui: UiAutomation, case: Value) -> anyhow::Result<()> {
    match case["opening"].as_str().context("opening gesture")? {
        "type" => {
            ui.find_by_id("editor").await?.focus().await?;
            ui.type_text("Ba").await?;
        }
        "mouse" => ui.find_by_id("trigger").await?.click().await?,
        opening => {
            ui.find_by_id("trigger").await?.focus().await?;
            let key = if opening == "activation" {
                NamedKey::Enter
            } else {
                NamedKey::ArrowDown
            };
            ui.press_key(Key::Named(key)).await?;
        }
    }
    verify(&ui, &case, "opened").await?;
    if case["closing"] == "outside" {
        ui.find_by_id("outside").await?.click().await?;
    } else {
        ui.press_key(Key::Named(NamedKey::Escape)).await?;
    }
    verify(&ui, &case, "held").await?;
    ui.invoke_command("popup-focus.release").await?;
    verify(&ui, &case, "released").await?;
    println!(
        "Native Combobox popup focus matches {}/{}/{}",
        case["mode"], case["opening"], case["closing"]
    );
    Ok(())
}

#[app(hierarchy:window,args:Value)]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let index: usize = std::env::var("SHADCN_COMBOBOX_FOCUS_CASE")
        .unwrap_or_else(|_| "0".into())
        .parse()?;
    let cases: Vec<Value> = serde_json::from_str(
        if std::env::var_os("SHADCN_COMBOBOX_EXTERNAL_FOCUS").is_some() {
            EXTERNAL_CASES
        } else {
            PORTAL_CASES
        },
    )?;
    let case = cases
        .get(index)
        .context("known focus fixture case")?
        .clone();
    let scenario =
        AutomationScenario::new("combobox-popup-focus").step("Match the official focus policy", {
            let case = case.clone();
            move |ui| replay(ui, case.clone())
        });
    let window = Window::new(WindowConfig {
        title: "Combobox popup focus replay".into(),
        width: 960,
        height: 660,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(1, scenario);
    AppRunner::new(Demo { window }).run(case)
}
