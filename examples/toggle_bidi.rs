use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
    toggle::{
        Toggle, ToggleEvents, ToggleIconPosition, ToggleProps, ToggleSize, ToggleState,
        ToggleVariant,
    },
};
use std::time::Duration;

const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 12h16m-6-6 6 6-6 6"/></svg>"#;

fn variant() -> (Style, Mode, &'static str, &'static str) {
    let (style, style_name) = if std::env::var_os("SHADCN_VEGA").is_some() {
        (Style::Vega, "vega")
    } else {
        (Style::Nova, "nova")
    };
    let (mode, mode_name) = if std::env::var_os("SHADCN_DARK").is_some() {
        (Mode::Dark, "dark")
    } else {
        (Mode::Light, "light")
    };
    (style, mode, style_name, mode_name)
}

#[component(hierarchy:root {arabic hebrew han symbols})]
struct Column {
    #[child]
    root: Rect,
    #[child]
    arabic: Toggle,
    #[child]
    hebrew: Toggle,
    #[child]
    han: Toggle,
    #[child]
    symbols: Toggle,
}

impl Column {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        dir: &str,
    ) -> anyhow::Result<()> {
        self.root
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(8.0));
        for (toggle, name, label) in [
            (&mut self.arabic, "arabic", "Buy بيع 12.5"),
            (&mut self.hebrew, "hebrew", "Buy קנה 12.5"),
            (&mut self.han, "han", "买入 BTC 12.5"),
            (&mut self.symbols, "symbols", "Buy ⚙️ بيع 12.5"),
        ] {
            toggle.configure(
                ctx,
                theme,
                &ToggleState::default(),
                ToggleProps {
                    label,
                    icon: Some(ICON),
                    icon_position: ToggleIconPosition::InlineStart,
                    variant: ToggleVariant::Outline,
                    size: ToggleSize::Sm,
                    ..Default::default()
                },
                ToggleEvents::default(),
            )?;
            let id = format!("{dir}-{name}");
            toggle.automation_id(&id);
            toggle.label.automation_id(format!("{id}-label"));
            toggle.leading.automation_id(format!("{id}-icon"));
        }
        Ok(())
    }
}

#[component(hierarchy:root {ltr rtl})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    ltr: LayoutDirectionProvider<Column>,
    #[child]
    rtl: LayoutDirectionProvider<Column>,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, _, _) = variant();
        let theme = Theme::new(mode, style);
        theme.motion.set(MotionPolicy::Instant);
        self.root
            .color(Tokens::neutral(mode).background)
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .flex_direction(flex_row())
            .align_items(align_start())
            .gap(px(24.0));
        self.ltr.configure(ctx, LayoutDirection::Ltr)?;
        self.rtl.configure(ctx, LayoutDirection::Rtl)?;
        self.ltr.root.configure(ctx, &theme, "ltr")?;
        self.rtl.root.configure(ctx, &theme, "rtl")
    }
}

#[app(hierarchy:window,args:())]
struct ToggleBidiApp {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "shadcn/ui · Toggle bidirectional labels".into(),
        width: 480,
        height: 210,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("toggle-bidi").step(
            "Compare live toggle and icon geometry with Chromium",
            |ui| async move {
                let (_, _, style, mode) = variant();
                let fixture: serde_json::Value = serde_json::from_str(include_str!(
                    "../tests/fixtures/toggle-bidi-browser.json"
                ))?;
                let report = fixture["reports"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|report| report["style"] == style && report["mode"] == mode)
                    .unwrap();
                ui.wait_for_id("rtl-symbols").visible().await?;
                ui.move_mouse((10.0, 195.0)).await?;
                ui.wait_until_idle(Duration::from_secs(2)).await?;
                let snapshot = ui.semantics_snapshot().await?;
                for case in report["cases"].as_array().unwrap() {
                    let id = case["id"].as_str().unwrap();
                    let toggle = snapshot.unique_node_by_automation_id(id).unwrap().bounds;
                    let label = snapshot
                        .unique_node_by_automation_id(&format!("{id}-label"))
                        .unwrap()
                        .bounds;
                    let icon = snapshot
                        .unique_node_by_automation_id(&format!("{id}-icon"))
                        .unwrap()
                        .bounds;
                    for (key, actual) in [
                        ("buttonWidth", toggle.width),
                        ("labelWidth", label.width),
                        ("labelX", label.x - toggle.x),
                        ("iconX", icon.x - toggle.x),
                    ] {
                        let expected = case[key].as_f64().unwrap();
                        assert!(
                            (f64::from(actual) - expected).abs() < 0.75,
                            "{id} {key}: native {actual}, Chromium {expected}"
                        );
                    }
                }
                std::fs::create_dir_all("artifacts")?;
                ui.screenshot_full()
                    .await?
                    .save(format!("artifacts/native-toggle-bidi-{style}-{mode}.png"))?;
                Ok(())
            },
        ),
    );
    AppRunner::new(ToggleBidiApp { window }).run(())
}
