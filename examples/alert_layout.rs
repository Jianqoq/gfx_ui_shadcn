//! Live native Alert direction and source-slot changes compared with the official browser.
use gfx_ui_shadcn::{
    alert::{Alert, AlertAction, AlertDescription, AlertProps, AlertState, AlertTitle},
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    data::{Attributes, DataAttributes},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynSlot, Rect, Svg, Text},
        layout::StyleExt,
        lib::taffy::Display,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationBounds, SemanticRole},
        var::{State, StateCell},
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{cell::Cell, collections::BTreeMap, time::Duration};

const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 9v4m0 4h.01M10.3 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.7 3.86a2 2 0 0 0-3.4 0Z"/></svg>"#;

#[component(hierarchy:root {
    direction { notice { icon title description action { undo } authored } }
    controls { mirror visibility marker custom }
    status
})]
struct Page {
    #[child]
    root: Rect,
    #[child]
    direction: LayoutDirectionProvider<Rect>,
    #[child]
    notice: Alert,
    #[child]
    icon: Svg,
    #[child]
    title: AlertTitle,
    #[child]
    description: AlertDescription,
    #[child]
    action: DataAttributes<AlertAction>,
    #[child]
    undo: Button,
    #[child]
    authored: DynSlot,
    #[child]
    controls: Rect,
    #[child]
    mirror: Button,
    #[child]
    visibility: Button,
    #[child]
    marker: Button,
    #[child]
    custom: Button,
    #[child]
    status: Text,
}

fn mode_style() -> (Mode, Style) {
    (
        if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        },
        if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        },
    )
}

impl WidgetInit for Page {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (mode, style) = mode_style();
        let theme = Theme::new(mode, style);
        theme.motion.set(MotionPolicy::Instant);
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(16.0))
            .flex_direction(flex_column())
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.id())?;
        let direction = StateCell::new(LayoutDirection::Ltr);
        self.direction.configure(ctx, &direction)?;
        self.direction.display(Display::Block).width(pct(100.0));

        self.notice
            .configure(&theme, &AlertState::default(), AlertProps::default())?;
        self.notice.automation_id("layout-alert");
        self.icon.data(ICON)?;
        self.icon.automation_id("layout-icon");
        let scope = self.notice.context().clone();
        self.title.configure(ctx, &scope, "Item moved")?;
        self.title.automation_id("layout-title");
        self.description
            .configure(ctx, &scope, "You can restore the previous location.")?;
        self.description.automation_id("layout-description");
        self.action.root.configure(ctx, &scope)?;
        self.action.automation_id("layout-action");

        let shown = StateCell::new(true);
        self.action.visible(&shown);
        let attributes = State::new(Attributes::default());
        self.action.configure(ctx, &attributes)?;
        self.authored
            .position(absolute())
            .width(px(0.0))
            .height(px(0.0));
        let slot = self.authored.handle();
        let custom = Cell::new(false);
        let status = State::new("Ready".to_owned());
        let restored = status.clone();
        self.undo.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Undo",
                size: ButtonSize::Xs,
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                restored.set("Restored".to_owned());
                Ok(())
            }),
        )?;
        self.undo.automation_id("layout-undo");
        self.status
            .text(&status)
            .accessible_name(&status)
            .automation_id("layout-status")
            .font_size(14.0)
            .line_height(20.0)
            .semantic_role(SemanticRole::Status);

        self.controls.gap(px(8.0)).flex_direction(flex_row());
        let controls = [
            (
                &mut self.mirror,
                "Direction",
                "layout-direction",
                ButtonEvents::new(move |_| {
                    direction.set(if direction.get_val() == LayoutDirection::Ltr {
                        LayoutDirection::Rtl
                    } else {
                        LayoutDirection::Ltr
                    });
                    Ok(())
                }),
            ),
            (
                &mut self.visibility,
                "Visibility",
                "layout-visibility",
                ButtonEvents::new(move |_| {
                    shown.set(!shown.get_val());
                    Ok(())
                }),
            ),
            (
                &mut self.marker,
                "Slot marker",
                "layout-marker",
                ButtonEvents::new(move |_| {
                    let marked = attributes.get_ref().get("slot").is_none();
                    let next = if marked {
                        Attributes::default().with("slot", "other")
                    } else {
                        Attributes::default()
                    };
                    attributes.set(next);
                    Ok(())
                }),
            ),
            (
                &mut self.custom,
                "Custom slot",
                "layout-custom",
                ButtonEvents::new(move |_| {
                    if custom.get() {
                        slot.clear()?;
                    } else {
                        slot.set_with::<DataAttributes<Rect>, _>(|marker, ctx| {
                            marker.configure(
                                ctx,
                                &State::new(Attributes::default().with("slot", "alert-action")),
                            )?;
                            marker.visible(false);
                            Ok(())
                        })?;
                    }
                    custom.set(!custom.get());
                    Ok(())
                }),
            ),
        ];
        for (button, label, id, events) in controls {
            button.configure(
                ctx,
                &theme,
                ButtonProps {
                    label,
                    ..Default::default()
                },
                events,
            )?;
            button.automation_id(id);
        }
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Page>,
}

