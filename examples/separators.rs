//! Official/native Separator composition and interaction comparison.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    data::{Attributes, DataAttributes},
    gfx_ui::{
        self, Color,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        props::BorderRadius,
        semantics::{SemanticOrientation, SemanticRole},
        text::TextWeight,
        var::{State, StateCell},
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    separator::{Orientation, Separator, SeparatorProps, SeparatorRender, SeparatorSurface},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{cell::Cell, collections::BTreeMap, time::Duration};

#[component(hierarchy:root)]
struct AuthoredButton {
    #[child]
    root: Button,
}
impl SeparatorSurface for AuthoredButton {
    fn separator_surface_mut(&mut self) -> &mut Rect {
        self.root.root.as_mut()
    }
}

#[component(hierarchy:root {
    title horizontal intrinsic_row { intrinsic_left intrinsic intrinsic_sibling }
    rtl_row { rtl_left rtl rtl_sibling }
    live_row { live_cell { live } column_cell { column } }
    presentation controls { rotate marker authored done }
})]
struct Page {
    #[child]
    root: Rect,
    #[child]
    title: Text,
    #[child]
    horizontal: Separator,
    #[child]
    intrinsic_row: Rect,
    #[child]
    intrinsic_left: Rect,
    #[child]
    intrinsic: Separator,
    #[child]
    intrinsic_sibling: Rect,
    #[child]
    rtl_row: LayoutDirectionProvider<Rect>,
    #[child]
    rtl_left: Rect,
    #[child]
    rtl: Separator,
    #[child]
    rtl_sibling: Rect,
    #[child]
    live_row: Rect,
    #[child]
    live_cell: Rect,
    #[child]
    live: DataAttributes<Separator>,
    #[child]
    column_cell: Rect,
    #[child]
    column: Separator,
    #[child]
    presentation: Separator,
    #[child]
    controls: Rect,
    #[child]
    rotate: Button,
    #[child]
    marker: Button,
    #[child]
    authored: DataAttributes<SeparatorRender<AuthoredButton>>,
    #[child]
    done: Button,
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

fn block(rect: &mut Rect, width: f32, height: f32, fill: Color) {
    rect.width(px(width))
        .height(px(height))
        .border_radius(BorderRadius::all(4.0))
        .color(fill);
}

impl WidgetInit for Page {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (mode, style) = mode_style();
        let theme = Theme::new(mode, style);
        theme.motion.set(MotionPolicy::Instant);
        theme.provide_text_style(ctx, self.id())?;
        let tokens = theme.tokens.get_val();
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .flex_direction(flex_column())
            .gap(px(16.0))
            .color(tokens.background);
        self.title
            .text("Separators".to_owned())
            .font_size(16.0)
            .weight(TextWeight::MEDIUM)
            .line_height(24.0)
            .height(px(24.0));
        self.horizontal.configure(&theme, Orientation::Horizontal);
        self.horizontal
            .root
            .accessible_name("Default divider")
            .automation_id("default");

        self.intrinsic_row
            .flex_direction(flex_row())
            .gap(px(12.0))
            .align_items(align_center());
        block(&mut self.intrinsic_left, 64.0, 24.0, tokens.muted);
        block(&mut self.intrinsic_sibling, 64.0, 32.0, tokens.muted);
        self.intrinsic_sibling.automation_id("intrinsic-sibling");
        self.intrinsic.configure(&theme, Orientation::Vertical);
        self.intrinsic.root.automation_id("intrinsic");

        self.rtl_row.configure(ctx, LayoutDirection::Rtl)?;
        self.rtl_row
            .width(px(180.0))
            .height(px(48.0))
            .gap(px(12.0))
            .flex_direction(flex_row())
            .align_items(align_center());
        block(&mut self.rtl_left, 40.0, 24.0, tokens.muted);
        block(&mut self.rtl_sibling, 80.0, 24.0, tokens.muted);
        self.rtl_sibling.automation_id("rtl-sibling");
        self.rtl.configure(&theme, Orientation::Vertical);
        self.rtl.root.automation_id("rtl");

        self.live_row
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(24.0));
        self.live_cell
            .width(px(176.0))
            .height(px(41.0))
            .flex_direction(flex_row())
            .align_items(align_start());
        self.column_cell
            .width(px(40.0))
            .height(px(41.0))
            .flex_direction(flex_column());
        self.column.configure(&theme, Orientation::Vertical);
        self.column.root.automation_id("column");
        let orientation = StateCell::new(Orientation::Horizontal);
        let attributes = State::new(Attributes::default());
        self.live.configure(ctx, &attributes)?;
        self.live.root.configure_with_props(
            &theme,
            SeparatorProps {
                orientation_source: Some(&orientation),
                ..Default::default()
            },
        );
        self.live
            .automation_id("live")
            .accessible_name("Live divider");

        self.presentation.configure(&theme, Orientation::Horizontal);
        self.presentation
            .root
            .width(px(96.0))
            .height(px(3.0))
            .color(tokens.foreground)
            .automation_id("presentation")
            .exclude_from_semantics();

