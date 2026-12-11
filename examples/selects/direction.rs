//! Compare actual Select controls with the pinned browser's independent directional scopes.
use anyhow::{Context, ensure};
use gfx_ui_shadcn::{
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        Command,
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget},
        elements::{DynChildren, Rect},
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        semantics::SemanticRole,
        var::{State, StateCell},
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    select::{
        Align, Select, SelectContentProps, SelectItem, SelectItemLabel, SelectItemProps,
        SelectState, SelectTrigger, SelectValue, Side,
    },
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;
use std::time::Duration;

const PROFILE: &str = "SHADCN_SELECT_DIRECTION";

pub fn enabled() -> bool {
    std::env::var_os(PROFILE).is_some()
}

#[component(hierarchy:root {behavior {authored {select trigger}}})]
struct Fixture {
    #[child]
    root: Rect,
    #[child]
    behavior: DirectionProvider<Rect>,
    #[child]
    authored: LayoutDirectionProvider<Rect>,
    #[child]
    select: Select,
    #[child]
    trigger: SelectTrigger<String, SelectValue>,
}

fn profile(style: &str) -> anyhow::Result<Value> {
    let name = std::env::var(PROFILE)?;
    let (index, source) = if let Some(index) = name.strip_prefix("aligned-") {
        (
            index,
            include_str!("../../tests/fixtures/select-aligned-direction-browser.json"),
        )
    } else {
        (
            name.as_str(),
            include_str!("../../tests/fixtures/select-direction-browser.json"),
        )
    };
    let values: Vec<Value> = serde_json::from_str(source)?;
    values
        .into_iter()
        .filter(|v| v["style"] == style)
        .nth(index.parse()?)
        .with_context(|| format!("unknown {style} Select direction profile {name}"))
}

fn layout(value: &Value) -> LayoutDirection {
    if value == "rtl" {
        LayoutDirection::Rtl
    } else {
        LayoutDirection::Ltr
    }
}

