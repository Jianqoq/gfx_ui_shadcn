//! Browser comparison for direct native Button content and retained dynamic markers.
use gfx_ui_shadcn::{
    button::{
        ButtonContent, ButtonEvents, ButtonLinkProps, ButtonProps, ButtonSize, ButtonVariant,
    },
    data::{Attributes, DataAttributes},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::{DynChildren, DynChildrenHandle, Svg, Text},
        input::{Key, KeyInput, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationSnapshot, AutomationValue, SemanticRole},
        var::{State, StateCell},
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use std::time::Duration;

const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="currentColor" d="M1 1H15V15H1Z"/></svg>"#;
const CASES: [&str; 10] = [
    "plain", "leading", "trailing", "nested", "explicit", "rtl", "square", "live", "custom", "link",
];

fn parameters() -> (String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
    )
}

#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: DynChildren,
}

fn marker(edge: &str) -> Attributes {
    Attributes::default().with("icon", format!("inline-{edge}"))
}

fn authored_icon(
    host: &DynChildrenHandle,
    name: &'static str,
    source: State<Attributes>,
) -> anyhow::Result<()> {
    host.push_with::<DataAttributes<Svg>, _>(move |icon, ctx| {
        icon.configure(ctx, &source)?;
        icon.root.data(ICON)?;
        icon.root.automation_id(format!("{name}-icon"));
        if name == "explicit" {
            icon.root.width(px(8.)).height(px(8.));
        }
        Ok(())
    })?;
    Ok(())
}

fn authored_label(
    host: &DynChildrenHandle,
    name: &'static str,
    sources: &StateSources,
) -> anyhow::Result<()> {
    let clickable = matches!(name, "plain" | "custom").then(|| sources.clone());
    host.push_with::<Text, _>(move |label, ctx| {
        label
            .text("New message".to_owned())
            .automation_id(format!("{name}-label"));
        if let Some(sources) = clickable {
            label.semantic_value(&sources.child_clicks);
            label.on_clicked(ctx, MouseButton::Left, move |event| {
                sources.child_clicks.set(sources.child_clicks.get_val() + 1);
                if sources.stop_click.get_val() {
                    event.stop_propagation();
                }
                Ok(())
            });
        }
        Ok(())
    })?;
    Ok(())
}

#[derive(Clone)]
struct StateSources {
    markers: State<Attributes>,
    disabled: StateCell<bool>,
    count: StateCell<u32>,
    link_clicks: StateCell<u32>,
    child_clicks: StateCell<u32>,
    stop_click: StateCell<bool>,
}

