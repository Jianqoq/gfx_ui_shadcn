//! Compare actual native Label clicks against the installed browser NativeSelect.
use gfx_ui_shadcn::{
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        ids::ElementId,
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationValue, SemanticRole, SemanticValue},
        var::{State, StateCell},
    },
    label::{Label, LabelProps},
    native_select::{
        NativeSelect, NativeSelectContext, NativeSelectEvents, NativeSelectOption,
        NativeSelectOptionProps, NativeSelectProps, NativeSelectState,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;

const PHASES: [&str; 7] = [
    "implicit",
    "explicit",
    "hidden",
    "disabled",
    "multiple",
    "authored_name",
    "restored_name",
];

#[derive(Clone, Default)]
struct Fixture {
    phase: StateCell<&'static str>,
    id: StateCell<Option<ElementId>>,
    control: State<Option<NativeSelectContext>>,
    clicks: StateCell<u32>,
}

#[component(hierarchy:root {apple pear})]
struct Options {
    #[child]
    root: Rect,
    #[child]
    apple: NativeSelectOption,
    #[child]
    pear: NativeSelectOption,
}

#[component(hierarchy:root {select}, prepare:prepare)]
struct Control {
    #[child]
    root: Rect,
    #[child]
    select: NativeSelect<Options>,
    #[default(Fixture::default())]
    scene: Fixture,
    #[default(Theme::default())]
    theme: Theme,
    #[default(NativeSelectState::single("apple"))]
    state: NativeSelectState,
    #[default(None)]
    applied: Option<&'static str>,
}

impl Control {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        let phase = self.scene.phase.get_val();
        if self.applied == Some(phase) {
            return Ok(());
        }
        self.root.visible(phase != "hidden");
        self.state.disabled.set(phase == "disabled");
        self.state.multiple.set(phase == "multiple");
        self.select.configure(
            ctx,
            &self.theme,
            &self.state,
            NativeSelectProps {
                accessible_name: (phase == "authored_name").then_some("Favorite fruit"),
                ..Default::default()
            },
            NativeSelectEvents::default(),
        )?;
        let count = self.scene.clicks.clone();
        self.select.on_activated(ctx, move |_| {
            count.set(count.get_val() + 1);
            Ok(())
        });
        self.applied = Some(phase);
        Ok(())
    }
}

#[component(hierarchy:root {label blank}, prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    label: Label,
    #[child]
    blank: Rect,
    #[default(Fixture::default())]
    fixture: Fixture,
    #[default(Theme::default())]
    theme: Theme,
    #[default(None)]
    applied: Option<&'static str>,
}

impl Scene {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        let phase = self.fixture.phase.get_val();
        if self.applied == Some(phase) {
            return Ok(());
        }
        self.label.configure(
            ctx,
            &self.theme,
            LabelProps {
                text: "Choose fruit",
                has_custom_content: true,
                target: if phase == "explicit" {
                    self.fixture.id.get_val()
                } else {
                    None
                },
                ..Default::default()
            },
        )?;
        self.applied = Some(phase);
        Ok(())
    }
}

impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.theme = appearance().2;
        let requested = std::env::var("SHADCN_LABEL_SELECT_INITIAL").unwrap_or_default();
        let initial = ["implicit", "disabled", "multiple", "authored_name"]
            .into_iter()
            .find(|phase| *phase == requested)
            .unwrap_or("implicit");
        self.fixture.phase.set(initial);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .flex_direction(flex_column())
            .color(self.theme.tokens.get_val().background);
        self.theme.provide_text_style(ctx, self.root.id())?;
        self.label.automation_id("label");
        self.label.text.automation_id("caption");
        self.blank
            .position(absolute())
            .inset_top(px(180.))
            .inset_left(px(24.))
            .width(px(160.))
            .height(px(22.))
            .semantic_role(SemanticRole::Group)
            .automation_id("blank");
        let state = self.fixture.clone();
        let theme = self.theme.clone();
        self.label
            .content
            .handle()
            .push_with::<Control, _>(move |host, ctx| {
                host.scene = state.clone();
                host.theme = theme.clone();
                host.select.automation_id("fruit");
                let control = host.select.context();
                let rows = host.select.body_mut();
                rows.apple.configure(
                    ctx,
                    &control,
                    NativeSelectOptionProps::new("apple", "Apple"),
                )?;
                rows.pear
                    .configure(ctx, &control, NativeSelectOptionProps::new("pear", "Pear"))?;
                state.id.set(Some(host.select.id()));
                state.control.set(Some(control));
                Ok(())
            })?;
        let state = self.fixture.clone();
        self.root
            .automation_id("state")
            .semantic_value(SemanticValue::computed(move || {
                let owner = state.control.get_ref();
                let owner = owner.as_ref();
                AutomationValue::Text(
                    json!({
                        "open": owner.is_some_and(|control| control.is_open().unwrap()),
                        "clicks": state.clicks.get_val(),
                        "value": owner.map(|control|control.snapshot().unwrap().value),
                    })
                    .to_string(),
                )
            }));
        for phase in PHASES.into_iter().skip(1) {
            let state = self.fixture.phase.clone();
            let redraw = self.root.get_base().get_redraw_signal();
            ctx.register_command(
                self.id(),
                &Command::new(format!("label.select.{phase}"), phase, move |_| {
                    state.set(phase);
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

async fn click(ui: &UiAutomation, id: &str) -> anyhow::Result<()> {
    let area = ui.find_by_id(id).await?.snapshot().await?.bounds;
    ui.click(area.center().unwrap(), MouseButton::Left).await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    Ok(())
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = appearance();
    let mut phases = Vec::new();
    let mut previous_clicks = 0;
    let mut select_id = None;
    for phase in PHASES {
        if phase != "implicit" {
            ui.invoke_command(format!("label.select.{phase}")).await?;
        }
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        click(&ui, "caption").await?;
        let snapshot = ui.semantics_snapshot().await?;
        let control = snapshot.unique_node_by_automation_id("fruit");
        if let Some(control) = control {
            anyhow::ensure!(*select_id.get_or_insert(control.id) == control.id);
        }
        let label = snapshot.unique_node_by_automation_id("label").unwrap().id;
        let owner = control.filter(|node| node.visible);
        let Some(AutomationValue::Text(raw)) = &snapshot
            .unique_node_by_automation_id("state")
            .unwrap()
            .value
        else {
            anyhow::bail!("Native select event state was missing");
        };
        let mut reading: Value = serde_json::from_str(raw)?;
        let count = reading["clicks"].as_u64().unwrap();
        reading["clicks"] = json!(count - previous_clicks);
        previous_clicks = count;
        reading["phase"] = json!(phase);
        reading["focused"] = json!(owner.is_some_and(|node| node.focused));
        anyhow::ensure!(
            owner.and_then(|node| node.name.as_deref())
                == (phase == "authored_name").then_some("Favorite fruit"),
            "{phase}: unexpected authored accessibility name"
        );
        phases.push(reading);
        if let Some(owner) = owner
            && phase != "authored_name"
        {
            // The source labels the same retained control in both single and multiple mode.
            anyhow::ensure!(
                owner.labelled_by.contains(&label),
                "{phase}: missing Label relation"
            );
        }
        ui.press_key(Key::Named(NamedKey::Escape)).await?;
        click(&ui, "blank").await?;
        if phase == "explicit" {
            ui.screenshot_full().await?.save(format!(
                "artifacts/native-label-native-select-{style}-{mode}.png"
            ))?;
        }
    }
    let source = std::fs::read("tests/fixtures/label-native-select-browser.json")?;
    let oracle: Value = serde_json::from_slice(&source)?;
    let expected = oracle["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|report| report["style"] == style && report["mode"] == mode)
        .ok_or_else(|| anyhow::anyhow!("Missing {style} / {mode} browser baseline"))?;
    std::fs::write(
        format!("artifacts/native-label-native-select-{style}-{mode}.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,"mode":mode,"phases":phases,
            "reference_sha256":format!("{:x}",Sha256::digest(&source))
        }))?,
    )?;
    let mut browser_behavior = expected["phases"].as_array().unwrap().clone();
    // Browser-computed names have a separate Windows UI Automation capture.
    for phase in &mut browser_behavior {
        phase.as_object_mut().unwrap().remove("name");
    }
    anyhow::ensure!(
        phases == browser_behavior,
        "Native Label and NativeSelect state differs: {phases:#?}"
    );
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Label and NativeSelect".into(),
        width: 480,
        height: 240,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-label-native-select")
                .step("Physical caption and select interaction", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
