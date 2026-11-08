//! Real native Progress explicit formats; Value renderers retain raw inputs and owners.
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
    progress::{
        NumberCurrencyDisplay, NumberCurrencySign, NumberFormatOptions, NumberStyle, Progress,
        ProgressLabel, ProgressProps, ProgressValue, ProgressValueProps,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::{rc::Rc, time::Duration};
const CASES: [&str; 8] = [
    "USD",
    "JPY",
    "KWD code",
    "Name",
    "Accounting",
    "ML code",
    "Narrow CAD",
    "Significant",
];
const TAGS: [&str; 8] = [
    "en-US", "ja-JP", "en-US", "en-US", "en-US", "ml", "en-US", "en-US",
];
fn options(index: usize) -> NumberFormatOptions {
    let mut options = NumberFormatOptions {
        style: NumberStyle::Currency,
        currency: Some(["USD", "JPY", "KWD", "USD", "USD", "USD", "CAD", "USD"][index].into()),
        ..Default::default()
    };
    match index {
        0 | 1 => {}
        2 | 5 => options.currency_display = NumberCurrencyDisplay::Code,
        3 => {
            options.currency_display = NumberCurrencyDisplay::Name;
            options.maximum_fraction_digits = Some(0);
        }
        4 => options.currency_sign = NumberCurrencySign::Accounting,
        6 => options.currency_display = NumberCurrencyDisplay::NarrowSymbol,
        7 => options.maximum_significant_digits = Some(3),
        _ => unreachable!("eight configured cases"),
    }
    options
}
const PHASES: [&str; 4] = ["initial", "negative", "indeterminate", "large"];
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
        index: usize,
    ) -> anyhow::Result<Observed> {
        let case_name = CASES[index];
        self.progress.configure(
            ctx,
            theme,
            input,
            ProgressProps {
                locale: TAGS[index].into(),
                format: Some(options(index)),
                ..Default::default()
            },
        )?;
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
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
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
            .text("Progress · currency formats".to_owned())
            .font_size(16.)
            .line_height(24.)
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(24.));
        let value = StateCell::new(Some(12.5));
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
            observations.push((CASES[index], case.configure(ctx, &theme, &value, index)?));
        }
        let phase = StateCell::new(0usize);
        let current = phase.clone();
        let advance = Command::new(
            "progress-currency.advance",
            "Advance localized values",
            move |_| {
                let next = (current.get_val() + 1) % 4;
                batch(|| {
                    current.set(next);
                    value.set([Some(12.5), Some(-1.25), None, Some(1_234_567.89)][next]);
                });
                Ok(())
            },
        );
        let measure = Command::new(
            "progress-currency.measure",
            "Read actual Value renderer output",
            move |_| {
                let rows:Vec<_>=observations.iter().map(|(case_name,state)|{
                let (bits,text)=state.get_ref().clone();
                serde_json::json!({"case_name":case_name,"bits":bits.map(|v|format!("{v:016x}")),"text":text})
            }).collect();
                std::fs::write(
                    "artifacts/progress-currency-observed.json",
                    serde_json::to_vec_pretty(
                        &serde_json::json!({"phase":PHASES[phase.get_val()],"rows":rows}),
                    )?,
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
async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("USD").visible().await?;
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let mut frames = Vec::new();
    for (index, phase) in PHASES.into_iter().enumerate() {
        if index > 0 {
            ui.invoke_command("progress-currency.advance").await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.invoke_command("progress-currency.measure").await?;
        let observed: serde_json::Value =
            serde_json::from_slice(&std::fs::read("artifacts/progress-currency-observed.json")?)?;
        let mut rows = Vec::new();
        for row in observed["rows"].as_array().unwrap() {
            let case_name = row["case_name"].as_str().unwrap();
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
            let bounds = |b: gfx_ui::semantics::AutomationBounds| serde_json::json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height});
            rows.push(serde_json::json!({"case_name":case_name,"owner":format!("{:?}",root.id),
                "bits":row["bits"],"text":row["text"],"value_text":root.value_text,
                "box":bounds(root.bounds),"track":bounds(track.bounds),"indicator":bounds(indicator.bounds)}));
        }
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-progress-currency-{style}-{mode}-{phase}.png"
        ))?;
        frames.push(serde_json::json!({"phase":phase,"rows":rows}));
    }
    std::fs::write(
        format!("artifacts/native-progress-currency-{style}-{mode}.json"),
        serde_json::to_vec_pretty(&frames)?,
    )?;
    Ok(())
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Progress currency formats".into(),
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
            AutomationScenario::new("progress-currency")
                .step("Localized values retain owners and raw inputs", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
