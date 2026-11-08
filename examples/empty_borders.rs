//! Native Empty border defaults and caller overrides; no browser runtime.
use gfx_ui_shadcn::{
    empty::Empty,
    gfx_ui::{
        self, Color, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        props::{BorderStyle, BorderWidths},
        var::StateCell,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
#[path = "empty_borders/capture.rs"]
mod capture;

#[component(hierarchy:root {
    title zero {zero_label} dashed {dash_label}
    solid {solid_label} mixed {mixed_label}
})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    title: Text,
    #[child]
    zero: Empty,
    #[child]
    zero_label: Text,
    #[child]
    dashed: Empty,
    #[child]
    dash_label: Text,
    #[child]
    solid: Empty,
    #[child]
    solid_label: Text,
    #[child]
    mixed: Empty,
    #[child]
    mixed_label: Text,
    #[default(StateCell::new(BorderWidths::all(0.)))]
    zero_width: StateCell<BorderWidths>,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let theme = Theme::new(mode, style);
        let mut tokens = theme.tokens.get_val();
        tokens.border = Color::rgb(80, 110, 140);
        theme.tokens.set(tokens);
        theme.provide_text_style(ctx, self.root.id())?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(tokens.background);
        self.title
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(12.))
            .text("Empty borders".to_owned())
            .font_size(16.);
        for (empty, label, id, text, top) in [
            (
                &mut self.zero,
                &mut self.zero_label,
                "zero",
                "Zero width · no outline",
                44.,
            ),
            (
                &mut self.dashed,
                &mut self.dash_label,
                "dashed",
                "Caller width · default dashes",
                184.,
            ),
            (
                &mut self.solid,
                &mut self.solid_label,
                "solid",
                "Caller solid style and color",
                324.,
            ),
            (
                &mut self.mixed,
                &mut self.mixed_label,
                "mixed",
                "Nonuniform caller widths",
                464.,
            ),
        ] {
            empty.configure(ctx, &theme)?;
            empty
                .position(absolute())
                .inset_left(px(24.))
                .inset_top(px(top))
                .width(px(400.))
                .height(px(112.))
                .automation_id(id);
            label.text(text.to_owned()).font_size(14.);
        }
        self.zero.root.surface_mut().border_widths(&self.zero_width);
        self.dashed
            .root
            .surface_mut()
            .border_widths(BorderWidths::all(1.));
        self.solid
            .root
            .surface_mut()
            .border_widths(BorderWidths::all(2.))
            .border_style(BorderStyle::Solid)
            .border_color(Color::rgb(190, 90, 40));
        self.mixed.root.surface_mut().border_widths(BorderWidths {
            left: 2.,
            top: 3.,
            right: 4.,
            bottom: 1.,
        });
        let palette = theme.tokens.clone();
        let recolor = Command::new(
            "empty-borders.recolor",
            "Change the border token",
            move |_| {
                let mut tokens = palette.get_val();
                tokens.border = Color::rgb(40, 150, 100);
                palette.set(tokens);
                Ok(())
            },
        );
        let widths = self.zero_width.clone();
        let show = Command::new(
            "empty-borders.width",
            "Add a caller border width",
            move |_| {
                widths.set(BorderWidths::all(1.));
                Ok(())
            },
        );
        let owner = self.root.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            ctx.register_command(owner, &recolor)?;
            ctx.register_command(owner, &show)?;
            Ok(())
        });
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Empty borders".into(),
        width: 448,
        height: 620,
        default_font: Some(FONT_FAMILY),
        pixel_align: false,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("empty-borders").step(
                "Recipe, zero widths, caller override and live token",
                capture::run,
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