fn configure_button(
    button: &mut ButtonContent,
    ctx: &mut BuildContext,
    theme: &Theme,
    name: &'static str,
    sources: &StateSources,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    button.automation_id(name);
    if name == "link" {
        let link_clicks = sources.link_clicks.clone();
        let cancel = StateCell::new(false);
        let once = cancel.clone();
        ctx.register_command(
            button.id(),
            &Command::new(
                "cancel-next-navigation",
                "Cancel next navigation",
                move |_| {
                    once.set(true);
                    Ok(())
                },
            ),
        )?;
        button.on_activated(ctx, move |event| {
            if cancel.get_val() {
                cancel.set(false);
                event.prevent_default();
            } else {
                // A plain anchor has no component action. Its default still runs.
                event.prevent_component_action();
            }
            Ok(())
        });
        button.configure_link(
            ctx,
            theme,
            ButtonLinkProps {
                href: "#destination",
                label: "New message",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            move |href, _| {
                assert_eq!(href, "#destination");
                link_clicks.set(link_clicks.get_val() + 1);
                Ok(())
            },
        )?;
        button.root.semantic_value(&sources.link_clicks);
        authored_label(&button.content.handle(), name, sources)?;
        return Ok(());
    }
    let custom_root = name == "custom";
    let count = sources.count.clone();
    button.configure(
        ctx,
        theme,
        ButtonProps {
            accessible_name: Some(name),
            variant: ButtonVariant::Outline,
            size: if name == "square" {
                ButtonSize::Icon
            } else {
                ButtonSize::Default
            },
            native_button: !custom_root,
            disabled: custom_root.then_some(&sources.disabled),
            ..Default::default()
        },
        ButtonEvents::new(move |_| {
            if custom_root {
                count.set(count.get_val() + 1);
            }
            Ok(())
        }),
    )?;
    let host = button.content.handle();
    match name {
        "plain" | "custom" => authored_label(&host, name, sources)?,
        "trailing" => {
            authored_label(&host, name, sources)?;
            authored_icon(&host, name, State::new(marker("end")))?;
        }
        "nested" => {
            host.push_with::<DynChildren, _>(move |nested, _| {
                nested.automation_id("nested-wrap");
                authored_icon(&nested.handle(), name, State::new(marker("start")))?;
                Ok(())
            })
            .map_err(anyhow::Error::new)?;
            authored_label(&host, name, sources)?;
        }
        _ => {
            let marker = if name == "live" {
                sources.markers.clone()
            } else {
                State::new(marker("start"))
            };
            authored_icon(&host, name, marker)?;
            if name != "square" {
                authored_label(&host, name, sources)?;
            }
        }
    }
    Ok(())
}

impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode) = parameters();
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
        theme.motion.set(MotionPolicy::Instant);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .gap(px(10.))
            .flex_direction(flex_column())
            .align_items(align_start());
        self.root
            .surface_mut()
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;
        let sources = StateSources {
            markers: State::new(Attributes::default()),
            disabled: StateCell::new(false),
            count: StateCell::new(0),
            link_clicks: StateCell::new(0),
            child_clicks: StateCell::new(0),
            stop_click: StateCell::new(false),
        };
        self.root
            .automation_id("scene")
            .semantic_value(&sources.count);
        for name in CASES {
            let theme = theme.clone();
            let sources = sources.clone();
            if name == "rtl" {
                self.root
                    .handle()
                    .push_with::<LayoutDirectionProvider<ButtonContent>, _>(move |row, ctx| {
                        row.configure(ctx, LayoutDirection::Rtl)?;
                        configure_button(&mut row.root, ctx, &theme, name, &sources)
                    })?;
            } else {
                self.root
                    .handle()
                    .push_with::<ButtonContent, _>(move |row, ctx| {
                        configure_button(row, ctx, &theme, name, &sources)
                    })?;
            }
        }
        for edge in ["start", "end"] {
            let source = sources.markers.clone();
            ctx.register_command(
                self.id(),
                &Command::new(edge, edge, move |_| {
                    source.set(marker(edge));
                    Ok(())
                }),
            )?;
        }
        let stop_click = sources.stop_click;
        ctx.register_command(
            self.id(),
            &Command::new("stop-click", "Toggle child click propagation", move |_| {
                stop_click.set(!stop_click.get_val());
                Ok(())
            }),
        )?;
        let disabled = sources.disabled;
        ctx.register_command(
            self.id(),
            &Command::new("disable", "Disable custom button", move |_| {
                disabled.set(true);
                Ok(())
            }),
        )?;
        Ok(())
    }
}

fn compare(snapshot: &AutomationSnapshot, id: &str, expected: &Value) {
    let root = snapshot.unique_node_by_automation_id(id).unwrap();
    if id == "link" {
        assert_eq!(root.role, SemanticRole::Link, "buttonVariants anchor role");
        assert_eq!(root.name.as_deref(), Some("New message"));
    } else {
        assert_eq!(root.role, SemanticRole::Button, "{id}");
        assert_eq!(root.name.as_deref(), Some(id));
    }
    for (native_id, part) in [
        (id.to_owned(), "root"),
        (format!("{id}-label"), "label"),
        (format!("{id}-icon"), "icon"),
        ("nested-wrap".to_owned(), "nested"),
    ] {
        if let Some(bounds) = expected[part].as_array() {
            let measured = snapshot
                .unique_node_by_automation_id(&native_id)
                .unwrap()
                .bounds;
            for (axis, (native, browser)) in
                [measured.x, measured.y, measured.width, measured.height]
                    .into_iter()
                    .zip(bounds)
                    .enumerate()
            {
                let browser = browser.as_f64().unwrap();
                assert!(
                    (f64::from(native) - browser).abs() < 0.20,
                    "{id}/{part}/{axis}: native {native}, Chromium {browser}"
                );
            }
        }
    }
}

