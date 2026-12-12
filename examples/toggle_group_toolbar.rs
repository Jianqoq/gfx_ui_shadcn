use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::Rect,
        input::{Key, KeyInput, ModifiersState, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{SemanticOrientation, SemanticRole},
        var::StateCell,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
    toggle::{ToggleEvents, ToggleProps, ToggleState, ToggleVariant},
    toggle_group::{
        Orientation, ToggleGroup, ToggleGroupEvents, ToggleGroupProps, ToggleGroupState,
    },
    toolbar::{Toolbar, ToolbarButton, ToolbarGroup, ToolbarState},
};
use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

static ACTIVATIONS: AtomicUsize = AtomicUsize::new(0);

fn profile() -> (&'static str, &'static str, String) {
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
    let scenario = std::env::var("SHADCN_TOOLBAR_SCENARIO").unwrap_or_else(|_| "horizontal".into());
    (style, mode, scenario)
}

#[component(hierarchy:root {before toolbar after})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    before: Button,
    #[child]
    toolbar: DirectionProvider<Toolbar>,
    #[child]
    after: Button,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, scenario) = profile();
        let theme = Theme::default();
        theme.set_mode(if mode == "dark" {
            Mode::Dark
        } else {
            Mode::Light
        });
        if style == "vega" {
            theme.style.set(Style::Vega);
        }
        theme.motion.set(MotionPolicy::Instant);
        let vertical = scenario == "vertical";
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(16.0))
            .flex_direction(flex_row())
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        for (button, id, label) in [
            (&mut self.before, "before", "Before"),
            (&mut self.after, "after", "After"),
        ] {
            button.configure(ctx, &theme, outline(label), ButtonEvents::default())?;
            button.automation_id(id);
        }
        self.toolbar.configure(
            ctx,
            Some(&StateCell::new(if scenario == "rtl" {
                Direction::Rtl
            } else {
                Direction::Ltr
            })),
        )?;
        let toolbar = &mut self.toolbar.root;
        let toolbar_state = ToolbarState {
            orientation: StateCell::new(if vertical {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            }),
            loop_focus: StateCell::new(!vertical),
            ..Default::default()
        };
        toolbar.configure(&toolbar_state, "Formatting")?;
        toolbar.automation_id("toolbar");
        toolbar.content.gap(px(8.0));
        if vertical {
            toolbar.content.align_items(align_start());
        }
        let children = toolbar.content.handle();
        add_button(&children, &theme, "start", "Start", false)?;

        let formatting_theme = theme.clone();
        let group_state = StateCell::new(false);
        let disabled = group_state.clone();
        children.push_with::<ToolbarGroup, _>(move |group, _| {
            group.configure(&disabled);
            group.automation_id("section");
            group
                .content
                .handle()
                .push_with::<ToggleGroup, _>(move |toggles, _| {
                    let state = ToggleGroupState {
                        orientation: StateCell::new(Orientation::Vertical),
                        loop_focus: StateCell::new(false),
                        ..Default::default()
                    };
                    toggles.configure(
                        &formatting_theme,
                        &state,
                        ToggleGroupProps {
                            accessible_name: Some("Formatting options"),
                            variant: Some(ToggleVariant::Outline),
                            spacing: 0.0,
                            ..Default::default()
                        },
                        ToggleGroupEvents::default(),
                    )?;
                    toggles.automation_id("toggles");
                    for (id, label, disabled) in [
                        ("bold", "Bold", false),
                        ("italic", "Italic", true),
                        ("underline", "Underline", false),
                    ] {
                        let theme = formatting_theme.clone();
                        toggles
                            .handle()
                            .push_with(id, move |toggle, ctx| {
                                let state = ToggleState {
                                    disabled: StateCell::new(disabled),
                                    ..Default::default()
                                };
                                toggle.configure(
                                    ctx,
                                    &theme,
                                    &state,
                                    ToggleProps {
                                        label,
                                        ..Default::default()
                                    },
                                    ToggleEvents::default(),
                                )?;
                                toggle.automation_id(id);
                                Ok(())
                            })
                            .map_err(anyhow::Error::new)?;
                    }
                    Ok(())
                })
                .map_err(anyhow::Error::new)?;
            Ok(())
        })?;
        add_button(&children, &theme, "soft", "Unavailable", true)?;
        add_button(&children, &theme, "end", "End", false)?;

        for (id, disabled) in [
            ("group-state", group_state),
            ("toolbar-state", toolbar_state.disabled),
        ] {
            ctx.register_command(
                self.id(),
                &Command::new(id, id, move |_| {
                    disabled.set(!disabled.get_val());
                    Ok(())
                }),
            )?;
        }
        Ok(())
    }
}

