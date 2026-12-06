//! Compare real native window paint and pointer dispatch with official Bubble overflow.
use gfx_ui_shadcn::{
    bubble::{Bubble, BubbleContent, BubbleProps, BubbleVariant},
    gfx_ui::{
        self, Color,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect},
        input::MouseButton,
        layout::StyleExt,
        lib::taffy::{Display, Position},
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        var::StateCell,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{path::Path, time::Duration};

const CASES: [&str; 6] = [
    "static-inner",
    "positioned-content",
    "positioned-middle",
    "clipped-containing-block",
    "nested-static-clips",
    "positioned-subtree",
];
const CANVAS: Color = Color::rgb(232, 235, 239);
const POSITIONED: Color = Color::rgb(217, 55, 125);
const FLOW: Color = Color::rgb(36, 149, 98);

#[component(hierarchy: root, initialize: initialize)]
struct Scene {
    #[child]
    root: DynChildren,
}

#[component(hierarchy: section {shell {content}})]
struct Case {
    #[child]
    section: Rect,
    #[child]
    shell: Bubble,
    #[child]
    content: BubbleContent,
}

impl Scene {
    fn initialize(&mut self, _ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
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
        self.root.surface_mut().color(CANVAS);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .flex_direction(flex_row())
            .flex_wrap(gfx_ui::lib::taffy::FlexWrap::Wrap)
            .gap(px(12.))
            .pad(px(12.));
        for name in CASES {
            let theme = theme.clone();
            self.root
                .handle()
                .push_with::<Case, _>(move |row, ctx| row.configure(ctx, &theme, name))
                .map_err(anyhow::Error::from)?;
        }
        Ok(())
    }
}

impl Case {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        case: &'static str,
    ) -> gfx_ui::errors::Result<()> {
        let clipped_shell = case == "clipped-containing-block";
        self.section
            .width(px(276.))
            .height(px(121.))
            .flex_shrink(0.)
            .flex_direction(flex_column())
            .align_items(align_start())
            .automation_id(case);
        let presses = StateCell::new(0_u32);
        self.section.semantic_value(&presses);
        self.shell.configure(
            ctx,
            BubbleProps {
                variant: BubbleVariant::Ghost,
                ..Default::default()
            },
        )?;
        self.shell
            .width(px(168.))
            .height(px(96.))
            .margin_left(px(12.))
            .margin_top(px(6.));
        self.shell
            .root
            .surface_mut()
            .clip_positioned_overflow(clipped_shell);

        self.content.configure(ctx, theme)?;
        self.content
            .position(if case == "positioned-content" {
                Position::Relative
            } else {
                Position::Static
            })
            .width(px(80.))
            .height(px(44.))
            .margin_left(px(15.))
            .margin_top(px(12.));
        self.content.root.surface_mut().color(Color::WHITE);
        let children = self.content.root.handle();
        let flow_presses = presses.clone();
        children
            .push_with::<Rect, _>(move |flow, ctx| {
                flow.position(Position::Static)
                    .display(Display::Block)
                    .width(px(141.))
                    .height(px(8.))
                    .color(FLOW);
                count_presses(flow, ctx, flow_presses, 1);
                Ok(())
            })
            .map_err(anyhow::Error::from)?;

        if matches!(case, "positioned-middle" | "nested-static-clips") {
            children
                .push_with::<DynChildren, _>(move |middle, _| {
                    middle
                        .position(if case == "positioned-middle" {
                            Position::Relative
                        } else {
                            Position::Static
                        })
                        .display(Display::Block)
                        .width(px(54.))
                        .height(px(26.));
                    middle.surface_mut().clip_positioned_overflow(true);
                    insert_target(middle, case, presses)
                })
                .map_err(anyhow::Error::from)?;
        } else {
            insert_target(&self.content.root, case, presses)?;
        }
        Ok(())
    }
}

fn count_presses(target: &mut Rect, ctx: &mut BuildContext, presses: StateCell<u32>, marker: u32) {
    target.on_mouse_down(ctx, MouseButton::Left, move |_| {
        presses.set(presses.get_val() + marker);
        Ok(())
    });
}