async fn snapshot(ui: &UiAutomation) -> anyhow::Result<AutomationSnapshot> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    Ok(ui.semantics_snapshot().await?)
}

fn count(snapshot: &AutomationSnapshot) -> f64 {
    if let Some(AutomationValue::Number(value)) = snapshot
        .unique_node_by_automation_id("scene")
        .unwrap()
        .value
    {
        value
    } else {
        panic!("missing activation count")
    }
}

async fn verify_pointer(ui: &UiAutomation, reference: &Value, name: &str) -> anyhow::Result<()> {
    let label_id = format!("{name}-label");
    let before = snapshot(ui).await?;
    let baseline = before
        .unique_node_by_automation_id(&label_id)
        .unwrap()
        .bounds;
    let center = (
        baseline.x + baseline.width / 2.,
        baseline.y + baseline.height / 2.,
    );
    let check = |native: &AutomationSnapshot, phase: &str| {
        let label = native.unique_node_by_automation_id(&label_id).unwrap();
        let offset = f64::from(label.bounds.y - baseline.y);
        let expected = reference[phase].as_f64().unwrap();
        assert!(
            (offset - expected).abs() < 0.05,
            "{name} child {phase}: native {offset}px, Chromium {expected}px"
        );
        assert_eq!(label.value, Some(AutomationValue::Number(0.)));
        assert_eq!(count(native), 0.);
    };

    ui.mouse_down_at(center, MouseButton::Left).await?;
    check(&snapshot(ui).await?, "pressed");
    let outside = (410., 410.);
    ui.move_mouse(outside).await?;
    check(&snapshot(ui).await?, "outside");
    ui.mouse_up_at(outside, MouseButton::Left).await?;
    check(&snapshot(ui).await?, "released");

    ui.mouse_down_at(center, MouseButton::Left).await?;
    let focus_target = if name == "plain" { "custom" } else { "plain" };
    ui.find_by_id(focus_target).await?.focus().await?;
    check(&snapshot(ui).await?, "focusTransferred");
    ui.move_mouse(outside).await?;
    ui.mouse_up_at(outside, MouseButton::Left).await?;
    check(&snapshot(ui).await?, "released");

    ui.mouse_down_at(center, MouseButton::Left).await?;
    check(&snapshot(ui).await?, "pressed");
    ui.reset_input().await?;
    check(&snapshot(ui).await?, "released");
    Ok(())
}

async fn assert_border_pixel(
    ui: &UiAutomation,
    point: (u32, u32, u32, u32),
    expected: &Value,
    phase: &str,
) -> anyhow::Result<()> {
    let actual = ui.screenshot_logical(point).await?.rgba8().to_vec();
    let expected: Vec<_> = expected
        .as_array()
        .unwrap()
        .iter()
        .map(|channel| channel.as_u64().unwrap() as u8)
        .collect();
    assert!(
        actual
            .iter()
            .zip(&expected)
            .all(|(a, b)| a.abs_diff(*b) <= 3),
        "link {phase} border pixel: native {actual:?}, Chromium {expected:?}"
    );
    Ok(())
}

