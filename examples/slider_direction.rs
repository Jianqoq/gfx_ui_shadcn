//! Native input acceptance of individually scoped Slider thumbs.
use gfx_ui_shadcn::{
    direction::{Direction, DirectionProvider, DirectionScope},
    gfx_ui::{
        self, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, AutomationSelector, Screenshot, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationBounds, AutomationValue, SemanticRole},
        var::StateCell,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    slider::{Slider, SliderOrientation, SliderProps, SliderScale, SliderState, SliderValue},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use std::time::Duration;

const VIEWPORT: (u32, u32) = (400, 260);

fn profile() -> [String; 4] {
    [
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_CSS_DIRECTION").unwrap_or_else(|_| "ltr".into()),
        std::env::var("SHADCN_ORIENTATION").unwrap_or_else(|_| "horizontal".into()),
    ]
}

fn initial_value() -> SliderValue {
    SliderValue::Array(vec![25., 75.])
}

#[component(hierarchy:root {inline {slider}},prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    inline: LayoutDirectionProvider,
    #[child]
    slider: DirectionProvider<Slider>,
    #[default(None)]
    thumb_scope: Option<DirectionScope>,
    #[default(false)]
    attached: bool,
}
impl Scene {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if !self.attached
            && let Some(scope) = &self.thumb_scope
            && let Some(target) = self.slider.root.thumb_direction_target(0)
        {
            scope.add_target(ctx, &target)?;
            self.attached = true;
        }
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let [style, mode, css, orientation] = profile();
        let vertical = orientation == "vertical";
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

        let state = SliderState::new(initial_value());
        state.scale.set(SliderScale {
            step: 5.,
            ..Default::default()
        });
        if vertical {
            state.orientation.set(SliderOrientation::Vertical);
        }
        let (original, flipped, local_override) = if css == "rtl" {
            (LayoutDirection::Rtl, LayoutDirection::Ltr, Direction::Rtl)
        } else {
            (LayoutDirection::Ltr, LayoutDirection::Rtl, Direction::Ltr)
        };
        let inline = StateCell::new(original);
        self.inline.configure(ctx, &inline)?;
        let control = StateCell::new(Direction::Rtl);
        let first = StateCell::new(Direction::Ltr);
        self.slider.configure(ctx, Some(&control))?;
        let scope = DirectionScope::new(ctx, self.root.as_ref())?;
        scope.configure(ctx, Some(&first))?;
        self.thumb_scope = Some(scope);
        let slider = &mut self.slider.root;
        slider.configure(
            ctx,
            &theme,
            &state,
            SliderProps::default(),
            Default::default(),
        )?;
        slider
            .position(absolute())
            .inset_left(px(40.))
            .inset_top(px(40.))
            .width(px(if vertical { 32. } else { 240. }));
        if vertical {
            slider.height(px(160.));
        }
        slider.control_mut().automation_id("control");
        slider.indicator_mut().automation_id("range");

