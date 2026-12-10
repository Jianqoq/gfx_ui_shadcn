//! Win32 touch input fixture for the Drawer and its ordinary Scroll Area content.
use gfx_ui_shadcn::{
    direction::Direction,
    drawer::{Drawer, DrawerContent, DrawerDirection, DrawerEvents, DrawerProps, DrawerState},
    gfx_ui::{
        Color,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
    },
    scroll_area::{ScrollArea, ScrollAreaProps},
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};

#[component(hierarchy:root {scroll})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    scroll: ScrollArea<Rect>,
}

#[component(hierarchy:root {drawer})]
struct Fixture {
    #[child]
    root: Rect,
    #[child]
    drawer: Drawer,
}

impl WidgetInit for Fixture {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let case = std::env::var("SHADCN_DRAWER_TOUCH_CASE")?;
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../tests/fixtures/drawer-scroll-touch-cases.json"
        ))?;
        let scenario = fixture
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == case)
            .ok_or_else(|| anyhow::anyhow!("Unknown Drawer touch case {case}"))?;
        let [x, y]: [f32; 2] = serde_json::from_value(scenario["offset"].clone())?;
        let [width, height]: [f32; 2] = if let Some(content) = scenario.get("content") {
            serde_json::from_value(content.clone())?
        } else {
            [620.0, 620.0]
        };
        let text_direction = if scenario["rtl"].as_bool() == Some(true) {
            Direction::Rtl
        } else {
            Direction::Ltr
        };
        let direction = match scenario["direction"].as_str() {
            Some("down") => DrawerDirection::Down,
            Some("up") => DrawerDirection::Up,
            Some("left") => DrawerDirection::Left,
            Some("right") => DrawerDirection::Right,
            _ => anyhow::bail!("Unknown Drawer direction"),
        };
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(Color::rgba(250, 250, 250, 1.0))
            .flex_direction(flex_column())
            .align_items(align_start());
        self.drawer.configure(
            ctx,
            &theme,
            &DrawerState::new(true),
            DrawerProps {
                direction,
                show_swipe_handle: true,
                ..Default::default()
            },
            DrawerEvents::default(),
            move |content: &mut Box<DrawerContent<Panel>>, ctx, drawer| {
                let theme = drawer.theme()?;
                content.popup_mut().automation_id("popup");
                let panel = content.children_mut();
                panel
                    .root
                    .flex_direction(flex_column())
                    .align_items(align_start());
                panel
                    .scroll
                    .width(px(320.0))
                    .height(px(240.0))
                    .flex_shrink(0.0);
                panel.scroll.inner.viewport.automation_id("viewport");
                panel
                    .scroll
                    .content_mut()
                    .width(px(width))
                    .height(px(height))
                    .color(Color::rgba(150, 177, 198, 1.0))
                    .automation_id("scrolled-content");
                panel.scroll.configure(
                    ctx,
                    &theme,
                    ScrollAreaProps {
                        horizontal_scrollbar: true,
                        direction: text_direction,
                        accessible_name: "Drawer content",
                        ..Default::default()
                    },
                )?;
                let scroll = panel.scroll.context();
                panel.scroll.inner.viewport.on_mounted(ctx, move |_| {
                    scroll.scroll_to(x, y)?;
                    Ok(())
                });
                Ok(())
            },
        )?;
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Fixture>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "shadcn/ui - Drawer Scroll Touch".into(),
        width: 740,
        height: 620,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    AppRunner::new(Demo { window }).run(())
}
