//! Compare actual Select controls with the pinned browser's independent directional scopes.
use anyhow::{Context, ensure};
use gfx_ui_shadcn::{
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        automation::AutomationScenario,
        build::{BuildContext, Widget},
        elements::{DynChildren, Rect},
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        semantics::SemanticRole,
        var::StateCell,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    select::{
        Align, Select, SelectContentProps, SelectItem, SelectItemProps, SelectState, SelectTrigger,
        SelectValue, Side,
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
    let profile: usize = std::env::var(PROFILE)?.parse()?;
    let values: Vec<Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/select-direction-browser.json"
    ))?;
    values
        .into_iter()
        .filter(|v| v["style"] == style)
        .nth(profile)
        .with_context(|| format!("unknown {style} Select direction profile {profile}"))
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
            fixture.behavior.configure(
                ctx,
                Some(&StateCell::new(if expected["behavior"] == "rtl" {
                    Direction::Rtl
                } else {
                    Direction::Ltr
                })),
            )?;
            fixture
                .authored
                .configure(ctx, layout(&expected["trigger"]))?;
            fixture.authored.root.width(px(520.)).height(px(400.));
            fixture
                .root
                .width(px(520.))
                .height(px(400.))
                .color(theme.tokens.get_val().background);
            let state = SelectState::new(Some("apple".to_owned()));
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
                .inset_left(px(expected["triggerX"]
                    .as_f64()
                    .context("missing browser trigger x")?
                    as f32))
                .inset_top(px(60.))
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
                    align_item_with_trigger: false,
                    layout_direction: Some(StateCell::new(layout(&expected["popup"]))),
                    ..Default::default()
                },
                move |content, _, context| {
                    content.popup_mut().automation_id("direction-popup");
                    for (value, label) in [("apple", "Apple"), ("banana", "Banana")] {
                        let context = context.clone();
                        let theme = item_theme.clone();
                        content
                            .body_mut()
                            .handle()
                            .push_with::<SelectItem, _>(move |item, ctx: &mut BuildContext| {
                                item.configure(
                                    ctx,
                                    &theme,
                                    &context,
                                    SelectItemProps::new(value.to_owned(), label),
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
