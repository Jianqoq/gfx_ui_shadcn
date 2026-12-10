//! Desktop acceptance for keyboard hints inside an actual native Tooltip portal.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    data::{Attributes, DataAttributes},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        var::{State, StateCell},
    },
    kbd::{Kbd, KbdGroup, KbdProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
    tooltip::{AnchorRect, TooltipContent, TooltipContentProps},
};
use serde_json::json;
use std::time::Duration;

#[component(hierarchy:root {lead group {key}})]
struct Shortcut {
    #[child]
    root: DynChildren,
    #[child]
    lead: Text,
    #[child]
    group: KbdGroup,
    #[child]
    key: DataAttributes<Kbd>,
}

#[component(hierarchy:root {trigger toggle tooltip})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    trigger: Button,
    #[child]
    toggle: Button,
    #[child]
    tooltip: TooltipContent<Shortcut>,
}

fn profile() -> (&'static str, &'static str, Theme) {
    let (style_name, style) = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        ("vega", Style::Vega)
    } else {
        ("nova", Style::Nova)
    };
    let (mode_name, mode) = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
        ("dark", Mode::Dark)
    } else {
        ("light", Mode::Light)
    };
    (style_name, mode_name, Theme::new(mode, style))
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (_, _, theme) = profile();
        theme.provide_text_style(ctx, self.id())?;
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background);
        self.trigger.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Trigger",
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.trigger
            .position(absolute())
            .inset_left(px(140.0))
            .inset_top(px(120.0))
            .width(px(64.0))
            .height(px(32.0));
        let anchor = StateCell::new(Some(AnchorRect {
            x: 140.0,
            y: 120.0,
            width: 64.0,
            height: 32.0,
        }));
        self.tooltip
            .configure(ctx, &theme, TooltipContentProps::new(&anchor))?;
        self.tooltip.inner.popup.automation_id("popup");
        let body = self.tooltip.body_mut();
        body.lead.text("Save".to_owned()).automation_id("lead");
        body.group.automation_id("group");
        body.key.root.configure(
            &theme,
            KbdProps {
                label: "K",
                ..Default::default()
            },
        )?;
        body.key.automation_id("key");
        let attrs = State::new(Attributes::default());
        body.key.configure(ctx, &attrs)?;
        let marked = StateCell::new(true);
        self.toggle.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Toggle slot",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                let next = !marked.get_val();
                marked.set(next);
                attrs.set(if next {
                    Attributes::default()
                } else {
                    Attributes::default().without("slot")
                });
                Ok(())
            }),
        )?;
        self.toggle
            .automation_id("toggle")
            .position(absolute())
            .inset_left(px(16.0))
            .inset_top(px(16.0))
            .width(px(100.0))
            .height(px(32.0));
        Ok(())
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = profile();
    ui.wait_for_id("key").visible().await?;
    let initial = ui.find_by_id("key").await?.snapshot().await?.id;
    let mut frames = Vec::new();
    for phase in ["compact", "ordinary", "restored"] {
        ui.move_mouse((350.0, 230.0)).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.render_frame().await?;
        let snapshot = ui.semantics_snapshot().await?;
        let mut boxes = serde_json::Map::new();
        for id in ["popup", "lead", "group", "key"] {
            let node = snapshot
                .unique_node_by_automation_id(id)
                .ok_or_else(|| anyhow::anyhow!("Missing {id}"))?;
            if id == "key" {
                anyhow::ensure!(node.id == initial);
            }
            let b = node.bounds;
            boxes.insert(id.to_owned(), json!([b.x, b.y, b.width, b.height]));
        }
        frames.push(json!({"phase": phase, "boxes": boxes}));
        ui.screenshot_full().await?.save(format!(
            "artifacts/kbd-tooltip/native-{style}-{mode}-{phase}.png"
        ))?;
        if phase != "restored" {
            ui.find_by_id("toggle").await?.click().await?;
        }
    }
    std::fs::write(
        format!("artifacts/kbd-tooltip/native-{style}-{mode}.json"),
        serde_json::to_string_pretty(&frames)? + "\n",
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Keyboard shortcut in Tooltip".into(),
        width: 360,
        height: 240,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts/kbd-tooltip")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("kbd-tooltip").step("Live slot", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