async fn verify_link(ui: &UiAutomation, reference: &Value) -> anyhow::Result<()> {
    let initial = snapshot(ui).await?;
    let initial_label = initial
        .unique_node_by_automation_id("link-label")
        .unwrap()
        .bounds;
    let check = |native: &AutomationSnapshot, phase: &str| {
        let chrome = &reference[phase];
        let link = native.unique_node_by_automation_id("link").unwrap();
        let label = native.unique_node_by_automation_id("link-label").unwrap();
        assert_eq!(link.role, SemanticRole::Link);
        assert_eq!(link.url.as_deref(), chrome["href"].as_str());
        assert_eq!(
            link.focused,
            chrome["focused"].as_bool().unwrap(),
            "{phase}"
        );
        assert_eq!(
            link.value,
            chrome["clicks"].as_f64().map(AutomationValue::Number),
            "{phase}"
        );
        let shift = label.bounds.y - initial_label.y;
        let expected_shift = if chrome["translate"] == "none" {
            0.
        } else {
            1.
        };
        assert!(
            (shift - expected_shift).abs() < 0.05,
            "{phase}: native shift {shift}, Chromium {expected_shift}"
        );
    };

    let link_bounds = initial.unique_node_by_automation_id("link").unwrap().bounds;
    let border_point = (
        (link_bounds.x + link_bounds.width / 2.) as u32,
        link_bounds.y as u32,
        1,
        1,
    );
    let middle_y = (link_bounds.y + link_bounds.height / 2.) as u32;
    for (edge, x, y) in [
        ("top", border_point.0, border_point.1),
        (
            "right",
            (link_bounds.x + link_bounds.width).ceil() as u32 - 1,
            middle_y,
        ),
        (
            "bottom",
            border_point.0,
            (link_bounds.y + link_bounds.height).ceil() as u32 - 1,
        ),
        ("left", link_bounds.x as u32, middle_y),
    ] {
        assert_border_pixel(ui, (x, y, 1, 1), &reference["idleBorder"][edge], edge).await?;
    }
    let (x, y, width, height) = border_point;
    assert_border_pixel(
        ui,
        (x, y - 1, width, height),
        &reference["idleOuterShadow"],
        "outside edge",
    )
    .await?;

    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    check(&snapshot(ui).await?, "tab");
    assert_border_pixel(
        ui,
        border_point,
        &reference["focusedBorder"],
        "focus-visible",
    )
    .await?;
    for (key, down, up) in [
        (NamedKey::Space, "spaceDown", "spaceUp"),
        (NamedKey::Enter, "enterDown", "enterUp"),
    ] {
        let pressed = KeyInput::pressed(Key::Named(key));
        ui.key(pressed.clone()).await?;
        check(&snapshot(ui).await?, down);
        ui.key(pressed.released_version()).await?;
        check(&snapshot(ui).await?, up);
    }

    let center = (
        initial_label.x + initial_label.width / 2.,
        initial_label.y + initial_label.height / 2.,
    );
    ui.mouse_down_at(center, MouseButton::Left).await?;
    check(&snapshot(ui).await?, "pointerDown");
    ui.mouse_up_at(center, MouseButton::Left).await?;
    check(&snapshot(ui).await?, "pointerUp");

    ui.mouse_down_at(center, MouseButton::Left).await?;
    ui.find_by_id("plain").await?.focus().await?;
    check(&snapshot(ui).await?, "blur");
    let outside = (410., 410.);
    ui.move_mouse(outside).await?;
    check(&snapshot(ui).await?, "outside");
    ui.mouse_up_at(outside, MouseButton::Left).await?;
    check(&snapshot(ui).await?, "releasedOutside");
    let mut navigations = reference["releasedOutside"]["clicks"].as_f64().unwrap();
    for step in reference["navigation"].as_array().unwrap() {
        ui.find_by_id("link").await?.focus().await?;
        if step["prevented"] == true {
            ui.invoke_command("cancel-next-navigation").await?;
        }
        if step["gesture"] == "Enter" {
            ui.press_key(Key::Named(NamedKey::Enter)).await?;
        } else {
            ui.click(center, MouseButton::Left).await?;
        }
        if step["hash"] == "#destination" {
            navigations += 1.;
        }
        let link = ui.find_by_id("link").await?.snapshot().await?;
        assert_eq!(
            link.value,
            Some(AutomationValue::Number(navigations)),
            "{step}"
        );
    }
    Ok(())
}