fn insert_target(
    parent: &DynChildren,
    case: &'static str,
    presses: StateCell<u32>,
) -> gfx_ui::errors::Result<()> {
    parent
        .handle()
        .push_with::<DynChildren, _>(move |target, ctx| {
            target
                .position(Position::Absolute)
                .display(Display::Block)
                .inset_left(px(if case == "clipped-containing-block" {
                    172.
                } else {
                    103.
                }))
                .inset_top(px(25.))
                .width(px(18.))
                .height(px(12.))
                .automation_id(format!("{case}-positioned"));
            target.surface_mut().color(POSITIONED);
            if case == "positioned-subtree" {
                target
                    .handle()
                    .push_with::<Rect, _>(move |leaf, ctx| {
                        leaf.position(Position::Static)
                            .width(px(18.))
                            .height(px(12.))
                            .color(POSITIONED);
                        count_presses(leaf, ctx, presses, 2);
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
            } else {
                count_presses(target.surface_mut(), ctx, presses, 2);
            }
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    Ok(())
}

async fn check(ui: &UiAutomation) -> anyhow::Result<()> {
    let oracle: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/bubble-overflow-clips-browser.json"
    ))?;
    for (name, expected) in oracle["sources"].as_object().unwrap() {
        let source = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(name))?;
        anyhow::ensure!(
            format!("{:x}", Sha256::digest(source)) == expected.as_str().unwrap(),
            "Reference source changed: {name}"
        );
    }
    // The last case appears only after the real dynamic child transactions have committed.
    ui.wait_for_id("positioned-subtree-positioned")
        .visible()
        .await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let mut differences = Vec::new();
    for case in oracle["cases"].as_array().unwrap() {
        let name = case["id"].as_str().unwrap();
        let section = ui.find_by_id(name).await?;
        let bounds = section.snapshot().await?.bounds;
        let target = snapshot
            .unique_node_by_automation_id(&format!("{name}-positioned"))
            .unwrap()
            .bounds;
        let geometry = [
            target.x - bounds.x,
            target.y - bounds.y,
            target.width,
            target.height,
        ];
        for (axis, (got, want)) in geometry
            .into_iter()
            .zip(case["position"].as_array().unwrap())
            .enumerate()
        {
            let want = want.as_f64().unwrap();
            if (f64::from(got) - want).abs() > 0.02 {
                differences.push(format!("{name} geometry[{axis}] {got} vs {want}"));
            }
        }
        for probe in case["probes"].as_array().unwrap() {
            let label = probe["name"].as_str().unwrap();
            let point = (
                bounds.x + probe["x"].as_f64().unwrap() as f32,
                bounds.y + probe["y"].as_f64().unwrap() as f32,
            );
            let expected = probe["pixel"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u8)
                .collect::<Vec<_>>();
            let shot = ui
                .screenshot_logical((point.0 as u32, point.1 as u32, 1, 1))
                .await?;
            if shot
                .rgba8()
                .as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| pixel.as_slice() != expected)
            {
                differences.push(format!(
                    "{name} {label} pixel {:?} vs {expected:?}",
                    &shot.rgba8()[..4]
                ));
            }
            let before = section.snapshot().await?.value;
            ui.click(point, MouseButton::Left).await?;
            let after = section.snapshot().await?.value;
            let hit = match (before, after) {
                (Some(AutomationValue::Number(b)), Some(AutomationValue::Number(a))) => a - b,
                _ => anyhow::bail!("{name} lost its native pointer counter"),
            };
            let expected_hit = if !probe["hit"].as_bool().unwrap() {
                0.
            } else if label == "positioned" {
                2.
            } else {
                1.
            };
            if hit != expected_hit {
                differences.push(format!(
                    "{name} {label} pointer marker {hit} vs {expected_hit}"
                ));
            }
        }
    }
    std::fs::create_dir_all("artifacts")?;
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-bubble-overflow-clips-{style}-{mode}.png"
    ))?;
    anyhow::ensure!(differences.is_empty(), "{}", differences.join("\n"));
    Ok(())
}

impl WidgetInit for Scene {
    type Args<'a> = ();
}

#[app(hierarchy:window,args:())]
struct Example {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Native Bubble overflow".into(),
        width: 878,
        height: 285,
        pixel_align: true,
        base_color: CANVAS,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("native-bubble-overflow-clips").step(
            "Compare pixels and actual pointer dispatch against Chromium",
            |ui| async move { check(&ui).await },
        ),
    );
    AppRunner::new(Example { window }).run(())
}
