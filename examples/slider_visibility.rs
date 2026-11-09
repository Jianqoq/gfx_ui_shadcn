//! Real windows for the initial-hidden zero-value Slider regression.
use gfx_ui_shadcn::{
    gfx_ui::{
        self, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationValue, SemanticRole},
        var::{State, StateCell},
    },
    slider::{Slider, SliderEvents, SliderProps, SliderState, SliderValue},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{cell::Cell, rc::Rc, time::Duration};
fn choice() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_SLIDER_CASE").unwrap_or_else(|_| "root-hidden".into()),
    )
}
#[component(hierarchy:root {parent {slider} status},prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    parent: Rect,
    #[child]
    slider: Slider,
    #[child]
    status: Rect,
    #[default(None)]
    state: Option<SliderState>,
    #[default(State::new(String::new()))]
    status_value: State<String>,
    #[default(Rc::new(Cell::new(0)))]
    changes: Rc<Cell<u32>>,
}
impl Scene {
    fn prepare(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if let Some(state) = &self.state {
            let value = match state
                .value()
                .ok_or_else(|| anyhow::anyhow!("Missing controlled Slider value"))?
            {
                SliderValue::Scalar(v) => v,
                _ => unreachable!(),
            };
            self.status_value.set_if_changed(
                json!({"value":value,"changes":self.changes.get(),
    "entries":self.slider.context().form_snapshot(Some("risk"))?.entries,"owner":format!("{:?}",self.slider.id())})
                .to_string(),
            );
        }
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, kind) = choice();
        anyhow::ensure!(
            ["root-hidden", "ancestor-hidden", "zero-width"].contains(&kind.as_str()),
            "Unknown visibility case"
        );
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
        self.root
            .display(gfx_ui::lib::taffy::Display::Block)
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background)
            .automation_id("scene");
        let root_display = StateCell::new(if kind == "root-hidden" {
            gfx_ui::lib::taffy::Display::None
        } else {
            gfx_ui::lib::taffy::Display::Block
        });
        let parent_display = StateCell::new(if kind == "ancestor-hidden" {
            gfx_ui::lib::taffy::Display::None
        } else {
            gfx_ui::lib::taffy::Display::Block
        });
        let width = StateCell::new(gfx_ui::lib::taffy::Dimension::length(
            if kind == "zero-width" { 0. } else { 320. },
        ));
        self.parent
            .display(&parent_display)
            .width(pct(100.))
            .height(pct(100.));
        let state = SliderState::controlled(State::new(SliderValue::Scalar(0.)));
        let changes = self.changes.clone();
        self.slider.configure(
            ctx,
            &theme,
            &state,
            SliderProps::default(),
            SliderEvents {
                on_value_change: Some(Rc::new(move |_| {
                    changes.set(changes.get() + 1);
                    Ok(gfx_ui_shadcn::checkable::ChangeDecision::Accept)
                })),
                ..Default::default()
            },
        )?;
        self.slider
            .display(&root_display)
            .position(absolute())
            .inset_left(px(32.))
            .inset_top(px(64.))
            .width(&width)
            .automation_id("slider");
        self.slider.control_mut().automation_id("control");
        self.status
            .width(px(1.))
            .height(px(1.))
            .color(gfx_ui::Color::TRANSPARENT)
            .automation_id("status")
            .semantic_value(&self.status_value);
        let mut commands = Vec::new();
        for (shown, name) in [(true, "show"), (false, "hide")] {
            let root = root_display.clone();
            let parent = parent_display.clone();
            let width = width.clone();
            let kind = kind.clone();
            commands.push(Command::new(
                format!("slider-visibility.{name}"),
                "Change visibility without remounting",
                move |_| {
                    root.set(if !shown && kind == "root-hidden" {
                        gfx_ui::lib::taffy::Display::None
                    } else {
                        gfx_ui::lib::taffy::Display::Block
                    });
                    parent.set(if !shown && kind == "ancestor-hidden" {
                        gfx_ui::lib::taffy::Display::None
                    } else {
                        gfx_ui::lib::taffy::Display::Block
                    });
                    width.set(gfx_ui::lib::taffy::Dimension::length(
                        if !shown && kind == "zero-width" {
                            0.
                        } else {
                            320.
                        },
                    ));
                    Ok(())
                },
            ));
        }
        let external = state.clone();
        commands.push(Command::new(
            "slider-visibility.change",
            "External value change",
            move |_| {
                external.set_value(SliderValue::Scalar(1.));
                Ok(())
            },
        ));
        self.state = Some(state);
        let owner = self.root.id();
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
    let (style, mode, name) = choice();
    ui.wait_for_id("scene").visible().await?;
    ui.move_mouse((580., 380.)).await?;
    let mut phases = Vec::new();
    for (op, command) in [
        ("initial", None),
        ("shown", Some("show")),
        ("changed", Some("change")),
        ("hidden-again", Some("hide")),
        ("shown-again", Some("show")),
    ] {
        if let Some(command) = command {
            ui.invoke_command(format!("slider-visibility.{command}"))
                .await?;
        }
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let status = snapshot.unique_node_by_automation_id("status").unwrap();
        let Some(AutomationValue::Text(text)) = &status.value else {
            anyhow::bail!("Missing native state")
        };
        let mut state: Value = serde_json::from_str(text)?;
        state["thumbs"]=json!(snapshot.nodes.iter().filter(|n|n.role==SemanticRole::Slider&&n.visible).map(|n|json!({
    "id":format!("{:?}",n.id),"value":match n.value{Some(AutomationValue::Number(v))=>Some(v),_=>None},
    "x":n.bounds.x,"y":n.bounds.y,"width":n.bounds.width,"height":n.bounds.height,"disabled":n.disabled,
  })).collect::<Vec<_>>());
        state["control_width"] = json!(
            snapshot
                .unique_node_by_automation_id("control")
                .map(|n| n.bounds.width)
        );
        let frame = format!("artifacts/native-slider-visibility-{style}-{mode}-{name}-{op}.png");
        ui.screenshot_full().await?.save(&frame)?;
        phases.push(json!({"op":op,"frame":frame,"state":state}));
    }
    std::fs::write(
        format!("artifacts/native-slider-visibility-{style}-{mode}-{name}.json"),
        serde_json::to_vec_pretty(&json!({
         "style":style,"mode":mode,"name":name,"phases":phases,"capture_completed":true,"full_component_parity":false,
         "reference_sha256":format!("{:x}",Sha256::digest(include_bytes!("../tests/fixtures/slider-visibility-browser.json"))),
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
        title: "Slider visibility regression".into(),
        width: 600,
        height: 400,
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
            AutomationScenario::new("slider-visibility").step("Show zero-valued slider", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
