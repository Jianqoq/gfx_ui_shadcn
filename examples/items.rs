//! Real native Item compositions compared with untouched pinned generated Item parts.
#[path = "support/item_acceptance.rs"]
mod acceptance;
#[path = "support/item_fixture.rs"]
mod fixture;
use gfx_ui_shadcn::{
    data::DataAttributes,
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::DynChildren,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: DataAttributes<DynChildren>,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let theme = Theme::new(mode, style);
        theme
            .motion
            .set(gfx_ui::animation::VisualTransition::Instant);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad_left(px(24.))
            .pad_top(px(24.))
            .flex_direction(flex_column());
        self.root
            .root
            .surface_mut()
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;
        let command_owner = self.id();
        let name = std::env::var("SHADCN_ITEM").unwrap_or_else(|_| "default-default".into());
        let spec = fixture::cases()
            .into_iter()
            .find(|case| case["name"] == name)
            .ok_or_else(|| anyhow::anyhow!("unknown Item case {name}"))?;
        fixture::populate(&mut self.root.root, &theme, spec, command_owner)?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native Item".into(),
        width: 760,
        height: 540,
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
