use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    checkable::ChangeDecision,
    data::{Attributes, DataAttributes},
    gfx_ui::{
        Brush, Color,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Svg, Text},
        input::MouseButton,
        interaction::PointerEvents,
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::SemanticRole,
        text::{TextStyle, TextWeight},
        var::{State, StateCell},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
    toggle::{Toggle, ToggleEvents, ToggleProps, ToggleSize, ToggleState, ToggleVariant},
    toggle_group::{ToggleGroup, ToggleGroupEvents, ToggleGroupProps, ToggleGroupState},
};
use std::{collections::HashMap, time::Duration};

const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M5 12h14M12 5v14"/></svg>"#;

#[component(hierarchy:root {icon label})]
struct Content {
    #[child]
    root: Rect,
    #[child]
    icon: DataAttributes<Svg>,
    #[child]
    label: Text,
}

#[component(hierarchy:root {plain group controls {marker_button size_button} status},prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    plain: Toggle,
    #[child]
    group: ToggleGroup,
    #[child]
    controls: Rect,
    #[child]
    marker_button: Button,
    #[child]
    size_button: Button,
    #[child]
    status: Text,
    #[default(Theme::default())]
    theme: Theme,
    #[default(ToggleState::default())]
    plain_state: ToggleState,
    #[default(ToggleGroupState::default())]
    group_state: ToggleGroupState,
    #[default(StateCell::new(ToggleSize::Sm))]
    size: StateCell<ToggleSize>,
    #[default(None)]
    configured: Option<ToggleSize>,
    #[default(State::new(Attributes::default().with("icon", "inline-start")))]
    marker: State<Attributes>,
    #[default(State::new(String::new()))]
    events: State<String>,
}

fn record(events: &State<String>, entry: &str) {
    let mut next = events.get_ref().clone();
    if !next.is_empty() {
        next.push_str(" · ");
    }
    next.push_str(entry);
    events.set(next);
}

fn add_content(
    toggle: &Toggle,
    marker: State<Attributes>,
    events: State<String>,
    explicit: Option<Color>,
) -> anyhow::Result<()> {
    toggle
        .content
        .handle()
        .push_with::<Content, _>(move |child, ctx| {
            let id = if explicit.is_some() {
                "explicit"
            } else {
                "plain"
            };
            child
                .root
                .flex_direction(flex_row())
                .align_items(align_center())
                .gap(px(4.0));
            child.icon.configure(ctx, &marker)?;
            child.icon.root.data(ICON)?;
            child.icon.root.automation_id(format!("{id}-icon"));
            child.label.automation_id(format!("{id}-label"));

            if let Some(color) = explicit {
                ctx.provide_text_style(
                    child.root.id(),
                    TextStyle {
                        color: Some(Brush::Solid(color)),
                        ..Default::default()
                    },
                )?;
                child.icon.root.width(px(24.0)).height(px(24.0));
                child.icon.root.set_pointer_events(PointerEvents::Auto);
                child
                    .label
                    .text("Explicit".to_owned())
                    .font_size(18.0)
                    .line_height(22.0)
                    .weight(TextWeight::BOLD);
            } else {
                child.label.text("Inherited".to_owned());
                let events = events.clone();
                child.root.on_clicked(ctx, MouseButton::Left, move |_| {
                    record(&events, "content");
                    Ok(())
                });
            }
            child
                .icon
                .root
                .on_clicked(ctx, MouseButton::Left, move |event| {
                    if explicit.is_some() {
                        record(&events, "explicit-svg");
                        event.stop_propagation();
                    } else {
                        record(&events, "plain-svg");
                    }
                    Ok(())
                });
            Ok(())
        })?;
    Ok(())
}