        let owner = self.root.id();
        let control_ltr = control.clone();
        let flip_inline = inline.clone();
        let set_local = state.css_direction.clone();
        let reset_local = state.css_direction.clone();
        let commands = [
            Command::new("first-rtl", "Use RTL on first thumb", move |_| {
                first.set(Direction::Rtl);
                Ok(())
            }),
            Command::new("control-ltr", "Use LTR on control", move |_| {
                control_ltr.set(Direction::Ltr);
                Ok(())
            }),
            Command::new(
                "control-rtl",
                "Reset values and use RTL on control",
                move |_| {
                    state.set_value(initial_value());
                    control.set(Direction::Rtl);
                    Ok(())
                },
            ),
            Command::new(
                "ancestor-flip",
                "Flip inherited layout direction",
                move |_| {
                    flip_inline.set(flipped);
                    Ok(())
                },
            ),
            Command::new("local-override", "Use local layout direction", move |_| {
                set_local.set(Some(local_override));
                Ok(())
            }),
            Command::new(
                "local-reset",
                "Restore inherited layout direction",
                move |_| {
                    reset_local.set(None);
                    Ok(())
                },
            ),
            Command::new(
                "ancestor-restore",
                "Restore outer layout direction",
                move |_| {
                    inline.set(original);
                    Ok(())
                },
            ),
        ];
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

async fn focus(ui: &UiAutomation, ordinal: usize) -> anyhow::Result<()> {
    ui.find(AutomationSelector::by_role(SemanticRole::Slider).nth(ordinal))
        .await?
        .focus()
        .await?;
    Ok(())
}

fn compare_bounds(actual: AutomationBounds, expected: &Value, label: &str) -> anyhow::Result<()> {
    let values = [actual.x, actual.y, actual.width, actual.height];
    for (value, source) in values.into_iter().zip(expected.as_array().unwrap()) {
        let source = source.as_f64().unwrap();
        anyhow::ensure!(
            (f64::from(value) - source).abs() < 0.03,
            "{label}: bounds coordinate {value} vs {source}"
        );
    }
    Ok(())
}

fn check_hover_exit(image: &Screenshot, thumb: AutomationBounds) -> anyhow::Result<()> {
    let region = image.region();
    let scale_x = region.width as f32 / VIEWPORT.0 as f32;
    let scale_y = region.height as f32 / VIEWPORT.1 as f32;
    let x = ((thumb.x + thumb.width * 0.5) * scale_x) as usize;
    let outside = ((thumb.y - 3.) * scale_y) as usize;
    let background = ((thumb.y - 11.) * scale_y) as usize;
    let width = region.width as usize;
    anyhow::ensure!(
        x < width && outside < region.height as usize && background < region.height as usize
    );
    let sample = |y| {
        let offset = (y * width + x) * 4;
        &image.rgba8()[offset..offset + 3]
    };
    anyhow::ensure!(
        sample(outside)
            .iter()
            .zip(sample(background))
            .all(|(a, b)| a.abs_diff(*b) < 6),
        "stationary pointer retained thumb hover after layout: pixel {:?}, background {:?}",
        sample(outside),
        sample(background)
    );
    Ok(())
}

async fn acceptance(ui: UiAutomation) -> anyhow::Result<()> {
    let [style, mode, css, orientation] = profile();
    let source: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/slider-direction-browser.json"
    ))?;
    let report = source["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|report| {
            report["style"] == style
                && report["mode"] == mode
                && report["css"] == css
                && report["orientation"] == orientation
        })
        .ok_or_else(|| anyhow::anyhow!("Unknown Slider direction profile"))?;
    ui.wait_for_id("scene").visible().await?;
    let idle = Duration::from_secs(5);
    let right = Key::Named(NamedKey::ArrowRight);
    let mut identities = None;
    for phase in report["phases"].as_array().unwrap() {
        let label = phase["label"].as_str().unwrap();
        match label {
            "initial" => {}
            "first-right" => {
                focus(&ui, 0).await?;
                ui.press_key(right.clone()).await?;
            }
            "second-right" => {
                focus(&ui, 1).await?;
                ui.press_key(right.clone()).await?;
            }
            "first-switch" => {
                focus(&ui, 0).await?;
                ui.invoke_command("first-rtl").await?;
            }
            "first-reversed" => ui.press_key(right.clone()).await?,
            "second-switch" => {
                ui.invoke_command("control-ltr").await?;
                focus(&ui, 1).await?;
                ui.press_key(right.clone()).await?;
            }
            "track-ltr" | "track-rtl" => {
                if label == "track-rtl" {
                    ui.invoke_command("control-rtl").await?;
                    ui.wait_until_idle(idle).await?;
                }
                let snapshot = ui.semantics_snapshot().await?;
                let bounds = snapshot
                    .unique_node_by_automation_id("control")
                    .unwrap()
                    .bounds;
                let fraction = if orientation == "vertical" {
                    (0.5, 0.6)
                } else {
                    (0.4, 0.5)
                };
                ui.move_mouse((
                    bounds.x + bounds.width * fraction.0,
                    bounds.y + bounds.height * fraction.1,
                ))
                .await?;
                ui.mouse_down(MouseButton::Left).await?;
                ui.mouse_up(MouseButton::Left).await?;
            }
            "ancestor-flip" | "local-override" | "local-reset" | "ancestor-restore" => {
                ui.invoke_command(label).await?;
            }
            "after-layout-right" => {
                focus(&ui, 0).await?;
                ui.press_key(right.clone()).await?;
            }
            _ => anyhow::bail!("Unknown phase {label}"),
        }
        ui.wait_until_idle(idle).await?;
        let snapshot = ui.semantics_snapshot().await?;
        for part in ["control", "range"] {
            compare_bounds(
                snapshot.unique_node_by_automation_id(part).unwrap().bounds,
                &phase[part],
                label,
            )?;
        }
        let thumbs: Vec<_> = snapshot
            .nodes
            .iter()
            .filter(|node| node.role == SemanticRole::Slider)
            .collect();
        anyhow::ensure!(thumbs.len() == 2, "{label}: wanted two thumbs");
        let ids = [thumbs[0].id, thumbs[1].id];
        anyhow::ensure!(
            ids == *identities.get_or_insert(ids),
            "{label}: thumb identities changed"
        );
        for (ordinal, (thumb, expected)) in thumbs
            .iter()
            .zip(phase["thumbs"].as_array().unwrap())
            .enumerate()
        {
            anyhow::ensure!(
                thumb.value == Some(AutomationValue::Number(expected["value"].as_f64().unwrap())),
                "{label} thumb {ordinal}: value {:?}, expected {}",
                thumb.value,
                expected["value"]
            );
            anyhow::ensure!(
                Some(thumb.focused) == expected["focused"].as_bool(),
                "{label} thumb {ordinal}: focus {}, expected {}",
                thumb.focused,
                expected["focused"]
            );
            compare_bounds(thumb.bounds, &expected["box"], label)?;
        }
        if matches!(
            label,
            "initial" | "first-switch" | "track-ltr" | "ancestor-flip"
        ) {
            let image = ui.screenshot_full().await?;
            image.save(format!(
                "artifacts/native-slider-direction-{style}-{mode}-{css}-{orientation}-{label}.png"
            ))?;
            if label == "ancestor-flip"
                && style == "vega"
                && mode == "dark"
                && css == "rtl"
                && orientation == "horizontal"
            {
                // The second thumb was under the last click. The direction change moves it away
                // without sending pointer motion; this band is outside the thumb and inside its ring.
                check_hover_exit(&image, thumbs[1].bounds)?;
            }
        }
    }
    println!(
        "Slider direction {style}/{mode}/{css}/{orientation}: 13 source-matched native states"
    );
    Ok(())
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    std::fs::create_dir_all("artifacts")?;
    let window = Window::new(WindowConfig {
        title: "Native Slider direction".into(),
        width: VIEWPORT.0,
        height: VIEWPORT.1,
        pixel_align: false,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("Slider direction").step("Scoped values and focus", acceptance),
    );
    AppRunner::new(Demo { window }).run(())
}
