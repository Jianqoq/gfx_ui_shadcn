//! Actual EmptyMedia intrinsic-size/variant scene, sharing SVG assets with the browser oracle.
use gfx_ui_shadcn::{
    empty::{EmptyMedia, EmptyMediaProps, EmptyMediaVariant},
    gfx_ui::{
        self, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Svg, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        var::StateCell,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
const WIDE: &str = include_str!("../tests/fixtures/empty-intrinsic-wide.svg");
const TALL: &str = include_str!("../tests/fixtures/empty-intrinsic-tall.svg");
#[path = "empty_intrinsic/capture.rs"]
mod capture;

#[component(hierarchy:root {
    title natural_label natural {natural_svg}
    tall_label tall {tall_svg} icon_label icon {icon_svg}
    authored_label authored {authored_svg}
}, prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    title: Text,
    #[child]
    natural_label: Text,
    #[child]
    natural: EmptyMedia,
    #[child]
    natural_svg: Svg,
    #[child]
    tall_label: Text,
    #[child]
    tall: EmptyMedia,
    #[child]
    tall_svg: Svg,
    #[child]
    icon_label: Text,
    #[child]
    icon: EmptyMedia,
    #[child]
    icon_svg: Svg,
    #[child]
    authored_label: Text,
    #[child]
    authored: EmptyMedia,
    #[child]
    authored_svg: Svg,
    #[default(StateCell::new(EmptyMediaVariant::Default))]
    variant: StateCell<EmptyMediaVariant>,
    #[default(StateCell::new(false))]
    swapped: StateCell<bool>,
    #[default(false)]
    applied_swap: bool,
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
        theme.provide_text_style(ctx, self.root.id())?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        self.title
            .text("Empty · intrinsic SVG".to_owned())
            .font_size(16.)
            .line_height(24.)
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(24.));
        for (label, media, svg, id, text, top, xml, variant) in [
            (
                &mut self.natural_label,
                &mut self.natural,
                &mut self.natural_svg,
                "natural",
                "Default media",
                90.,
                WIDE,
                EmptyMediaVariant::Default,
            ),
            (
                &mut self.tall_label,
                &mut self.tall,
                &mut self.tall_svg,
                "tall",
                "Non-square SVG",
                210.,
                TALL,
                EmptyMediaVariant::Default,
            ),
            (
                &mut self.icon_label,
                &mut self.icon,
                &mut self.icon_svg,
                "icon",
                "Icon media",
                330.,
                WIDE,
                EmptyMediaVariant::Icon,
            ),
            (
                &mut self.authored_label,
                &mut self.authored,
                &mut self.authored_svg,
                "authored",
                "Authored size",
                450.,
                WIDE,
                EmptyMediaVariant::Default,
            ),
        ] {
            label
                .text(text.to_owned())
                .font_size(14.)
                .line_height(20.)
                .position(absolute())
                .inset_left(px(24.))
                .inset_top(px(top));
            media.configure(
                ctx,
                &theme,
                EmptyMediaProps {
                    variant,
                    variant_source: (id == "natural").then_some(&self.variant),
                },
            )?;
            media
                .position(absolute())
                .inset_left(px(350.))
                .inset_top(px(top))
                .automation_id(id);
            svg.data(xml)?;
            svg.automation_id(format!("{id}-svg"));
        }
        self.authored_svg.width(px(48.)).height(px(18.));
        let variant = self.variant.clone();
        let toggle = Command::new(
            "empty-intrinsic.variant",
            "Toggle media variant",
            move |_| {
                variant.set(if variant.get_val() == EmptyMediaVariant::Default {
                    EmptyMediaVariant::Icon
                } else {
                    EmptyMediaVariant::Default
                });
                Ok(())
            },
        );
        let swapped = self.swapped.clone();
        let swap = Command::new(
            "empty-intrinsic.swap",
            "Replace the SVG document",
            move |_| {
                swapped.set(!swapped.get_val());
                Ok(())
            },
        );
        let owner = self.root.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            ctx.register_command(owner, &toggle)?;
            ctx.register_command(owner, &swap)?;
            Ok(())
        });
        Ok(())
    }
}
impl Scene {
    fn prepare(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let swapped = self.swapped.get_val();
        if self.applied_swap != swapped {
            self.natural_svg.data(if swapped { TALL } else { WIDE })?;
            self.applied_swap = swapped;
        }
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Empty intrinsic SVG".into(),
        width: 600,
        height: 600,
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
            AutomationScenario::new("empty-intrinsic").step(
                "Intrinsic size, variant restoration and document replacement",
                capture::run,
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