fn outline(label: &str) -> ButtonProps<'_> {
    ButtonProps {
        label,
        variant: ButtonVariant::Outline,
        ..Default::default()
    }
}

fn add_button(
    children: &gfx_ui_shadcn::gfx_ui::elements::DynChildrenHandle,
    theme: &Theme,
    id: &'static str,
    label: &'static str,
    disabled: bool,
) -> anyhow::Result<()> {
    let theme = theme.clone();
    children.push_with::<ToolbarButton, _>(move |button, ctx| {
        let disabled = StateCell::new(disabled);
        // Replacing the Button must leave one active navigation and activation path.
        button.configure(
            ctx,
            &theme,
            outline(label),
            ButtonEvents::new(|_| anyhow::bail!("retired toolbar action")),
            false,
        )?;
        button.configure(
            ctx,
            &theme,
            ButtonProps {
                disabled: Some(&disabled),
                ..outline(label)
            },
            ButtonEvents::new(move |_| {
                if matches!(id, "soft" | "end") {
                    ACTIVATIONS.fetch_add(1, Ordering::Relaxed);
                }
                Ok(())
            }),
            true,
        )?;
        button.automation_id(id);
        Ok(())
    })?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct SampleApp {
    window: Window<Scene>,
}

fn key(raw: &str) -> (ModifiersState, Key) {
    let (mods, key) = match raw.split_once('+') {
        Some(("Shift", rest)) => (ModifiersState::SHIFT, rest),
        Some(("Control", rest)) => (ModifiersState::CONTROL, rest),
        Some(pair) => panic!("Unexpected modifier {pair:?}"),
        None => (ModifiersState::empty(), raw),
    };
    let key = match key {
        "ArrowLeft" => NamedKey::ArrowLeft,
        "ArrowRight" => NamedKey::ArrowRight,
        "ArrowDown" => NamedKey::ArrowDown,
        "ArrowUp" => NamedKey::ArrowUp,
        "Tab" => NamedKey::Tab,
        "Home" => NamedKey::Home,
        "Enter" => NamedKey::Enter,
        "Space" => NamedKey::Space,
        _ => panic!("Unexpected key {key}"),
    };
    (mods, Key::Named(key))
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "ToggleGroup toolbar".into(),
        width: 680,
        height: 330,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("toggle-group-toolbar").step(
            "Chromium focus and selection",
            |ui| async move {
                let (style, mode, scenario) = profile();
                let oracle: serde_json::Value = serde_json::from_str(include_str!(
                    "../tests/fixtures/toggle-group-toolbar-browser.json"
                ))?;
                let report = oracle["reports"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|row| {
                        row["style"] == style && row["mode"] == mode && row["scenario"] == scenario
                    })
                    .unwrap();
                ui.wait_for_id("after").visible().await?;
                ui.move_mouse((642.0, 280.0)).await?;
                let mut held = None;
                for expected in report["phases"].as_array().unwrap() {
                    let phase = expected["phase"].as_str().unwrap();
                    for action in expected["actions"].as_array().unwrap() {
                        let (method, arg) = action.as_str().unwrap().split_once(':').unwrap();
                        match method {
                            "focus" => ui.find_by_id(arg).await?.focus().await?,
                            "script" => ui.invoke_command(arg).await?,
                            "key" => {
                                let (mods, key) = key(arg);
                                ui.set_modifiers(mods).await?;
                                ui.press_key(key).await?;
                                ui.set_modifiers(ModifiersState::empty()).await?;
                            }
                            "down" => {
                                let (_, key) = key(arg);
                                let input = KeyInput::pressed(key).repeat(held.is_some());
                                ui.key(input.clone()).await?;
                                held = Some(input);
                            }
                            "up" => {
                                let input: KeyInput = held.take().expect("the scenario holds this key");
                                let (_, expected) = key(arg);
                                assert_eq!(input.logical_key, expected);
                                ui.key(input.released_version()).await?;
                            }
                            _ => panic!("Unexpected action {method}"),
                        }
                    }
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let snapshot = ui.semantics_snapshot().await?;
                    let focused = snapshot
                        .nodes
                        .iter()
                        .find(|node| node.focused)
                        .and_then(|node| node.automation_id.as_deref());
                    assert_eq!(focused, expected["focus"].as_str(), "{phase}: focused");
                    let toolbar = snapshot.unique_node_by_automation_id("toolbar").unwrap();
                    assert_eq!(toolbar.role, SemanticRole::Toolbar, "{phase}: toolbar role");
                    assert_eq!(
                        toolbar.name.as_deref(),
                        expected["name"].as_str(),
                        "{phase}: toolbar name"
                    );
                    let orientation = if expected["orientation"] == "vertical" {
                        SemanticOrientation::Vertical
                    } else {
                        SemanticOrientation::Horizontal
                    };
                    assert_eq!(
                        toolbar.orientation,
                        Some(orientation),
                        "{phase}: orientation"
                    );
                    for group in ["section", "toggles"] {
                        let node = snapshot.unique_node_by_automation_id(group).unwrap();
                        assert_eq!(node.role, SemanticRole::Group, "{phase}: {group} role");
                        assert!(!node.focusable, "{phase}: {group} only delegates focus");
                    }
                    assert_eq!(
                        ACTIVATIONS.load(Ordering::Relaxed) as u64,
                        expected["activations"].as_u64().unwrap(),
                        "{phase}: activation gate",
                    );
                    for item in expected["items"].as_array().unwrap() {
                        let id = item["id"].as_str().unwrap();
                        let native = snapshot.unique_node_by_automation_id(id).unwrap();
                        assert_eq!(native.role, SemanticRole::Button, "{phase}: {id} role");
                        assert_eq!(
                            Some(native.disabled),
                            item["disabled"].as_bool(),
                            "{phase}: {id} disabled"
                        );
                        assert_eq!(
                            Some(native.focusable),
                            item["focusable"].as_bool(),
                            "{phase}: {id} focusable"
                        );
                        assert_eq!(
                            native.pressed,
                            item["pressed"].as_bool(),
                            "{phase}: {id} pressed"
                        );
                        for (native, browser) in [
                            native.bounds.x,
                            native.bounds.y,
                            native.bounds.width,
                            native.bounds.height,
                        ]
                        .into_iter()
                        .zip(item["box"].as_array().unwrap())
                        {
                            let browser = browser.as_f64().unwrap();
                            assert!(
                                (f64::from(native) - browser).abs() <= 1.0,
                                "{phase}: {id} geometry, native {native}, browser {browser}"
                            );
                        }
                    }
                    if (scenario == "horizontal" && phase == "exit-group")
                        || (scenario == "vertical" && phase == "skip-disabled-toggle")
                    {
                        if scenario == "horizontal" {
                        let mut text_ink = Vec::new();
                        for id in ["soft", "end"] {
                            let bounds = snapshot.unique_node_by_automation_id(id).unwrap().bounds;
                            let image = ui.screenshot_logical((
                                bounds.x.round() as u32 + 7,
                                bounds.y.round() as u32 + 8,
                                bounds.width.round() as u32 - 14,
                                bounds.height.round() as u32 - 16,
                            )).await?;
                            let brightness = image.rgba8().as_chunks::<4>().0.iter().map(|rgba| {
                                (u16::from(rgba[0]) + u16::from(rgba[1]) + u16::from(rgba[2])) / 3
                            });
                            text_ink.push(if mode == "light" {
                                brightness.min().unwrap()
                            } else {
                                brightness.max().unwrap()
                            });
                        }
                        assert!(
                            text_ink[0].abs_diff(text_ink[1]) <= 16,
                            "focusable aria-disabled button must keep normal text contrast: {text_ink:?}"
                        );
                    }
                        ui.screenshot_full().await?.save(format!(
                            "artifacts/native-toggle-group-toolbar-{style}-{mode}-{scenario}.png"
                        ))?;
                    }
                }
                println!("Toolbar keyboard verified for {style}/{mode}/{scenario}");
                Ok(())
            },
        ),
    );
    AppRunner::new(SampleApp { window }).run(())
}
