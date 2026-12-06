//! Real Label clicks across a physically projected native Portal.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    dialog::DialogPortal,
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildId, DynChildrenHandle, Rect},
        ids::ElementId,
        input::MouseButton,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationValue, SemanticValue},
        var::{State, StateCell},
    },
    label::{Label, LabelProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::time::Duration;

const PHASES: [&str; 9] = [
    "implicit",
    "direct",
    "explicit",
    "hidden",
    "detached",
    "returned",
    "disabled",
    "generic",
    "implicit_again",
];

#[derive(Clone)]
struct PortalState {
    remote: StateCell<Option<ElementId>>,
    slot: StateCell<Option<DynChildId>>,
    visible: StateCell<bool>,
    disabled: StateCell<bool>,
    clicks: State<Vec<&'static str>>,
    custom_visible: StateCell<bool>,
}

impl Default for PortalState {
    fn default() -> Self {
        Self {
            remote: StateCell::new(None),
            slot: StateCell::new(None),
            visible: StateCell::new(true),
            disabled: StateCell::new(false),
            clicks: State::new(Vec::new()),
            custom_visible: StateCell::new(false),
        }
    }
}

impl PortalState {
    fn mount(&self, content: &DynChildrenHandle, theme: &Theme) -> anyhow::Result<()> {
        let state = self.clone();
        let theme = theme.clone();
        let (id, _) = content.push_with::<Button, _>(move |button, ctx| {
            button.configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Remote",
                    disabled: Some(&state.disabled),
                    ..Default::default()
                },
                record(&state.clicks, "Remote"),
            )?;
            button
                .position(absolute())
                .inset_left(px(24.))
                .inset_top(px(88.))
                .visible(&state.visible)
                .automation_id("Remote");
            state.remote.set(Some(button.id()));
            Ok(())
        })?;
        self.slot.set(Some(id));
        Ok(())
    }
}

fn record(clicks: &State<Vec<&'static str>>, name: &'static str) -> ButtonEvents {
    let clicks = clicks.clone();
    ButtonEvents::new(move |_| {
        append_click(&clicks, name);
        Ok(())
    })
}

fn append_click(clicks: &State<Vec<&'static str>>, name: &'static str) {
    clicks.update(|values| values.push(name));
}

#[component(hierarchy:root {label {portal generic custom}}, prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    label: Label,
    #[child]
    portal: DialogPortal,
    #[child]
    generic: Button,
    #[child]
    custom: Rect,
    #[default(Theme::default())]
    theme: Theme,
    #[default(StateCell::new("implicit"))]
    phase: StateCell<&'static str>,
    #[default(PortalState::default())]
    state: PortalState,
    #[default(None)]
    configured: Option<Option<ElementId>>,
}

impl Scene {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        let phase = self.phase.get_val();
        let target = match phase {
            "implicit" | "direct" | "implicit_again" => None,
            "generic" => Some(self.generic.id()),
            "custom_visible" | "custom_hidden" => Some(self.custom.id()),
            _ => self.state.remote.get_val(),
        };
        if self.configured == Some(target) {
            return Ok(());
        }
        self.label.configure(
            ctx,
            &self.theme,
            LabelProps {
                text: "Choices",
                target,
                has_custom_content: true,
                ..Default::default()
            },
        )?;
        self.configured = Some(target);
        Ok(())
    }
}

impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.theme = appearance().2;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .flex_direction(flex_column())
            .color(self.theme.tokens.get_val().background);
        self.theme.provide_text_style(ctx, self.root.id())?;
        self.label.automation_id("label");
        self.label.text.automation_id("caption");
        self.generic.configure(
            ctx,
            &self.theme,
            ButtonProps {
                label: "Generic",
                native_button: false,
                ..Default::default()
            },
            record(&self.state.clicks, "Generic"),
        )?;
        self.generic
            .position(absolute())
            .inset_left(px(156.))
            .inset_top(px(64.))
            .automation_id("Generic");
        self.custom
            .position(absolute())
            .inset_left(px(276.))
            .inset_top(px(64.))
            .width(px(70.))
            .height(px(30.))
            .visible(&self.state.custom_visible);
        let custom_clicks = self.state.clicks.clone();
        self.custom.on_activated(ctx, move |_| {
            append_click(&custom_clicks, "Custom");
            Ok(())
        });
        self.state.mount(&self.portal.handle(), &self.theme)?;
        // Runtime children commit after the parent prepares. Retry preparation once when
        // the Portal publishes a different identity so the explicit target is up to date.
        let remote = self.state.remote.clone();
        let observed = std::cell::Cell::new(None);
        ctx.on_layout_inputs_prepared(self.id(), move |_| {
            let id = remote.get_val();
            Ok(observed.replace(id) != id)
        })?;
        let theme = self.theme.clone();
        let clicks = self.state.clicks.clone();
        self.label
            .content
            .handle()
            .push_with::<Button, _>(move |button, ctx| {
                button.configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label: "Local",
                        ..Default::default()
                    },
                    record(&clicks, "Local"),
                )?;
                button.automation_id("Local");
                Ok(())
            })?;
        let clicks = self.state.clicks.clone();
        self.root
            .automation_id("state")
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(clicks.get_ref().join(","))
            }));
        for phase in PHASES
            .iter()
            .copied()
            .skip(2)
            .chain(["custom_visible", "custom_hidden"])
        {
            let value = self.phase.clone();
            let state = self.state.clone();
            let portal = self.portal.handle();
            let theme = self.theme.clone();
            let redraw = self.root.get_base().get_redraw_signal();
            ctx.register_command(
                self.id(),
                &Command::new(format!("label.portal.{phase}"), phase, move |_| {
                    match phase {
                        "hidden" => {
                            state.visible.set(false);
                        }
                        "detached" => {
                            if let Some(id) = state.slot.get_val() {
                                portal.remove(id)?;
                            }
                        }
                        "returned" => {
                            state.visible.set(true);
                            state.mount(&portal, &theme)?;
                        }
                        "disabled" => {
                            state.disabled.set(true);
                        }
                        "custom_visible" | "custom_hidden" => {
                            state.custom_visible.set(phase == "custom_visible");
                        }
                        _ => {}
                    }
                    value.set(phase);
                    redraw.set(true);
                    Ok(())
                }),
            )?;
        }
        Ok(())
    }
}

fn appearance() -> (String, String, Theme) {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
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
    (style, mode, theme)
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = appearance();
    let mut phases = Vec::new();
    let mut offset = 0;
    let mut local_id = None;
    for (index, phase) in PHASES.iter().enumerate() {
        if index >= 2 {
            ui.invoke_command(format!("label.portal.{phase}")).await?;
        }
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        let before = ui.semantics_snapshot().await?;
        let label = before.unique_node_by_automation_id("label").unwrap().id;
        let local = before.unique_node_by_automation_id("Local").unwrap().id;
        anyhow::ensure!(
            *local_id.get_or_insert(local) == local,
            "Portal replaced the local control"
        );
        let targets: Vec<_> = before
            .nodes
            .iter()
            .filter(|node| node.visible && node.labelled_by.contains(&label))
            .filter_map(|node| node.automation_id.clone())
            .collect();
        let clicked = if *phase == "direct" {
            "Remote"
        } else {
            "caption"
        };
        let area = ui.find_by_id(clicked).await?.snapshot().await?.bounds;
        ui.click(area.center().unwrap(), MouseButton::Left).await?;
        let after = ui.semantics_snapshot().await?;
        let Some(AutomationValue::Text(raw)) =
            &after.unique_node_by_automation_id("state").unwrap().value
        else {
            anyhow::bail!("Portal activation reading was missing")
        };
        let all: Vec<_> = raw.split(',').filter(|s| !s.is_empty()).collect();
        anyhow::ensure!(all.len() >= offset);
        phases.push(json!({"phase":phase,"targets":targets,"activated":&all[offset..]}));
        offset = all.len();
        if *phase == "explicit" {
            ui.wait_until_idle(Duration::from_secs(4)).await?;
            ui.screenshot_full()
                .await?
                .save(format!("artifacts/native-label-portal-{style}-{mode}.png"))?;
        }
    }
    // Caller-owned native targets retain their ordinary visibility contract.
    for phase in ["custom_visible", "custom_hidden"] {
        ui.invoke_command(format!("label.portal.{phase}")).await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        let caption = ui.find_by_id("caption").await?.snapshot().await?.bounds;
        ui.click(caption.center().unwrap(), MouseButton::Left)
            .await?;
        let state = ui.semantics_snapshot().await?;
        let Some(AutomationValue::Text(raw)) =
            &state.unique_node_by_automation_id("state").unwrap().value
        else {
            anyhow::bail!("Native custom activation reading was missing")
        };
        let events: Vec<_> = raw.split(',').filter(|event| !event.is_empty()).collect();
        let expected: &[&str] = if phase == "custom_visible" {
            &["Custom"]
        } else {
            &[]
        };
        anyhow::ensure!(
            events.get(offset..) == Some(expected),
            "{phase}: unexpected custom activation"
        );
        offset = events.len();
    }
    std::fs::write(
        format!("artifacts/native-label-portal-{style}-{mode}.json"),
        serde_json::to_string_pretty(&json!({"style":style,"mode":mode,"phases":phases,
            "reference_sha256":format!("{:x}",Sha256::digest(include_bytes!("../tests/fixtures/label-portal-browser.json")))}))?,
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Label Portal".into(),
        width: 480,
        height: 180,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-label-portal")
                .step("Physical label associations", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
