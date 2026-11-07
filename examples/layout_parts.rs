//! Matching native keyboard hints and responsive arbitrary-content ratio containers.
use gfx_ui_shadcn::{
    aspect_ratio::AspectRatio,
    data::{Attributes, DataAttributes},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        props::BorderRadius,
        text::TextWeight,
    },
    kbd::{Kbd, KbdGroup, KbdProps},
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
};
const COMMAND: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 6v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3V6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3"/></svg>"#;
#[component(hierarchy:root {label})]
struct Content {
    #[child]
    root: Rect,
    #[child]
    label: Text,
}
impl Content {
    fn configure(&mut self, theme: &Theme, label: &str) {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .justify_content(justify_center())
            .align_items(align_center())
            .color(theme.tokens.get_val().muted);
        self.label
            .text(label.to_owned())
            .font_size(14.0)
            .line_height(20.0)
            .family(FONT_FAMILY)
            .color(theme.tokens.get_val().muted_foreground);
    }
}
#[component(hierarchy:root {heading group icon tooltip {tooltip_key} ratio_heading wide square})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    group: KbdGroup,
    #[child]
    icon: Kbd,
    #[child]
    tooltip: DataAttributes<Rect>,
    #[child]
    tooltip_key: Kbd,
    #[child]
    ratio_heading: Text,
    #[child]
    wide: AspectRatio,
    #[child]
    square: AspectRatio,
}
impl Panel {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        mode: Mode,
        prefix: &str,
    ) -> anyhow::Result<()> {
        let theme = Theme::default();
        theme.tokens.set(Tokens::neutral(mode));
        self.root
            .flex_direction(flex_column())
            .flex_grow(1.0)
            .flex_basis(px(0.0))
            .min_width(px(0.0))
            .pad(px(24.0))
            .gap(px(16.0))
            .color(theme.tokens.get_val().background);
        for (heading, label) in [
            (&mut self.heading, "Keyboard hints"),
            (&mut self.ratio_heading, "Aspect ratio"),
        ] {
            heading
                .text(label.to_owned())
                .font_size(16.0)
                .line_height(24.0)
                .weight(TextWeight::MEDIUM)
                .family(FONT_FAMILY)
                .color(theme.tokens.get_val().foreground);
        }
        self.group.configure();
        for label in ["Ctrl", "Shift", "K"] {
            let theme = theme.clone();
            let prefix = prefix.to_owned();
            self.group
                .root
                .handle()
                .push_with::<Kbd, _>(move |key, _| {
                    key.configure(
                        &theme,
                        KbdProps {
                            label,
                            ..Default::default()
                        },
                    )?;
                    key.automation_id(format!("{prefix}-kbd-{label}"));
                    Ok(())
                })?;
        }
        self.icon.configure(
            &theme,
            KbdProps {
                label: "K",
                icon: Some(COMMAND),
            },
        )?;
        self.tooltip.configure(
            ctx,
            &gfx_ui::var::State::new(Attributes::default().with("slot", "tooltip-content")),
        )?;
        self.tooltip
            .root
            .width(px(200.0))
            .height(px(36.0))
            .flex_direction(flex_row())
            .align_items(align_center())
            .pad(px(8.0))
            .border_radius(BorderRadius::all(8.0))
            .color(theme.tokens.get_val().foreground);
        self.tooltip_key.configure(
            &theme,
            KbdProps {
                label: "Esc",
                ..Default::default()
            },
        )?;
        for (aspect, ratio, width, label, name) in [
            (&mut self.wide, 16.0 / 9.0, 320.0, "16 : 9", "wide"),
            (&mut self.square, 1.0, 120.0, "1 : 1", "square"),
        ] {
            aspect.configure(ratio);
            aspect.root.width(px(width));
            aspect.automation_id(format!("{prefix}-{name}"));
            let theme = theme.clone();
            aspect
                .root
                .handle()
                .push_with::<Content, _>(move |content, _| {
                    content.configure(&theme, label);
                    Ok(())
                })?;
        }
        Ok(())
    }
}
#[component(hierarchy:root {light dark})]
struct LayoutParts {
    #[child]
    root: Rect,
    #[child]
    light: Panel,
    #[child]
    dark: Panel,
}
impl WidgetInit for LayoutParts {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_row());
        self.light.configure(ctx, Mode::Light, "light")?;
        self.dark.configure(ctx, Mode::Dark, "dark")?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct LayoutPartsApp {
    window: Window<LayoutParts>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui · Native layout parts".into(),
        width: 920,
        height: 640,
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
            gfx_ui::automation::AutomationScenario::new("native-layout-parts").step(
                "Ratio geometry and static keyboard text",
                |ui| async move {
                    for prefix in ["light", "dark"] {
                        let bounds = ui
                            .wait_for_id(format!("{prefix}-wide"))
                            .visible()
                            .await?
                            .snapshot()
                            .await?
                            .bounds;
                        assert_eq!((bounds.width, bounds.height), (320.0, 180.0));
                        let key = ui
                            .wait_for_id(format!("{prefix}-kbd-K"))
                            .visible()
                            .await?
                            .snapshot()
                            .await?;
                        assert!(!key.focusable && !key.clickable);
                    }
                    ui.screenshot_full()
                        .await?
                        .save("artifacts/native-layout-parts.png")?;
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(LayoutPartsApp { window }).run(())
}
