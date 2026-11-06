//! Render the official Sidebar composition using the actual Windows widget tree.
#[path = "sidebar/capture.rs"]
mod capture;
#[path = "sidebar/scene.rs"]
mod scene;

use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        layout::StyleExt,
        macros::app,
        motion::MotionPolicy,
        prelude::{flex_column, pct},
    },
    sidebar::{SidebarCollapsible, SidebarProps, SidebarSide, SidebarVariant},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
};

pub struct Case {
    style: Style,
    mode: Mode,
    scene: String,
    motion: bool,
}
impl Case {
    fn current() -> Self {
        Self {
            style: if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
                Style::Vega
            } else {
                Style::Nova
            },
            mode: if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
                Mode::Dark
            } else {
                Mode::Light
            },
            scene: std::env::var("SHADCN_CASE").unwrap_or_else(|_| "icon".into()),
            motion: std::env::var_os("SHADCN_MOTION").is_some()
                || std::env::var_os("SHADCN_CAPTURE").is_none(),
        }
    }
    fn theme(&self) -> Theme {
        let theme = Theme::new(self.mode, self.style);
        if !self.motion {
            theme.motion.set(MotionPolicy::Instant);
        }
        theme
    }
    fn right(&self) -> bool {
        self.scene == "offcanvas"
    }
    fn props(&self) -> SidebarProps<'static> {
        SidebarProps {
            side: if self.right() {
                SidebarSide::Right
            } else {
                SidebarSide::Left
            },
            variant: match self.scene.as_str() {
                "floating" => SidebarVariant::Floating,
                "inset" => SidebarVariant::Inset,
                _ => SidebarVariant::Sidebar,
            },
            collapsible: match self.scene.as_str() {
                "inline" => SidebarCollapsible::None,
                "offcanvas" => SidebarCollapsible::Offcanvas,
                _ => SidebarCollapsible::Icon,
            },
            ..Default::default()
        }
    }
    fn key(&self) -> String {
        format!(
            "{:?}-{:?}-{}{}",
            self.style,
            self.mode,
            self.scene,
            if self.motion { "-motion" } else { "" }
        )
        .to_ascii_lowercase()
    }
}

#[gfx_ui_shadcn::gfx_ui::macros::component(hierarchy:root {content})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    content: scene::Scene,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let case = Case::current();
        self.root
            .width(pct(100.0))
            .flex_direction(flex_column())
            .color(Tokens::neutral(case.mode).background);
        scene::configure(&mut self.content, ctx, self.root.id(), &case)
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Sidebar".into(),
        width: 960,
        height: 540,
        pixel_align: true,
        base_color: Tokens::neutral(Case::current().mode).background,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-sidebar").step("Use native Sidebar", capture::run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