pub fn populate(root: &mut DynChildren, style: Style) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    let expected = profile(if style == Style::Vega { "vega" } else { "nova" })?;
    root.handle()
        .push_with::<Fixture, _>(move |fixture, ctx| {
            let theme = Theme::new(Mode::Light, style);
            theme.motion.set(MotionPolicy::Instant);
            let behavior = StateCell::new(if expected["behavior"] == "rtl" {
                Direction::Rtl
            } else {
                Direction::Ltr
            });
            fixture.behavior.configure(ctx, Some(&behavior))?;
            let aligned = expected["checkpoints"].is_array();
            if aligned {
                for (id, next) in [
                    ("select-direction-ltr", Direction::Ltr),
                    ("select-direction-rtl", Direction::Rtl),
                ] {
                    let behavior = behavior.clone();
                    ctx.register_command(
                        fixture.root.id(),
                        &Command::new(id, "Set Select direction", move |_| {
                            behavior.set_if_changed(next);
                            Ok(())
                        }),
                    )?;
                }
            }
            fixture
                .authored
                .configure(ctx, layout(&expected["trigger"]))?;
            fixture.authored.root.width(px(520.)).height(px(400.));
            fixture
                .root
                .width(px(520.))
                .height(px(400.))
                .color(theme.tokens.get_val().background);
            let long = expected["long"] == true;
            let items: Vec<_> = if long {
                (0..30)
                    .map(|i| (i.to_string(), format!("Option {i}")))
                    .collect()
            } else {
                [("apple", "Apple"), ("banana", "Banana")]
                    .into_iter()
                    .map(|(value, label)| (value.to_owned(), label.to_owned()))
                    .collect()
            };
            let state = SelectState::new(Some(if long { "15" } else { "apple" }.to_owned()))
                .with_items(State::new(
                    items
                        .iter()
                        .cloned()
                        .map(|(v, label)| SelectItemLabel::new(v, label))
                        .collect(),
                ));
            state.modal.set(false);
            fixture.select.configure(ctx, &state, Default::default())?;
            let context = fixture.select.context();
            fixture
                .trigger
                .configure(ctx, &theme, &context, Default::default())?;
            fixture
                .trigger
                .content_mut()
                .configure(ctx, &context, "Choose")?;
            fixture
                .trigger
                .position(absolute())
                .inset_left(px(expected["triggerX"].as_f64().unwrap_or(260.) as f32))
                .inset_top(px(expected["top"].as_f64().unwrap_or(60.) as f32))
                .width(px(120.));
            fixture.trigger.automation_id("direction-trigger");
            fixture
                .trigger
                .chevron_mut()
                .semantic_role(SemanticRole::Image)
                .automation_id("direction-chevron");
            let item_theme = theme.clone();
            fixture.select.set_content::<DynChildren, _>(
                ctx,
                &theme,
                SelectContentProps {
                    position: gfx_ui_shadcn::select::Position {
                        side: if expected["logical"] == true {
                            Side::InlineStart
                        } else {
                            Side::Bottom
                        },
                        align: Align::End,
                        ..Default::default()
                    },
                    align_item_with_trigger: aligned,
                    layout_direction: Some(StateCell::new(layout(&expected["popup"]))),
                    ..Default::default()
                },
                move |content, _, context| {
                    content.popup_mut().automation_id("direction-popup");
                    for (value, label) in items.iter().cloned() {
                        let context = context.clone();
                        let theme = item_theme.clone();
                        content
                            .body_mut()
                            .handle()
                            .push_with::<SelectItem, _>(move |item, ctx: &mut BuildContext| {
                                item.automation_id(format!("direction-{value}"));
                                item.configure(
                                    ctx,
                                    &theme,
                                    &context,
                                    SelectItemProps::new(value, &label),
                                )
                            })
                            .map_err(anyhow::Error::from)?;
                    }
                    Ok(())
                },
            )?;
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    Ok(())
}

pub fn scenario(style: &'static str) -> AutomationScenario {
    AutomationScenario::new("native-select-direction").step(
        "browser direction geometry",
        move |ui| async move {
            let expected = profile(style)?;
            let trigger = "direction-trigger";
            ui.wait_for_id(trigger).visible().await?;
            ui.find_by_id(trigger).await?.focus().await?;
            ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
            ui.wait_for_id("direction-popup").visible().await?;
            if let Some(checkpoints) = expected["checkpoints"].as_array() {
                return check_aligned(&ui, style, checkpoints).await;
            }
            ui.wait_until_idle(Duration::from_secs(3)).await?;
            let snapshot = ui.semantics_snapshot().await?;
            let node = |id| {
                snapshot
                    .unique_node_by_automation_id(id)
                    .with_context(|| format!("missing {id}"))
            };
            let trigger_bounds = node(trigger)?.bounds;
            let chevron = node("direction-chevron")?.bounds;
            let popup = node("direction-popup")?.bounds;
            for (key, actual) in [
                ("chevronX", chevron.x - trigger_bounds.x),
                ("popupX", popup.x),
                ("popupWidth", popup.width),
            ] {
                let want = expected[key]
                    .as_f64()
                    .with_context(|| format!("missing browser metric {key}"))?
                    as f32;
                ensure!(
                    (actual - want).abs() < 0.6,
                    "{style} {key} expected {want}, found {actual}"
                );
            }
            let index = std::env::var(PROFILE)?;
            std::fs::create_dir_all("artifacts/select-direction")?;
            ui.screenshot_full().await?.save(format!(
                "artifacts/select-direction/native-{style}-{index}.png"
            ))?;
            ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
            ui.press_key(Key::Named(NamedKey::Enter)).await?;
            ui.wait_for_id(trigger).expanded(false).await?;
            ui.wait_for_id(trigger).value("Banana").await?;
            println!("{style} Select direction profile {index} matches Chromium");
            Ok(())
        },
    )
}

async fn check_aligned(
    ui: &UiAutomation,
    style: &str,
    checkpoints: &[Value],
) -> anyhow::Result<()> {
    let mut identity = None;
    let profile = std::env::var(PROFILE)?;
    for (index, expected) in checkpoints.iter().enumerate() {
        let direction = expected["behavior"].as_str().context("missing direction")?;
        ui.invoke_command(format!("select-direction-{direction}"))
            .await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let popup = snapshot
            .unique_node_by_automation_id("direction-popup")
            .context("missing popup")?;
        let trigger = snapshot
            .unique_node_by_automation_id("direction-trigger")
            .context("missing trigger")?;
        ensure!(
            *identity.get_or_insert(popup.id) == popup.id && trigger.expanded == Some(true),
            "open Select remounted"
        );
        let focus = expected["focus"]
            .as_str()
            .context("missing focused option")?;
        ensure!(
            snapshot
                .unique_node_by_automation_id(focus)
                .is_some_and(|node| node.focused),
            "{style}/{profile}/{index} lost focus on {focus}"
        );
        for (key, value) in [
            ("x", popup.bounds.x),
            ("y", popup.bounds.y),
            ("width", popup.bounds.width),
            ("height", popup.bounds.height),
        ] {
            let want = expected[key]
                .as_f64()
                .with_context(|| format!("missing browser metric {key}"))?
                as f32;
            ensure!(
                (value - want).abs() < 0.6,
                "{style}/{profile}/{index} {key} expected {want}, found {value}"
            );
        }
        std::fs::create_dir_all("artifacts/select-direction")?;
        ui.screenshot_full().await?.save(format!(
            "artifacts/select-direction/native-{style}-{profile}-{index}.png"
        ))?;
    }
    println!("{style} Select direction profile {profile} matches Chromium");
    Ok(())
}
