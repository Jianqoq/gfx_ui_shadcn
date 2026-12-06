//! Native layout of convenience captions next to an authored Checkbox.
use gfx_ui_shadcn::{
    checkable::CheckableState,
    checkbox::{Checkbox, CheckboxProps},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::DynChildren,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        rendering::capture::CaptureSize,
        var::State,
    },
    label::{Label, LabelProps},
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;

const WIDTH: u32 = 380;
const HEIGHT: u32 = 370;
const SCALES: [f32; 4] = [1.0, 1.25, 1.5, 2.0];
const CAPTURE_SCALES: &str = "label.capture-scales";

struct CaptureScales;

const CASES: &str = include_str!("../tests/fixtures/label-content-layout-cases.json");
const REFERENCE: &[u8] = include_bytes!("../tests/fixtures/label-content-layout-browser.json");

#[component(hierarchy:label {control})]
struct Row {
    #[child]
    label: Label,
    #[child]
    control: Checkbox,
}

#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: DynChildren,
    #[default(State::new(String::new()))]
    capture_status: State<String>,
}

fn appearance() -> (String, String, Theme) {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".to_owned());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".to_owned());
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

impl Scene {
    fn populate(&mut self, ctx: &mut BuildContext, theme: &Theme) -> anyhow::Result<()> {
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(12.))
            .pad_2sides(px(28.), px(40.));
        self.root
            .surface_mut()
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.id())?;
        for case in serde_json::from_str::<Vec<Value>>(CASES)? {
            let theme = theme.clone();
            self.root
                .handle()
                .push_with::<LayoutDirectionProvider<Row>, _>(move |row, ctx| {
                    let id = case["id"].as_str().unwrap();
                    let direction = if case["rtl"].as_bool().unwrap() {
                        LayoutDirection::Rtl
                    } else {
                        LayoutDirection::Ltr
                    };
                    row.configure(ctx, direction)?;
                    let row = &mut row.root;
                    row.label.configure(
                        ctx,
                        &theme,
                        LabelProps {
                            text: case["text"].as_str().unwrap(),
                            ..Default::default()
                        },
                    )?;
                    row.label
                        .width(px(case["width"].as_f64().unwrap() as f32))
                        .automation_id(format!("{id}-label"));
                    row.control.configure(
                        ctx,
                        &theme,
                        &CheckableState::default(),
                        CheckboxProps {
                            accessible_name: id,
                            ..Default::default()
                        },
                        Default::default(),
                    )?;
                    row.control
                        .flex_shrink(0.)
                        .automation_id(format!("{id}-control"));
                    Ok(())
                })?;
        }
        Ok(())
    }
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (_, _, theme) = appearance();
        self.populate(ctx, &theme)?;
        if std::env::var_os("SHADCN_CAPTURE").is_some() {
            self.root
                .automation_id("scale-capture")
                .semantic_value(&self.capture_status);
            ctx.register_command(
                self.id(),
                &Command::new(CAPTURE_SCALES, "Capture Label scales", |event| {
                    event.sender().send(CaptureScales)?;
                    Ok(())
                }),
            )?;
        }
        Ok(())
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = appearance();
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let reference: Value = serde_json::from_slice(REFERENCE)?;
    let expected = reference["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|profile| profile["style"] == style && profile["mode"] == mode)
        .ok_or_else(|| anyhow::anyhow!("Missing Chromium profile {style}/{mode}"))?;
    let expected = expected["nodes"].as_array().unwrap();
    for pair in expected.as_chunks::<2>().0 {
        let label = pair[0]["id"].as_str().unwrap();
        let control = pair[1]["id"].as_str().unwrap();
        let label = snapshot.unique_node_by_automation_id(label).unwrap();
        let control = snapshot.unique_node_by_automation_id(control).unwrap();
        anyhow::ensure!(
            control.labelled_by == [label.id],
            "Missing association for {}",
            pair[1]["id"]
        );
    }
    let mut nodes = Vec::new();
    for box_in_source in expected {
        let id = box_in_source["id"].as_str().unwrap();
        let node = snapshot
            .unique_node_by_automation_id(id)
            .ok_or_else(|| anyhow::anyhow!("Missing node {id}"))?;
        nodes.push(json!({"id":id,"x":node.bounds.x,"y":node.bounds.y,
            "width":node.bounds.width,"height":node.bounds.height}));
    }
    let mut max_delta = 0.0_f64;
    let mut differences = Vec::new();
    anyhow::ensure!(nodes.len() == expected.len(), "Different node count");
    for (actual, expected) in nodes.iter().zip(expected) {
        anyhow::ensure!(actual["id"] == expected["id"], "Unexpected node order");
        for axis in ["x", "y", "width", "height"] {
            let delta = (actual[axis].as_f64().unwrap() - expected[axis].as_f64().unwrap()).abs();
            max_delta = max_delta.max(delta);
            if delta > 0.05 {
                differences.push(json!({"id":actual["id"], "axis":axis,"native":actual[axis],"chromium":expected[axis]}));
            }
        }
    }
    let name = format!("native-label-content-layout-{style}-{mode}");
    std::fs::write(
        format!("artifacts/{name}.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,"mode":mode,"reference_sha256":format!("{:x}",Sha256::digest(REFERENCE)),
            "maximum_delta":max_delta,"differences":differences,"nodes":nodes,
        }))?,
    )?;
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/{name}.png"))?;
    anyhow::ensure!(
        differences.is_empty(),
        "{style}/{mode} layout differences: {differences:?}"
    );
    ui.invoke_command(CAPTURE_SCALES).await?;
    ui.wait_for_id("scale-capture").value("done").await?;
    println!(
        "{style}/{mode}: {} boxes with maximum delta {max_delta:.5}px",
        nodes.len()
    );
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui — Label content layout".into(),
        width: WIDTH,
        height: HEIGHT,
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
            AutomationScenario::new("label-content-layout")
                .step("Match caption and Checkbox geometry", capture),
        );
    }
    let (style, mode, theme) = appearance();
    AppRunner::new(Demo { window })
        .on_message::<CaptureScales>(move |_, app, _| {
            for scale in SCALES {
                let image =
                    app.window
                        .capture_widget(CaptureSize::new(WIDTH, HEIGHT, scale)?, |ctx| {
                            let mut scene = Scene::build(ctx)?;
                            scene.populate(ctx, &theme)?;
                            Ok(scene)
                        })?;
                image.save(format!(
                    "artifacts/native-label-content-layout-{style}-{mode}-{scale}.png"
                ))?;
            }
            app.window
                .get_widget_mut()
                .unwrap()
                .capture_status
                .set("done".to_owned());
            Ok(())
        })
        .run(())
}