async fn measure(ui: &UiAutomation) -> anyhow::Result<Value> {
    let scene = ui.semantics_snapshot().await?;
    let owner = scene
        .unique_node_by_automation_id("layout-alert")
        .ok_or_else(|| anyhow::anyhow!("missing Alert"))?;
    let relative = |bounds: AutomationBounds| {
        [
            bounds.x - owner.bounds.x,
            bounds.y - owner.bounds.y,
            bounds.width,
            bounds.height,
        ]
    };
    let part = |id| {
        scene
            .unique_node_by_automation_id(id)
            .map(|node| relative(node.bounds))
            .ok_or_else(|| anyhow::anyhow!("missing {id}"))
    };
    let action = scene
        .unique_node_by_automation_id("layout-action")
        .filter(|node| node.visible)
        .map(|node| relative(node.bounds));
    Ok(json!({
        "origin": [owner.bounds.x, owner.bounds.y],
        "root": relative(owner.bounds),
        "icon": part("layout-icon")?,
        "title": part("layout-title")?,
        "description": part("layout-description")?,
        "action": action,
    }))
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (mode, style) = mode_style();
    let style = if style == Style::Vega { "vega" } else { "nova" };
    let mode = if mode == Mode::Dark { "dark" } else { "light" };
    let base = format!("artifacts/native-alert-layout-{style}-{mode}");
    let timeout = Duration::from_secs(3);
    ui.wait_for_id("layout-undo").visible().await?;
    ui.wait_until_idle(timeout).await?;
    let title = ui.find_by_id("layout-title").await?.snapshot().await?.id;
    let icon = ui.find_by_id("layout-icon").await?.snapshot().await?.id;
    let mut phases = BTreeMap::new();
    phases.insert("ltr", measure(&ui).await?);

    ui.find_by_id("layout-direction").await?.click().await?;
    ui.move_mouse((500.0, 225.0)).await?;
    ui.wait_until_idle(timeout).await?;
    phases.insert("rtl", measure(&ui).await?);
    assert_eq!(
        ui.find_by_id("layout-title").await?.snapshot().await?.id,
        title
    );
    assert_eq!(
        ui.find_by_id("layout-icon").await?.snapshot().await?.id,
        icon
    );
    assert_eq!(phases["rtl"]["action"], phases["ltr"]["action"]);
    ui.screenshot_full()
        .await?
        .save(format!("{base}-rtl.png"))?;
    ui.find_by_id("layout-undo").await?.click().await?;
    assert_eq!(
        ui.find_by_id("layout-status")
            .await?
            .snapshot()
            .await?
            .name
            .as_deref(),
        Some("Restored")
    );

    for (id, phase) in [
        ("layout-visibility", "hidden"),
        ("layout-marker", "unmarked"),
        ("layout-custom", "custom"),
        ("layout-custom", "removed"),
    ] {
        ui.find_by_id(id).await?.click().await?;
        ui.wait_until_idle(timeout).await?;
        phases.insert(phase, measure(&ui).await?);
    }
    assert_eq!(phases["hidden"], phases["custom"]);
    assert_eq!(phases["unmarked"], phases["removed"]);
    assert_ne!(phases["custom"]["title"], phases["removed"]["title"]);
    std::fs::write(format!("{base}.json"), serde_json::to_vec_pretty(&phases)?)?;
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui · Native Alert layout".into(),
        width: 520,
        height: 240,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-alert-layout")
                .step("Alert direction and source slots", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
