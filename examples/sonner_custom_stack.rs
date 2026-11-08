//! Actual animated percent-width custom content, including nested paint and text.
#[path = "sonner_custom_stack/verify.rs"]
mod verify;
use gfx_ui_shadcn::{
    gfx_ui::{
        self, Color, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
    },
    sonner::{Position, SonnerDuration, SonnerManager, SonnerOptions, Toaster, ToasterProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
};
struct Case {
    name: String,
    mode: Mode,
    style: Style,
    width: u32,
}
impl Case {
    fn current() -> Self {
        let name =
            std::env::var("SHADCN_SONNER_CUSTOM").unwrap_or_else(|_| "nova-light-820".into());
        let parts: Vec<_> = name.split('-').collect();
        let style = if parts.first() == Some(&"vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let mode = if parts.get(1) == Some(&"dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let width = parts.get(2).and_then(|v| v.parse().ok()).unwrap_or(820);
        Self {
            name,
            mode,
            style,
            width,
        }
    }
}
#[component(hierarchy:root {mark caption})]
struct Card {
    #[child]
    root: Rect,
    #[child]
    mark: Rect,
    #[child]
    caption: Text,
}
impl Card {
    fn configure(&mut self, id: &str, color: Color) {
        self.root
            .width(pct(100.))
            .height(px(64.))
            .color(color)
            .automation_id(format!("custom-{id}"));
        self.mark
            .position(absolute())
            .inset_left(px(12.))
            .inset_top(px(16.))
            .width(px(20.))
            .height(px(32.))
            .color(Color::WHITE)
            .automation_id(format!("mark-{id}"));
        self.caption
            .text("Native custom content".to_owned())
            .family(FONT_FAMILY)
            .font_size(14.)
            .line_height(20.)
            .color(Color::WHITE)
            .position(absolute())
            .inset_left(px(44.))
            .inset_top(px(22.))
            .automation_id(format!("caption-{id}"));
    }
}
#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: Toaster<Rect>,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let case = Case::current();
        let theme = Theme::new(case.mode, case.style);
        let manager = SonnerManager::new();
        self.root.configure(
            ctx,
            &theme,
            Some(&manager),
            ToasterProps {
                position: Position::TopRight,
                visible_toasts: 3,
                ..Default::default()
            },
        )?;
        self.root.width(pct(100.)).height(pct(100.));
        self.root
            .content
            .width(pct(100.))
            .height(pct(100.))
            .color(Tokens::neutral(case.mode).background);
        let show = manager.clone();
        self.root.register_command(
            ctx,
            &Command::new(
                "sonner-custom.add",
                "Show percent-width native cards",
                move |_| {
                    for (id, color) in [
                        ("a", Color::rgba(245, 158, 11, 1.)),
                        ("b", Color::rgba(22, 163, 74, 1.)),
                        ("c", Color::rgba(37, 99, 235, 1.)),
                    ] {
                        show.custom::<Card>(
                            "Custom content",
                            SonnerOptions {
                                id: Some(id.into()),
                                duration: Some(SonnerDuration::Persistent),
                                ..Default::default()
                            },
                            move |card, _| {
                                card.configure(id, color);
                                Ok(())
                            },
                        );
                    }
                    Ok(())
                },
            ),
        )?;
        self.root.register_command(
            ctx,
            &Command::new(
                "sonner-custom.dismiss",
                "Dismiss front custom card",
                move |_| {
                    manager.dismiss(&"c".into());
                    Ok(())
                },
            ),
        )?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let case = Case::current();
    let mut window = Window::new(WindowConfig {
        title: "Native Sonner custom stack".into(),
        width: case.width,
        height: 560,
        pixel_align: false,
        base_color: Tokens::neutral(case.mode).background,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-sonner-custom").step(
                "Percent width and affine descendants in live Motion",
                verify::run,
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