async fn verify(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = parameters();
    let oracle: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/button-content-browser.json"
    ))?;
    let reference = oracle["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["style"] == style && entry["mode"] == mode)
        .unwrap();
    ui.wait_for_id("custom").visible().await?;
    let initial = snapshot(&ui).await?;
    for name in CASES {
        let expected = &reference["initial"][name];
        compare(&initial, name, expected);
        if let Some(rgba) = expected["iconFill"].as_array() {
            let icon_id = format!("{name}-icon");
            let icon = initial.unique_node_by_automation_id(&icon_id).unwrap();
            let position = icon.bounds;
            let pixel = ui
                .screenshot_logical((
                    (position.x + position.width / 2.) as u32,
                    (position.y + position.height / 2.) as u32,
                    1,
                    1,
                ))
                .await?;
            for (actual, expected) in pixel.rgba8().iter().zip(rgba) {
                assert!(
                    actual.abs_diff(expected.as_u64().unwrap() as u8) <= 1,
                    "{name}: inherited SVG ink channel {actual}, expected {expected}"
                );
            }
        }
    }
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-button-content-{style}-{mode}.png"
    ))?;
    let icon = initial
        .unique_node_by_automation_id("live-icon")
        .unwrap()
        .id;
    for phase in reference["live"].as_array().unwrap() {
        ui.invoke_command(phase["edge"].as_str().unwrap()).await?;
        let native = snapshot(&ui).await?;
        compare(&native, "live", phase);
        assert_eq!(
            native.unique_node_by_automation_id("live-icon").unwrap().id,
            icon
        );
    }
    for name in ["plain", "custom"] {
        verify_pointer(&ui, &reference["pointer"][name], name).await?;
    }
    let keys = &reference["keys"];
    let label = initial
        .unique_node_by_automation_id("custom-label")
        .unwrap()
        .bounds;
    let center = (label.x + label.width / 2., label.y + label.height / 2.);
    ui.invoke_command("stop-click").await?;
    ui.click(center, MouseButton::Left).await?;
    let stopped = snapshot(&ui).await?;
    assert_eq!(
        count(&stopped),
        reference["stopped"]["parent"].as_f64().unwrap()
    );
    assert_eq!(
        stopped
            .unique_node_by_automation_id("custom-label")
            .unwrap()
            .value,
        Some(AutomationValue::Number(
            reference["stopped"]["child"].as_f64().unwrap()
        )),
    );
    ui.invoke_command("stop-click").await?;
    ui.click(center, MouseButton::Left).await?;
    assert_eq!(
        count(&snapshot(&ui).await?),
        keys["click"].as_f64().unwrap()
    );
    ui.find_by_id("custom").await?.focus().await?;
    let space = KeyInput::pressed(Key::Named(NamedKey::Space));
    ui.key(space.clone()).await?;
    assert_eq!(count(&snapshot(&ui).await?), keys["down"].as_f64().unwrap());
    ui.key(space.released_version()).await?;
    assert_eq!(count(&snapshot(&ui).await?), keys["up"].as_f64().unwrap());
    ui.mouse_down_at(center, MouseButton::Left).await?;
    ui.invoke_command("disable").await?;
    let held = snapshot(&ui).await?;
    let held_label = held.unique_node_by_automation_id("custom-label").unwrap();
    let offset = f64::from(held_label.bounds.y - label.y);
    let expected = keys["disabledHeld"].as_f64().unwrap();
    assert!(
        (offset - expected).abs() < 0.05,
        "aria-disabled child held: native {offset}px, Chromium {expected}px"
    );
    ui.move_mouse((410., 410.)).await?;
    ui.mouse_up_at((410., 410.), MouseButton::Left).await?;
    let released = snapshot(&ui).await?;
    assert_eq!(
        released
            .unique_node_by_automation_id("custom-label")
            .unwrap()
            .bounds
            .y,
        label.y
    );
    ui.find_by_id("custom").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    let disabled = snapshot(&ui).await?;
    let subject = disabled.unique_node_by_automation_id("custom").unwrap();
    assert!(subject.disabled);
    assert_eq!(subject.focused, keys["focused"].as_bool().unwrap());
    assert_eq!(count(&disabled), keys["disabled"].as_f64().unwrap());
    verify_link(&ui, &reference["link"]).await?;
    println!("Button content verified for {style}/{mode}");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Button content".into(),
        width: 450,
        height: 500,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("button-content").step("Chromium composition", verify),
    );
    AppRunner::new(Demo { window }).run(())
}
