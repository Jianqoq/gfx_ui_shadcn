//! Compare live shortcut composition in real Windows Input Group controls with Chromium.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    data::{Attributes, DataAttributes},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect},
        input::MouseButton,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        var::{State, StateCell},
    },
    input::{InputEvents, InputProps, InputState},
    input_group::{
        InputGroup, InputGroupAddon, InputGroupAddonProps, InputGroupAlign, InputGroupButton,
        InputGroupButtonProps, InputGroupButtonSize, InputGroupInput,
    },
    kbd::{Kbd, KbdGroup, KbdProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, time::Duration};

const OUTPUT: &str = "artifacts/kbd-input-group";
const CASES: [&str; 5] = ["direct", "nested", "group", "slot-only", "mixed"];
type KeyHint = DataAttributes<Kbd>;

#[component(hierarchy:root {key})]
struct WrappedKey {
    #[child]
    root: Rect,
    #[child]
    key: KeyHint,
}

#[component(hierarchy:root {key})]
struct GroupedKey {
    #[child]
    root: KbdGroup,
    #[child]
    key: KeyHint,
}

#[component(hierarchy:root {input addon})]
struct Row {
    #[child]
    root: InputGroup,
    #[child]
    input: InputGroupInput,
    #[child]
    addon: DataAttributes<InputGroupAddon>,
}

fn key(
    key: &mut KeyHint,
    ctx: &BuildContext,
    theme: &Theme,
    name: &str,
    slot: &State<Attributes>,
) -> gfx_ui::errors::Result<()> {
    key.root.configure(
        theme,
        KbdProps {
            label: "K",
            ..Default::default()
        },
    )?;
    key.configure(ctx, slot)?;
    key.automation_id(format!("{name}-key"));
    Ok(())
}

#[component(hierarchy:root {toggle})]
struct Scene {
    #[child]
    root: DynChildren,
    #[child]
    toggle: Button,
}

impl WidgetInit for Scene {
    type Args<'a> = Value;

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, profile: Value) -> anyhow::Result<()> {
        let theme = Theme::new(
            if profile["mode"] == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if profile["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        theme.provide_text_style(ctx, self.id())?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(12.))
            .surface_mut()
            .color(theme.tokens.get_val().background);
        let key_slot = State::new(Attributes::default());
        let addon_slot = State::new(Attributes::default());
        for name in CASES {
            let theme = theme.clone();
            let key_slot = key_slot.clone();
            let addon_slot = addon_slot.clone();
            self.root.handle().push_with::<Row, _>(move |row, ctx| {
                row.root.configure(ctx, &theme)?;
                row.root.width(px(280.)).automation_id(name);
                row.input.configure(
                    ctx,
                    &theme,
                    &InputState::new(""),
                    InputProps {
                        placeholder: "Search",
                        accessible_name: name,
                    },
                    InputEvents::default(),
                )?;
                row.input.automation_id(format!("{name}-input"));
                row.addon.root.configure(
                    ctx,
                    &theme,
                    InputGroupAddonProps {
                        align: InputGroupAlign::InlineEnd,
                        ..Default::default()
                    },
                    Default::default(),
                )?;
                row.addon.configure(ctx, &addon_slot)?;
                row.addon.automation_id(format!("{name}-addon"));
                let children = row.addon.root.root.handle();
                match name {
                    "nested" => children.push_with::<WrappedKey, _>(move |wrapper, ctx| {
                        wrapper.root.flex_direction(flex_row());
                        key(&mut wrapper.key, ctx, &theme, name, &key_slot)
                    }),
                    "group" => children.push_with::<GroupedKey, _>(move |group, ctx| {
                        group.root.automation_id("group-hint-group");
                        group
                            .root
                            .root
                            .surface_mut()
                            .color(theme.tokens.get_val().accent);
                        key(&mut group.key, ctx, &theme, name, &key_slot)
                    }),
                    "slot-only" => {
                        children.push_with::<DataAttributes<Rect>, _>(|placeholder, ctx| {
                            placeholder.configure(
                                ctx,
                                &State::new(Attributes::default().with("slot", "kbd")),
                            )?;
                            placeholder
                                .width(px(20.))
                                .height(px(20.))
                                .automation_id("slot-only-placeholder");
                            Ok(())
                        })
                    }
                    _ => {
                        if name == "mixed" {
                            let theme = theme.clone();
                            children
                                .push_with::<InputGroupButton, _>(move |button, ctx| {
                                    button.configure(
                                        ctx,
                                        &theme,
                                        InputGroupButtonProps {
                                            label: "Run",
                                            size: InputGroupButtonSize::Xs,
                                            ..Default::default()
                                        },
                                        Default::default(),
                                    )?;
                                    button.automation_id("mixed-action");
                                    Ok(())
                                })
                                .map_err(anyhow::Error::from)?;
                        }
                        children.push_with::<KeyHint, _>(move |hint, ctx| {
                            key(hint, ctx, &theme, name, &key_slot)
                        })
                    }
                }
                .map_err(anyhow::Error::from)?;
                Ok(())
            })?;
        }
        let changed = StateCell::new(false);
        let tokens = theme.tokens.clone();
        self.toggle.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Change radius",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                let next = !changed.get_val();
                changed.set(next);
                let mut palette = tokens.get_val();
                palette.radius = if next { 12. } else { 10. };
                tokens.set(palette);
                key_slot.set(if next {
                    Attributes::default().with("slot", "app-key")
                } else {
                    Attributes::default()
                });
                addon_slot.set(if next {
                    Attributes::default().with("slot", "app-addon")
                } else {
                    Attributes::default()
                });
                Ok(())
            }),
        )?;
        self.toggle
            .width(px(144.))
            .height(px(32.))
            .automation_id("toggle");
        Ok(())
    }
}

