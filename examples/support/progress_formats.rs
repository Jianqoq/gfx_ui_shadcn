//! Shared eight-row native Progress scene. Each example owns its formats and input transitions.
use gfx_ui_shadcn::{
    gfx_ui::{
        self, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        var::{State, StateCell, batch},
    },
    progress::{Progress, ProgressLabel, ProgressProps, ProgressValue, ProgressValueProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Copy)]
pub struct Profile {
    pub name: &'static str,
    pub title: &'static str,
    pub heading: &'static str,
    pub cases: &'static [&'static str; 8],
    pub props: fn(usize) -> ProgressProps<'static>,
    pub phases: &'static [(&'static str, Option<f64>); 4],
    /// Locale captures use "locale". Other browser fixtures use "case_name".
    pub row_key: &'static str,
}

type Observed = State<(Option<u64>, String)>;
#[component(hierarchy:progress {label {caption} value})]
struct Case {
    #[child]
    progress: Progress,
    #[child]
    label: ProgressLabel,
    #[child]
    caption: Text,
    #[child]
    value: ProgressValue,
}
impl Case {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        input: &StateCell<Option<f64>>,
        profile: Profile,
        index: usize,
    ) -> anyhow::Result<Observed> {
        let case_name = profile.cases[index];
        self.progress
            .configure(ctx, theme, input, (profile.props)(index))?;
        self.label.configure(ctx, theme)?;
        let observed = State::new((None, String::new()));
        let output = observed.clone();
        self.value.configure(
            ctx,
            theme,
            ProgressValueProps {
                formatter: Some(Rc::new(move |display| {
                    let text = display.formatted_value.clone();
                    output.set_if_changed((display.reading.value.map(f64::to_bits), text.clone()));
                    text
                })),
                ..Default::default()
            },
        )?;
        self.caption.text(case_name.to_owned());
        self.progress
            .position(absolute())
            .inset_left(px(24. + 420. * (index % 2) as f32))
            .inset_top(px(92. + 104. * (index / 2) as f32))
            .width(px(372.))
            .automation_id(case_name);
        self.progress
            .track
            .automation_id(format!("{case_name}-track"));
        self.progress
            .indicator
            .automation_id(format!("{case_name}-indicator"));
        Ok(observed)
    }
}
#[component(hierarchy:root {heading a b c d e f g h})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    a: Case,
    #[child]
    b: Case,
    #[child]
    c: Case,
    #[child]
    d: Case,
    #[child]
    e: Case,
    #[child]
    f: Case,
    #[child]
    g: Case,
    #[child]
    h: Case,
}
impl WidgetInit for Scene {
    type Args<'a> = Profile;
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, profile: Profile) -> anyhow::Result<()> {
        let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let theme = Theme::new(mode, style);
        theme.provide_text_style(ctx, self.id())?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        self.heading
            .text(profile.heading.to_owned())
            .font_size(16.)
            .line_height(24.)
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(24.));
        let value = StateCell::new(profile.phases[0].1);
        let mut observations = Vec::new();
        for (index, case) in [
            &mut self.a,
            &mut self.b,
            &mut self.c,
            &mut self.d,
            &mut self.e,
            &mut self.f,
            &mut self.g,
            &mut self.h,
        ]
        .into_iter()
        .enumerate()
        {
            observations.push((
                profile.cases[index],
                case.configure(ctx, &theme, &value, profile, index)?,
            ));
        }
        let name = profile.name;
        let phase = StateCell::new(0usize);
        let current = phase.clone();
        let advance = Command::new(
            format!("{name}.advance"),
            "Advance localized values",
            move |_| {
                let next = (current.get_val() + 1) % profile.phases.len();
                batch(|| {
                    current.set(next);
                    value.set(profile.phases[next].1);
                });
                Ok(())
            },
        );
        let measure = Command::new(
            format!("{name}.measure"),
            "Read actual Value renderer output",
            move |_| {
                let rows: Vec<_> = observations
                    .iter()
                    .map(|(case_name, state)| {
                        let output = state.get_ref();
                        serde_json::json!({
                            (profile.row_key): case_name,
                            "bits": output.0.map(|v| format!("{v:016x}")),
                            "text": output.1,
                        })
                    })
                    .collect();
                let observed = serde_json::json!({
                    "phase": profile.phases[phase.get_val()].0,
                    "rows": rows,
                });
                std::fs::write(
                    format!("artifacts/{name}-observed.json"),
                    serde_json::to_vec_pretty(&observed)?,
                )?;
                Ok(())
            },
        );
        let owner = self.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            for command in [&advance, &measure] {
                ctx.register_command(owner, command)?;
            }
            Ok(())
        });
        Ok(())
    }
}
async fn capture(ui: UiAutomation, profile: Profile) -> anyhow::Result<()> {
    let name = profile.name;
    ui.wait_for_id(profile.cases[0]).visible().await?;
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let mut frames = Vec::new();
    for (index, &(phase, _)) in profile.phases.iter().enumerate() {
        if index > 0 {
            ui.invoke_command(format!("{name}.advance")).await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.invoke_command(format!("{name}.measure")).await?;
        let observed: serde_json::Value =
            serde_json::from_slice(&std::fs::read(format!("artifacts/{name}-observed.json"))?)?;
        let mut rows = Vec::new();
        anyhow::ensure!(observed["phase"] == phase, "unexpected phase for {name}");
        for row in observed["rows"].as_array().unwrap() {
            let case_name = row[profile.row_key].as_str().unwrap();
            let root = ui.find_by_id(case_name).await?.snapshot().await?;
            let track = ui
                .find_by_id(format!("{case_name}-track"))
                .await?
                .snapshot()
                .await?;
            let indicator = ui
                .find_by_id(format!("{case_name}-indicator"))
                .await?
                .snapshot()
                .await?;
            let bounds = |b: gfx_ui::semantics::AutomationBounds| {
                serde_json::json!({
                    "x": b.x,
                    "y": b.y,
                    "width": b.width,
                    "height": b.height,
                })
            };
            rows.push(serde_json::json!({
                (profile.row_key): case_name,
                "owner": format!("{:?}", root.id),
                "bits": row["bits"],
                "text": row["text"],
                "value_text": root.value_text,
                "box": bounds(root.bounds),
                "track": bounds(track.bounds),
                "indicator": bounds(indicator.bounds),
            }));
        }
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-{name}-{style}-{mode}-{phase}.png"
        ))?;
        frames.push(serde_json::json!({"phase":phase,"rows":rows}));
    }
    std::fs::write(
        format!("artifacts/native-{name}-{style}-{mode}.json"),
        serde_json::to_vec_pretty(&frames)?,
    )?;
    Ok(())
}
#[app(hierarchy:window,args:Profile)]
struct Demo {
    window: Window<Scene>,
}
pub fn launch(profile: Profile) -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: profile.title.into(),
        width: 840,
        height: 500,
        default_font: Some(FONT_FAMILY),
        pixel_align: false,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new(profile.name)
                .step("Localized values retain owners and raw inputs", move |ui| {
                    capture(ui, profile)
                }),
        );
    }
    AppRunner::new(Demo { window }).run(profile)
}