        self.controls
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(12.0));
        self.rotate.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Rotate",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                orientation.set(match orientation.get_val() {
                    Orientation::Horizontal => Orientation::Vertical,
                    Orientation::Vertical => Orientation::Horizontal,
                });
                Ok(())
            }),
        )?;
        self.rotate.automation_id("rotate");
        let override_step = Cell::new(0);
        self.marker.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Override marker",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                let step = (override_step.get() + 1) % 3;
                override_step.set(step);
                attributes.set(match step {
                    1 => Attributes::default().with("orientation", "horizontal"),
                    2 => Attributes::default().without("orientation"),
                    _ => Attributes::default(),
                });
                Ok(())
            }),
        )?;
        self.marker.automation_id("override");

        self.authored.configure(
            ctx,
            &State::new(Attributes::default().with("slot", "custom-divider")),
        )?;
        self.authored
            .root
            .configure(&theme, Orientation::Horizontal);
        let button = &mut self.authored.root.root.root;
        let name = State::new("Custom divider".to_owned());
        let output = name.clone();
        let activations = Cell::new(0);
        button.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Custom divider",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                let count = activations.get() + 1;
                activations.set(count);
                output.set(format!("Custom divider ({count})"));
                Ok(())
            }),
        )?;
        button
            .automation_id("authored")
            .accessible_name(&name)
            .width(px(128.0))
            .height(px(32.0));
        button
            .surface
            .color(tokens.muted)
            .border_radius(BorderRadius::all(6.0));
        button
            .label
            .weight(TextWeight::NORMAL)
            .color(tokens.foreground);
        self.done.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Done",
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.done.automation_id("after");
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Page>,
}

async fn measure(ui: &UiAutomation) -> anyhow::Result<Value> {
    let snapshot = ui.semantics_snapshot().await?;
    let mut layout = BTreeMap::new();
    for id in [
        "default",
        "intrinsic",
        "intrinsic-sibling",
        "rtl",
        "rtl-sibling",
        "live",
        "column",
        "authored",
    ] {
        let node = snapshot
            .unique_node_by_automation_id(id)
            .ok_or_else(|| anyhow::anyhow!("missing Separator fixture part {id}"))?;
        let b = node.bounds;
        layout.insert(id, [b.x, b.y, b.width, b.height]);
    }
    assert!(
        snapshot
            .unique_node_by_automation_id("presentation")
            .is_none()
    );
    assert_eq!(
        snapshot
            .nodes
            .iter()
            .filter(|node| node.role == SemanticRole::Separator)
            .count(),
        5
    );
    let default = snapshot.unique_node_by_automation_id("default").unwrap();
    assert_eq!(default.name.as_deref(), Some("Default divider"));
    assert!(!default.focusable && !default.invokable);
    let live = snapshot.unique_node_by_automation_id("live").unwrap();
    assert_eq!(live.role, SemanticRole::Separator);
    let axis = match live.orientation {
        Some(SemanticOrientation::Horizontal) => "horizontal",
        Some(SemanticOrientation::Vertical) => "vertical",
        _ => anyhow::bail!("missing Separator semantic orientation"),
    };
    let authored = snapshot.unique_node_by_automation_id("authored").unwrap();
    assert_eq!(authored.role, SemanticRole::Button);
    assert!(authored.focusable && authored.invokable);
    Ok(json!({ "layout": layout, "live": { "axis": axis, "role": "separator" } }))
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (mode, style) = mode_style();
    let mode = if mode == Mode::Dark { "dark" } else { "light" };
    let style = if style == Style::Vega { "vega" } else { "nova" };
    let file = format!("artifacts/native-separators-{style}-{mode}");
    let wait = Duration::from_secs(3);
    ui.wait_for_id("rotate").visible().await?;
    ui.wait_until_idle(wait).await?;
    let identity = ui.find_by_id("live").await?.snapshot().await?.id;
    let mut phases = BTreeMap::new();
    phases.insert("initial", measure(&ui).await?);
    ui.screenshot_full().await?.save(format!("{file}.png"))?;

    for (button, phase) in [
        ("rotate", "vertical"),
        ("override", "overridden"),
        ("override", "removed"),
        ("override", "restored"),
        ("rotate", "horizontal"),
    ] {
        ui.find_by_id(button).await?.click().await?;
        ui.wait_until_idle(wait).await?;
        assert_eq!(ui.find_by_id("live").await?.snapshot().await?.id, identity);
        phases.insert(phase, measure(&ui).await?);
        if phase == "vertical" {
            ui.move_mouse((470.0, 330.0)).await?;
            ui.screenshot_full()
                .await?
                .save(format!("{file}-vertical.png"))?;
        }
    }

    ui.wait_for_id("rotate").focused(true).await?;
    let mut tab = Vec::new();
    for id in ["override", "authored", "after"] {
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
        ui.wait_for_id(id).focused(true).await?;
        tab.push(id);
    }
    ui.find_by_id("authored").await?.click().await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    let authored = ui.find_by_id("authored").await?.snapshot().await?;
    assert_eq!(authored.name.as_deref(), Some("Custom divider (2)"));
    std::fs::write(
        format!("{file}.json"),
        serde_json::to_vec_pretty(&json!({
            "phases": phases, "tab": tab, "activations": 2
        }))?,
    )?;
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui · Native Separator".into(),
        width: 480,
        height: 340,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        base_color: Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-separators")
                .step("Root composition, orientation and focus", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