impl Scene {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        let size = self.size.get_val();
        if self.configured == Some(size) {
            return Ok(());
        }
        let events = self.events.clone();
        self.plain.configure(
            ctx,
            &self.theme,
            &self.plain_state,
            ToggleProps {
                accessible_name: Some("Inherited"),
                variant: ToggleVariant::Outline,
                size,
                custom: true,
                ..Default::default()
            },
            ToggleEvents::new(move |pressed, _| {
                record(&events, &format!("toggle:{pressed}"));
                Ok(ChangeDecision::Accept)
            }),
        )?;
        let events = self.events.clone();
        self.group.configure(
            &self.theme,
            &self.group_state,
            ToggleGroupProps {
                variant: Some(ToggleVariant::Outline),
                size: Some(size),
                spacing: 0.0,
                ..Default::default()
            },
            ToggleGroupEvents::new(move |_, _| {
                record(&events, "group");
                Ok(ChangeDecision::Accept)
            }),
        )?;
        self.configured = Some(size);
        Ok(())
    }
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let dark = std::env::var_os("SHADCN_DARK").is_some();
        self.theme
            .set_mode(if dark { Mode::Dark } else { Mode::Light });
        if std::env::var_os("SHADCN_VEGA").is_some() {
            self.theme.style.set(Style::Vega);
        }
        self.theme.motion.set(MotionPolicy::Instant);
        let tokens = self.theme.tokens.get_val();
        self.root
            .color(tokens.background)
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(16.0))
            .align_items(align_start())
            .flex_direction(flex_column());
        let (ambient, override_color) = if dark {
            (Color::rgb(99, 181, 163), Color::rgb(237, 145, 202))
        } else {
            (Color::rgb(36, 113, 106), Color::rgb(161, 38, 118))
        };
        ctx.provide_text_style(
            self.root.id(),
            TextStyle {
                color: Some(Brush::Solid(ambient)),
                ..Default::default()
            },
        )?;
        self.prepare(ctx)?;
        self.plain.automation_id("plain");
        add_content(&self.plain, self.marker.clone(), self.events.clone(), None)?;

        let theme = self.theme.clone();
        let events = self.events.clone();
        self.group
            .handle()
            .push_with("explicit", move |item, ctx| {
                let press = events.clone();
                item.configure(
                    ctx,
                    &theme,
                    &ToggleState::default(),
                    ToggleProps {
                        accessible_name: Some("Explicit"),
                        custom: true,
                        ..Default::default()
                    },
                    ToggleEvents::new(move |_, _| {
                        record(&press, "item");
                        Ok(ChangeDecision::Accept)
                    }),
                )?;
                item.automation_id("explicit");
                add_content(
                    item,
                    State::new(Attributes::default().with("icon", "inline-end")),
                    events,
                    Some(override_color),
                )?;
                Ok(())
            })?;

        self.controls.flex_direction(flex_row()).gap(px(8.0));
        ctx.provide_text_style(
            self.controls.id(),
            TextStyle {
                color: Some(Brush::Solid(tokens.foreground)),
                ..Default::default()
            },
        )?;
        let marker = self.marker.clone();
        self.marker_button.configure(
            ctx,
            &self.theme,
            ButtonProps {
                label: "Marker",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                let start = marker.get_ref().get("icon") == Some("inline-start");
                marker.set(if start {
                    Attributes::default().with("icon", "inline-end")
                } else {
                    Attributes::default()
                });
                Ok(())
            }),
        )?;
        self.marker_button.automation_id("marker");
        let size = self.size.clone();
        self.size_button.configure(
            ctx,
            &self.theme,
            ButtonProps {
                label: "Size",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                size.set(ToggleSize::Lg);
                Ok(())
            }),
        )?;
        self.size_button.automation_id("size");
        self.status
            .automation_id("events")
            .semantic_role(SemanticRole::Label)
            .semantic_value(&self.events)
            .text(&self.events)
            .color(tokens.foreground)
            .font_size(16.0)
            .line_height(24.0);
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct ToggleInheritanceApp {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "shadcn/ui · Toggle content inheritance".into(),
        width: 420,
        height: 240,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("toggle-inheritance").step(
            "Inherited and explicit styles",
            |ui| async move {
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
                    "../tests/fixtures/toggle-inheritance-browser.json"
                ))?;
                let report = oracle["reports"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|report| report["style"] == style && report["mode"] == mode)
                    .unwrap();
                let mut retained = HashMap::new();
                ui.wait_for_id("plain").visible().await?;
                for expected in report["phases"].as_array().unwrap() {
                    let phase = expected["action"].as_str().unwrap();
                    match phase {
                        "initial" => ui.move_mouse((390.0, 200.0)).await?,
                        "hover" => {
                            let b = ui.find_by_id("plain").await?.snapshot().await?.bounds;
                            ui.move_mouse((b.x + b.width / 2.0, b.y + b.height / 2.0))
                                .await?;
                        }
                        "click-plain" | "click-explicit" => {
                            let icon = if phase == "click-plain" {
                                "plain-icon"
                            } else {
                                "explicit-icon"
                            };
                            let b = ui.find_by_id(icon).await?.snapshot().await?.bounds;
                            let point = (b.x + b.width / 2.0, b.y + b.height / 2.0);
                            ui.mouse_down_at(point, MouseButton::Left).await?;
                            ui.mouse_up_at(point, MouseButton::Left).await?;
                            if phase == "click-plain" {
                                ui.move_mouse((390.0, 200.0)).await?;
                            }
                        }
                        "size" => ui.find_by_id("size").await?.click().await?,
                        "marker-end" | "marker-clear" => {
                            ui.find_by_id("marker").await?.click().await?
                        }
                        _ => panic!("Unknown phase {phase}"),
                    }
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let snapshot = ui.semantics_snapshot().await?;
                    let log = expected["events"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|value| value.as_str().unwrap())
                        .collect::<Vec<_>>()
                        .join(" · ");
                    let status = snapshot.unique_node_by_automation_id("events").unwrap();
                    assert_eq!(status.value.as_ref(), Some(&log.into()), "{phase}");
                    for item in expected["boxes"].as_array().unwrap() {
                        let id = item["id"].as_str().unwrap();
                        let root = snapshot.unique_node_by_automation_id(id).unwrap();
                        let bounds = root.bounds;
                        assert_eq!(root.pressed, item["pressed"].as_bool(), "{phase}: {id}");
                        for part in ["box", "label", "icon"] {
                            let node_id = if part == "box" {
                                id.to_owned()
                            } else {
                                format!("{id}-{part}")
                            };
                            let node = snapshot.unique_node_by_automation_id(&node_id).unwrap();
                            if let Some(original) = retained.insert(node_id.clone(), node.id) {
                                assert_eq!(node.id, original, "{phase}: {node_id} identity");
                            }
                            let b = node.bounds;
                            let actual = if part == "box" {
                                [b.x, b.y, b.width, b.height]
                            } else {
                                [b.x - bounds.x, b.y - bounds.y, b.width, b.height]
                            };
                            for (axis, (native, browser)) in actual
                                .into_iter()
                                .zip(item[part].as_array().unwrap())
                                .enumerate()
                            {
                                let browser = browser.as_f64().unwrap();
                                assert!(
                                    (f64::from(native) - browser).abs() <= 1.0,
                                    "{phase}: {node_id}[{axis}] native {native}, browser {browser}"
                                );
                            }
                        }
                    }
                    if matches!(phase, "initial" | "hover" | "click-plain") {
                        ui.screenshot_full().await?.save(format!(
                            "artifacts/native-toggle-inheritance-{style}-{mode}-{phase}.png"
                        ))?;
                    }
                }
                Ok(())
            },
        ),
    );
    AppRunner::new(ToggleInheritanceApp { window }).run(())
}
