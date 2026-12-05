use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        var::StateCell,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
    toggle::{
        Toggle, ToggleEvents, ToggleIconPosition, ToggleProps, ToggleSize, ToggleState,
        ToggleVariant,
    },
    toggle_group::{
        Orientation, ToggleGroup, ToggleGroupEvents, ToggleGroupProps, ToggleGroupState,
    },
};
use std::{collections::HashMap, time::Duration};

const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 12h16m-6-6 6 6-6 6"/></svg>"#;

fn configure_toggle(
    toggle: &mut Box<Toggle>,
    ctx: &mut BuildContext,
    theme: &Theme,
    id: &str,
    props: ToggleProps<'_>,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    toggle.configure(
        ctx,
        theme,
        &ToggleState::default(),
        props,
        ToggleEvents::default(),
    )?;
    toggle.automation_id(id);
    toggle.label.automation_id(format!("{id}-label"));
    if props.icon.is_some() {
        let icon = if props.icon_position == ToggleIconPosition::InlineEnd {
            &mut toggle.trailing
        } else {
            &mut toggle.leading
        };
        icon.automation_id(format!("{id}-icon"));
    }
    Ok(())
}

fn group_item(
    group: &ToggleGroup,
    theme: &Theme,
    id: &'static str,
    label: &'static str,
    marker: Option<ToggleIconPosition>,
) -> anyhow::Result<()> {
    let theme = theme.clone();
    group.handle().push_with(id, move |item, ctx| {
        configure_toggle(
            item,
            ctx,
            &theme,
            id,
            ToggleProps {
                label,
                icon: marker.map(|_| ICON),
                icon_position: marker.unwrap_or_default(),
                ..Default::default()
            },
        )
    })?;
    Ok(())
}

#[component(hierarchy:root {start end local joined vertical controls {layout_button keys_button}})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    start: Toggle,
    #[child]
    end: Toggle,
    #[child]
    local: LayoutDirectionProvider<Toggle>,
    #[child]
    joined: ToggleGroup,
    #[child]
    vertical: ToggleGroup,
    #[child]
    controls: Rect,
    #[child]
    layout_button: Button,
    #[child]
    keys_button: Button,
    #[default(StateCell::new(LayoutDirection::Ltr))]
    layout: StateCell<LayoutDirection>,
    #[default(StateCell::new(Direction::Ltr))]
    keys: StateCell<Direction>,
}

impl Panel {
    fn configure(&mut self, ctx: &mut BuildContext) -> anyhow::Result<()> {
        let dark = std::env::var_os("SHADCN_DARK").is_some();
        let mode = if dark { Mode::Dark } else { Mode::Light };
        let theme = Theme::default();
        theme.set_mode(mode);
        theme.motion.set(MotionPolicy::Instant);
        if std::env::var_os("SHADCN_VEGA").is_some() {
            theme.style.set(Style::Vega);
        }
        self.root
            .color(Tokens::neutral(mode).background)
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(12.0));
        self.controls
            .flex_direction(flex_row())
            .layout_direction(&self.layout)
            .gap(px(8.0));

        configure_toggle(
            &mut self.start,
            ctx,
            &theme,
            "start",
            ToggleProps {
                label: "Start",
                icon: Some(ICON),
                icon_position: ToggleIconPosition::InlineStart,
                size: ToggleSize::Sm,
                variant: ToggleVariant::Outline,
                ..Default::default()
            },
        )?;
        configure_toggle(
            &mut self.end,
            ctx,
            &theme,
            "end",
            ToggleProps {
                label: "End",
                icon: Some(ICON),
                icon_position: ToggleIconPosition::InlineEnd,
                size: ToggleSize::Lg,
                variant: ToggleVariant::Outline,
                ..Default::default()
            },
        )?;
        self.local.configure(ctx, LayoutDirection::Ltr)?;
        configure_toggle(
            &mut self.local.root,
            ctx,
            &theme,
            "local",
            ToggleProps {
                label: "Local LTR",
                icon: Some(ICON),
                icon_position: ToggleIconPosition::InlineStart,
                variant: ToggleVariant::Outline,
                ..Default::default()
            },
        )?;
        let joined = ToggleGroupProps {
            variant: Some(ToggleVariant::Outline),
            spacing: 0.0,
            ..Default::default()
        };
        self.joined.configure(
            &theme,
            &ToggleGroupState::default(),
            joined,
            ToggleGroupEvents::default(),
        )?;
        group_item(
            &self.joined,
            &theme,
            "joined-a",
            "A",
            Some(ToggleIconPosition::InlineStart),
        )?;
        group_item(&self.joined, &theme, "joined-b", "B", None)?;
        group_item(
            &self.joined,
            &theme,
            "joined-c",
            "C",
            Some(ToggleIconPosition::InlineEnd),
        )?;
        let vertical = ToggleGroupState::default();
        vertical.orientation.set(Orientation::Vertical);
        self.vertical
            .configure(&theme, &vertical, joined, ToggleGroupEvents::default())?;
        group_item(
            &self.vertical,
            &theme,
            "vertical-x",
            "Short",
            Some(ToggleIconPosition::InlineStart),
        )?;
        group_item(
            &self.vertical,
            &theme,
            "vertical-y",
            "Longer label",
            Some(ToggleIconPosition::InlineEnd),
        )?;

