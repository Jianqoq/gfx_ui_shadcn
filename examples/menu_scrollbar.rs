//! Compare the real Windows menu with Chromium's native scrollbar and its keyboard viewport.
use gfx_ui_shadcn::{
    button::{Button, ButtonProps, ButtonVariant},
    direction::{Direction, DirectionProvider},
    dropdown_menu::{
        DropdownMenu, DropdownMenuContent, DropdownMenuContext, DropdownMenuEvents,
        DropdownMenuItem, DropdownMenuItemEvents, DropdownMenuItemProps, DropdownMenuProps,
        DropdownMenuState, DropdownMenuTrigger, DropdownMenuTriggerEvents,
    },
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect},
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        var::StateCell,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::time::Duration;

struct Choice {
    style: &'static str,
    mode: &'static str,
    dir: &'static str,
    length: &'static str,
}
impl Choice {
    fn read() -> Self {
        let option = |name, alternate, default| {
            if std::env::var(name).as_deref() == Ok(alternate) {
                alternate
            } else {
                default
            }
        };
        Self {
            style: option("SHADCN_STYLE", "vega", "nova"),
            mode: option("SHADCN_MODE", "dark", "light"),
            dir: option("SHADCN_DIRECTION", "rtl", "ltr"),
            length: option("SHADCN_MENU_LENGTH", "short", "long"),
        }
    }
    fn count(&self) -> usize {
        if self.length == "short" { 4 } else { 24 }
    }
    fn name(&self) -> String {
        format!("{}-{}-{}-{}", self.style, self.mode, self.dir, self.length)
    }
}

#[component(hierarchy:root)]
struct Fixture {
    #[child]
    root: DirectionProvider<Page>,
}
#[component(hierarchy:root {menu opener})]
struct Page {
    #[child]
    root: Rect,
    #[child]
    menu: DropdownMenu,
    #[child]
    opener: DropdownMenuTrigger<Button>,
}

impl WidgetInit for Fixture {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let choice = Choice::read();
        let theme = Theme::new(
            if choice.mode == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if choice.style == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        theme.motion.set(MotionPolicy::Instant);
        let direction = StateCell::new(if choice.dir == "rtl" {
            Direction::Rtl
        } else {
            Direction::Ltr
        });
        self.root.configure(ctx, Some(&direction))?;
        let page = &mut self.root.root;
        page.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .flex_direction(flex_column())
            .color(theme.tokens.get_val().background)
            .align_items(if choice.dir == "rtl" {
                align_end()
            } else {
                align_start()
            });
        let count = choice.count();
        let colors = theme.clone();
        page.menu.configure::<DynChildren, _>(
            ctx,
            &theme,
            &DropdownMenuState::default(),
            DropdownMenuProps {
                layout_direction: Some(&direction),
                ..Default::default()
            },
            DropdownMenuEvents::default(),
            move |popup: &mut Box<DropdownMenuContent>,
                  _: &mut BuildContext,
                  menu: &DropdownMenuContext| {
                popup.surface_mut().automation_id("menu");
                let rows = popup.body();
                for row in 0..count {
                    let theme = colors.clone();
                    let menu = menu.clone();
                    rows.push_with::<DropdownMenuItem, _>(move |item, ctx| {
                        item.configure(
                            ctx,
                            &theme,
                            &menu,
                            DropdownMenuItemProps::new(&format!("Option {}", row + 1)),
                            DropdownMenuItemEvents::default(),
                        )?;
                        item.automation_id(format!("row-{row}"));
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                }
                Ok(())
            },
        )?;
        page.opener.configure(
            ctx,
            &theme,
            &page.menu.context(),
            ButtonProps {
                label: "Actions",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            DropdownMenuTriggerEvents::default(),
        )?;
        page.opener.width(px(144.0)).automation_id("trigger");
        Ok(())
    }
}

async fn record(ui: &UiAutomation, row: &str, phase: &str) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let bounds = |name| {
        let node = snapshot.unique_node_by_automation_id(name).unwrap();
        [
            node.bounds.x,
            node.bounds.y,
            node.bounds.width,
            node.bounds.height,
        ]
    };
    let focus = snapshot
        .nodes
        .iter()
        .find(|node| node.focused)
        .and_then(|node| node.automation_id.as_deref());
    Ok(json!({"phase": phase, "popup": bounds("menu"), "row": bounds(row), "focus": focus}))
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let choice = Choice::read();
    let name = choice.name();
    ui.wait_for_id("trigger").visible().await?;
    ui.find_by_id("trigger").await?.click().await?;
    ui.move_mouse((240.0, 26.0)).await?;
    let deadline = std::time::Instant::now() + Duration::from_secs(4);
    let (x, y, width) = loop {
        ui.render_frame().await?;
        let snapshot = ui.semantics_snapshot().await?;
        if let Some(menu) = snapshot.unique_node_by_automation_id("menu")
            && (menu.bounds.width - 144.0).abs() < 0.01
        {
            break (menu.bounds.x, menu.bounds.y, menu.bounds.width);
        }
        anyhow::ensure!(std::time::Instant::now() < deadline, "menu did not settle");
    };
    let start = record(&ui, "row-0", "open").await?;
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/native-menu-scrollbar-{name}.png"))?;
    let mut states = vec![start];
    if choice.length == "long" {
        let rail_x = if choice.dir == "rtl" {
            x + 7.0
        } else {
            x + width - 7.0
        };
        let down = (rail_x, y + 32.0);
        let moved = (rail_x, y + 72.0);
        ui.drag(down, moved, 2).await?;
        states.push(record(&ui, "row-5", "drag").await?);
    }
    ui.press_key(Key::Named(NamedKey::End)).await?;
    states.push(record(&ui, &format!("row-{}", choice.count() - 1), "end").await?);
    ui.press_key(Key::Named(NamedKey::Home)).await?;
    states.push(record(&ui, "row-0", "home").await?);
    std::fs::write(
        format!("artifacts/native-menu-scrollbar-{name}.json"),
        serde_json::to_vec_pretty(&states)?,
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Fixture>,
}

fn main() -> anyhow::Result<()> {
    std::fs::create_dir_all("artifacts")?;
    let window = Window::new(WindowConfig {
        title: "shadcn/ui - Menu Scrollbar".into(),
        width: 460,
        height: 290,
        default_font: Some(FONT_FAMILY),
        pixel_align: true,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("native-menu-scrollbar")
            .step("Measure menu layout and keyboard scrolling", capture),
    );
    AppRunner::new(Demo { window }).run(())
}
