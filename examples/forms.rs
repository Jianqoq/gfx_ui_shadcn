//! Real mixed native forms versus the pinned official browser components.
#[path = "support/form_acceptance.rs"]
mod acceptance;
#[path = "support/form_fixture.rs"]
mod fixture;
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER},
};
#[component(hierarchy:root {content})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    content: DynChildren,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, _: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        self.root
            .color(gfx_ui::Color::WHITE)
            .width(pct(100.))
            .height(pct(100.));
        fixture::populate(&mut self.content, style, self.root.id())?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native Form".into(),
        width: 760,
        height: 640,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(1, acceptance::scenario());
    }
    AppRunner::new(Demo { window }).run(())
}