        let layout = self.layout.clone();
        self.layout_button.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Layout",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                layout.set(match layout.get_val() {
                    LayoutDirection::Ltr => LayoutDirection::Rtl,
                    LayoutDirection::Rtl => LayoutDirection::Ltr,
                });
                Ok(())
            }),
        )?;
        self.layout_button.automation_id("layout");
        let keys = self.keys.clone();
        self.keys_button.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Keys",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                keys.set(match keys.get_val() {
                    Direction::Ltr => Direction::Rtl,
                    Direction::Rtl => Direction::Ltr,
                });
                Ok(())
            }),
        )?;
        self.keys_button.automation_id("keys");
        Ok(())
    }
}

#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: DirectionProvider<LayoutDirectionProvider<Panel>>,
}
impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let keys = self.root.root.root.keys.clone();
        let layout = self.root.root.root.layout.clone();
        self.root.configure(ctx, Some(&keys))?;
        self.root.root.configure(ctx, &layout)?;
        self.root.root.root.configure(ctx)
    }
}

#[app(hierarchy:window,args:())]
struct ToggleDirectionApp {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "shadcn/ui · Toggle inline direction".into(),
        width: 420,
        height: 450,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("toggle-direction").step("Independent visual and keyboard direction", |ui| async move {
            let style = if std::env::var_os("SHADCN_VEGA").is_some() { "vega" } else { "nova" };
            let mode = if std::env::var_os("SHADCN_DARK").is_some() { "dark" } else { "light" };
            let oracle: serde_json::Value = serde_json::from_str(include_str!("../tests/fixtures/toggle-direction-browser.json"))?;
            let report = oracle["reports"].as_array().unwrap().iter()
                .find(|report| report["style"] == style && report["mode"] == mode).unwrap();
            let mut identities = HashMap::new();
            let right = Key::Named(NamedKey::ArrowRight);
            ui.wait_for_id("start").visible().await?;
            let start = ui.find_by_id("start").await?;
            for expected in report["phases"].as_array().unwrap() {
                let phase = expected["phase"].as_str().unwrap();
                match expected["action"].as_str() {
                    None => {}
                    Some("rtl-layout") => {
                        ui.find_by_id("layout").await?.click().await?;
                        ui.find_by_id("joined-b").await?.focus().await?;
                    }
                    Some("right") => ui.press_key(right.clone()).await?,
                    Some("rtl-keys-and-right") => {
                        ui.find_by_id("keys").await?.click().await?;
                        ui.find_by_id("joined-b").await?.focus().await?;
                        ui.press_key(right.clone()).await?;
                    }
                    Some("ltr-layout-and-right") => {
                        ui.find_by_id("layout").await?.click().await?;
                        ui.find_by_id("joined-b").await?.focus().await?;
                        ui.press_key(right.clone()).await?;
                    }
                    Some(action @ ("press-start" | "release-start")) => {
                        let bounds = start.snapshot().await?.bounds;
                        let point = (bounds.x + bounds.width / 2.0, bounds.y + bounds.height / 2.0);
                        if action == "press-start" {
                            ui.mouse_down_at(point, MouseButton::Left).await?;
                        } else {
                            ui.mouse_up_at(point, MouseButton::Left).await?;
                        }
                    }
                    Some(action) => panic!("Unknown action {action}"),
                }
                ui.wait_until_idle(Duration::from_secs(2)).await?;
                let snapshot = ui.semantics_snapshot().await?;
                for expected in expected["items"].as_array().unwrap() {
                    let id = expected["id"].as_str().unwrap();
                    let root = snapshot.unique_node_by_automation_id(id).unwrap();
                    let bounds = root.bounds;
                    if let Some(original) = identities.insert(id.to_owned(), root.id) {
                        assert_eq!(root.id, original, "{phase}: {id} retained identity");
                    }
                    assert_eq!(Some(root.focused), expected["focused"].as_bool(), "{phase}: {id} focus");
                    assert_eq!(root.pressed, expected["pressed"].as_bool(), "{phase}: {id} pressed");
                    let mut boxes = vec![("box", [bounds.x, bounds.y, bounds.width, bounds.height])];
                    for part in ["label", "icon"] {
                        if expected[part].is_null() {
                            continue;
                        }
                        let part_id = format!("{id}-{part}");
                        let b = snapshot.unique_node_by_automation_id(&part_id).unwrap().bounds;
                        boxes.push((part, [b.x - bounds.x, b.y - bounds.y, b.width, b.height]));
                    }
                    for (part, actual) in boxes {
                        for (axis, (actual, expected)) in actual.into_iter().zip(expected[part].as_array().unwrap()).enumerate() {
                            let expected = expected.as_f64().unwrap();
                            assert!((f64::from(actual) - expected).abs() <= 1.0,
                                "{phase}: {id} {part}[{axis}] native {actual}, browser {expected}");
                        }
                    }
                }
                if phase == "rtl-key-backward" {
                    ui.move_mouse((15.0, 410.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    ui.screenshot_full().await?
                        .save(format!("artifacts/native-toggle-direction-{style}-{mode}.png"))?;
                }
            }
            Ok(())
        }),
    );
    AppRunner::new(ToggleDirectionApp { window }).run(())
}
