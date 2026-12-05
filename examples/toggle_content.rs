use gfx_ui_shadcn::{
    checkable::ChangeDecision,
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::SemanticRole,
        var::State,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
    toggle::{Toggle, ToggleEvents, ToggleProps, ToggleState, ToggleVariant},
    toggle_group::{ToggleGroup, ToggleGroupEvents, ToggleGroupProps, ToggleGroupState},
};
use std::time::Duration;

#[component(hierarchy:root {inner {text} passive})]
struct Content {
    #[child]
    root: Rect,
    #[child]
    inner: Rect,
    #[child]
    text: Text,
    #[child]
    passive: Text,
}

#[component(hierarchy:root {toggle group status})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    toggle: Toggle,
    #[child]
    group: ToggleGroup,
    #[child]
    status: Text,
    #[default(State::new(String::new()))]
    events: State<String>,
}

fn record(events: &State<String>, entry: &str) {
    let mut next = events.get_ref().clone();
    if !next.is_empty() {
        next.push(' ');
    }
    next.push_str(entry);
    events.set(next);
}

fn add_content(
    toggle: &Toggle,
    events: State<String>,
    id: &'static str,
    label: &'static str,
    stop_propagation: bool,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    let foreground = toggle.foreground();
    toggle
        .content
        .handle()
        .push_with::<Content, _>(move |child, ctx| {
            child.inner.automation_id(id);
            child
                .text
                .text(label.to_owned())
                .color(&foreground)
                .family(FONT_FAMILY)
                .font_size(14.0)
                .line_height(20.0)
                .weight(gfx_ui_shadcn::gfx_ui::text::TextWeight::MEDIUM);
            let recorded = events.clone();
            child
                .inner
                .on_clicked(ctx, MouseButton::Left, move |event| {
                    record(&recorded, id);
                    if stop_propagation {
                        event.stop_propagation();
                    }
                    Ok(())
                });
            child.passive.visible(id == "child");
            if id == "child" {
                child.root.flex_direction(flex_row()).gap(px(4.0));
                child
                    .passive
                    .automation_id("passive")
                    .text("Mate".to_owned())
                    .color(&foreground)
                    .family(FONT_FAMILY)
                    .font_size(14.0)
                    .line_height(20.0)
                    .weight(gfx_ui_shadcn::gfx_ui::text::TextWeight::MEDIUM);
                child.root.on_clicked(ctx, MouseButton::Left, move |_| {
                    record(&events, "wrapper");
                    Ok(())
                });
            }
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    Ok(())
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let dark = std::env::var_os("SHADCN_DARK").is_some();
        let mode = if dark { Mode::Dark } else { Mode::Light };
        let tokens = Tokens::neutral(mode);
        let theme = Theme::default();
        theme.set_mode(mode);
        theme.motion.set(MotionPolicy::Instant);
        if std::env::var_os("SHADCN_VEGA").is_some() {
            theme.style.set(Style::Vega);
        }
        self.root
            .color(tokens.background)
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(16.0))
            .align_items(align_start())
            .flex_direction(flex_column());
        let events = self.events.clone();
        self.toggle.configure(
            ctx,
            &theme,
            &ToggleState::default(),
            ToggleProps {
                custom: true,
                accessible_name: Some("Custom Toggle"),
                variant: ToggleVariant::Outline,
                ..Default::default()
            },
            ToggleEvents::new(move |pressed, _| {
                record(&events, &format!("change:{pressed}"));
                Ok(ChangeDecision::Accept)
            }),
        )?;
        self.toggle.automation_id("toggle");
        add_content(
            &self.toggle,
            self.events.clone(),
            "child",
            "Click target",
            false,
        )?;
        add_content(&self.toggle, self.events.clone(), "stopped", "Stop", true)?;

        let group_events = self.events.clone();
        self.group.configure(
            &theme,
            &ToggleGroupState::default(),
            ToggleGroupProps {
                variant: Some(ToggleVariant::Outline),
                ..Default::default()
            },
            ToggleGroupEvents::new(move |values, _| {
                record(&group_events, &format!("group:{}", values.join(",")));
                Ok(ChangeDecision::Accept)
            }),
        )?;
        let events = self.events.clone();
        self.group.handle().push_with("item", move |item, ctx| {
            let change = events.clone();
            item.configure(
                ctx,
                &theme,
                &ToggleState::default(),
                ToggleProps {
                    custom: true,
                    accessible_name: Some("Grouped Toggle"),
                    ..Default::default()
                },
                ToggleEvents::new(move |pressed, _| {
                    record(&change, &format!("item:{pressed}"));
                    Ok(ChangeDecision::Accept)
                }),
            )?;
            item.automation_id("item");
            add_content(item, events, "group-child", "Grouped target", false)
        })?;
        self.status
            .text(&self.events)
            .color(tokens.foreground)
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .semantic_role(SemanticRole::Label)
            .semantic_value(&self.events)
            .automation_id("events");
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct ToggleContentApp {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "shadcn/ui · Toggle content".into(),
        width: 400,
        height: 260,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("toggle-content").step("Authored child click", |ui| async move {
            let style = if std::env::var_os("SHADCN_VEGA").is_some() {
                "vega"
            } else {
                "nova"
            };
            let mode = if std::env::var_os("SHADCN_DARK").is_some() {
                "dark"
            } else {
                "light"
            };
            let oracle: serde_json::Value = serde_json::from_str(include_str!(
                "../tests/fixtures/toggle-content-browser.json"
            ))?;
            let report = oracle["reports"]
                .as_array()
                .unwrap()
                .iter()
                .find(|report| report["style"] == style && report["mode"] == mode)
                .unwrap();
            ui.wait_for_id("child").visible().await?;
            let target = ui.find_by_id("child").await?;
            let bounds = target.snapshot().await?.bounds;
            let point = (
                bounds.x + bounds.width / 2.0,
                bounds.y + bounds.height / 2.0,
            );
            for expected in report["phases"].as_array().unwrap() {
                let phase = expected["phase"].as_str().unwrap();
                match phase {
                    "initial" => {}
                    "child" => target.click().await?,
                    "space" => ui.press_key(Key::Named(NamedKey::Space)).await?,
                    "stopped" => ui.find_by_id("stopped").await?.click().await?,
                    "secondary" => {
                        ui.mouse_down_at(point, MouseButton::Right).await?;
                        ui.mouse_up_at(point, MouseButton::Right).await?;
                    }
                    "release-outside" => {
                        ui.mouse_down_at(point, MouseButton::Left).await?;
                        ui.mouse_up_at((360.0, 230.0), MouseButton::Left).await?;
                    }
                    "group-child" => ui.find_by_id("group-child").await?.click().await?,
                    phase => {
                        let (from, to) = match phase {
                            "cross-sibling" => ("child", "stopped"),
                            "cross-sibling-reverse" => ("stopped", "child"),
                            "cross-nested" => ("child", "passive"),
                            "cross-nested-reverse" => ("passive", "child"),
                            "cross-control" => ("child", "group-child"),
                            _ => panic!("Unknown browser phase: {phase}"),
                        };
                        let from = ui.find_by_id(from).await?.snapshot().await?.bounds;
                        let to = ui.find_by_id(to).await?.snapshot().await?.bounds;
                        ui.mouse_down_at(
                            (from.x + from.width / 2.0, from.y + from.height / 2.0),
                            MouseButton::Left,
                        )
                        .await?;
                        ui.mouse_up_at(
                            (to.x + to.width / 2.0, to.y + to.height / 2.0),
                            MouseButton::Left,
                        )
                        .await?;
                    }
                }
                ui.wait_until_idle(Duration::from_secs(2)).await?;
                for id in ["toggle", "item"] {
                    let node = ui.find_by_id(id).await?.snapshot().await?;
                    assert_eq!(
                        node.pressed,
                        expected[id]["pressed"].as_bool(),
                        "{phase}: {id} pressed"
                    );
                    assert_eq!(
                        Some(node.focused),
                        expected[id]["focused"].as_bool(),
                        "{phase}: {id} focus"
                    );
                    for (axis, measured) in [
                        ("x", node.bounds.x),
                        ("y", node.bounds.y),
                        ("width", node.bounds.width),
                        ("height", node.bounds.height),
                    ] {
                        let reference = expected[id]["bounds"][axis].as_f64().unwrap();
                        assert!(
                            (f64::from(measured) - reference).abs() <= 1.0,
                            "{phase}: {id} {axis} {measured}, Chromium {reference}"
                        );
                    }
                }
                let log = expected["log"].as_str().unwrap();
                if !log.is_empty() {
                    ui.wait_for_id("events").value(log).await?;
                }
            }
            ui.move_mouse((360.0, 230.0)).await?;
            ui.wait_until_idle(Duration::from_secs(2)).await?;
            ui.screenshot_full().await?.save(format!(
                "artifacts/native-toggle-content-{style}-{mode}.png"
            ))?;
            Ok(())
        }),
    );
    AppRunner::new(ToggleContentApp { window }).run(())
}