async fn capture(ui: UiAutomation, profile: Value) -> anyhow::Result<()> {
    let style = profile["style"].as_str().unwrap();
    let mode = profile["mode"].as_str().unwrap();
    ui.wait_for_id("mixed-key").visible().await?;
    let mut first_ids = BTreeMap::new();
    let mut worst = 0.0_f32;
    let mut measurements = 0;
    for state in profile["states"].as_array().unwrap() {
        let phase = state["phase"].as_str().unwrap();
        if phase == "changed" {
            ui.find_by_id("toggle").await?.click().await?;
        }
        ui.move_mouse((350.0, 330.0)).await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        ui.render_frame().await?;
        let snapshot = ui.semantics_snapshot().await?;
        for name in CASES {
            let group = snapshot.unique_node_by_automation_id(name).unwrap().bounds;
            for (part, expected) in state["parts"][name]["boxes"].as_object().unwrap() {
                let id = format!("{name}-{part}");
                let node = snapshot
                    .unique_node_by_automation_id(&id)
                    .ok_or_else(|| anyhow::anyhow!("Missing {id}"))?;
                anyhow::ensure!(*first_ids.entry(id.clone()).or_insert(node.id) == node.id);
                let b = node.bounds;
                let actual = [b.x - group.x, b.y - group.y, b.width, b.height];
                let source: [f32; 4] = serde_json::from_value(expected.clone())?;
                let error = actual
                    .iter()
                    .zip(source)
                    .map(|(x, y)| (x - y).abs())
                    .fold(0., f32::max);
                anyhow::ensure!(
                    error <= 0.07,
                    "{style}/{mode} {phase} {id}: native {actual:?}, Chromium {source:?}"
                );
                worst = worst.max(error);
                measurements += 1;
            }
        }
        ui.screenshot_full()
            .await?
            .save(format!("{OUTPUT}/native-{style}-{mode}-{phase}.png"))?;
    }
    let bounds = ui.find_by_id("direct-key").await?.snapshot().await?.bounds;
    ui.click(bounds.center().unwrap(), MouseButton::Left)
        .await?;
    anyhow::ensure!(
        ui.find_by_id("direct-input")
            .await?
            .snapshot()
            .await?
            .focused
    );
    println!("{style}/{mode}: {measurements} Input Group part boxes, max error {worst:.6}px");
    Ok(())
}

#[app(hierarchy:window,args:Value)]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let index = std::env::var("SHADCN_PROFILE")
        .unwrap_or_else(|_| "0".into())
        .parse::<usize>()?;
    let reference: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/kbd-input-group-browser.json"
    ))?;
    for (file, digest) in reference["sources"].as_object().unwrap() {
        let current = format!("{:x}", Sha256::digest(std::fs::read(file)?));
        anyhow::ensure!(digest == &current, "Browser capture source changed: {file}");
    }
    let profile = reference["profiles"]
        .get(index)
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("Unknown profile"))?;
    let captured = profile.clone();
    std::fs::create_dir_all(OUTPUT)?;
    let window = Window::new(WindowConfig {
        title: "Native Input Group keyboard hints".into(),
        width: 360,
        height: 340,
        pixel_align: false,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("kbd-input-group").step("Check shortcut composition", move |ui| {
            capture(ui, captured.clone())
        }),
    );
    AppRunner::new(Demo { window }).run(profile)
}
