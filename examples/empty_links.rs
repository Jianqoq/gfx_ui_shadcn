//! Real native Empty description anchors; navigation is local to this fixture.
use gfx_ui_shadcn::{
    empty::EmptyDescription,
    gfx_ui::{
        self, Color, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::SemanticRole,
        var::{State, StateCell},
    },
    prose::{TextLink, TextLinkEvents, TextLinkProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
#[path = "empty_links/capture.rs"]
mod capture;

#[component(hierarchy:root {
    title direct_caption direct_description {direct}
    nested_caption nested_description {wrapper {nested}} status
})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    title: Text,
    #[child]
    direct_caption: Text,
    #[child]
    direct_description: EmptyDescription,
    #[child]
    direct: TextLink,
    #[child]
    nested_caption: Text,
    #[child]
    nested_description: EmptyDescription,
    #[child]
    wrapper: Rect,
    #[child]
    nested: TextLink,
    #[child]
    status: Text,
    #[default(State::new("Ready".to_owned()))]
    log: State<String>,
    #[default(StateCell::new(0_u32))]
    activations: StateCell<u32>,
}

fn style() -> Style {
    match std::env::var("SHADCN_STYLE").as_deref() {
        Ok("vega") => Style::Vega,
        _ => Style::Nova,
    }
}

impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let theme = Theme::new(mode, style());
        let mut tokens = theme.tokens.get_val();
        tokens.primary = Color::rgb(37, 99, 235);
        theme.tokens.set(tokens);
        theme.provide_text_style(ctx, self.root.id())?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(tokens.background)
            .automation_id("page");
        self.root.interaction_handle().set_focus_target(true);
        self.title
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(20.))
            .text("Empty description links".to_owned())
            .font_size(18.);
        for (caption, text, y) in [
            (
                &mut self.direct_caption,
                "Direct child · source decoration",
                58.,
            ),
            (
                &mut self.nested_caption,
                "Nested child · inherited text",
                142.,
            ),
        ] {
            caption
                .position(absolute())
                .inset_left(px(24.))
                .inset_top(px(y))
                .text(text.to_owned())
                .font_size(12.)
                .color(tokens.muted_foreground);
        }
        let log = self.log.clone();
        let activations = self.activations.clone();
        for (description, link, id, href, y) in [
            (
                &mut self.direct_description,
                &mut self.direct,
                "direct",
                "#direct",
                80.,
            ),
            (
                &mut self.nested_description,
                &mut self.nested,
                "nested",
                "#nested",
                164.,
            ),
        ] {
            description.configure(ctx, &theme)?;
            description
                .position(absolute())
                .inset_left(px(24.))
                .inset_top(px(y))
                .width(px(320.))
                .height(px(32.));
            let log = log.clone();
            let activations = activations.clone();
            link.configure(
                ctx,
                &theme,
                None,
                TextLinkProps {
                    label: "View details",
                    href: Some(href),
                    ..Default::default()
                },
                TextLinkEvents::new(move |href, _| {
                    let count = activations.get_val() + 1;
                    activations.set(count);
                    log.set(format!("{href} · {count}"));
                    Ok(())
                }),
            )?;
            link.width(px(140.)).height(px(24.)).automation_id(id);
            link.label.automation_id(format!("{id}-label"));
        }
        self.wrapper
            .width(px(140.))
            .height(px(24.))
            .color(Color::TRANSPARENT);
        self.status
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(242.))
            .text(&self.log)
            .accessible_name(&self.log)
            .semantic_role(SemanticRole::Status)
            .font_size(12.)
            .automation_id("status");
        let palette = theme.tokens.clone();
        let recolor = Command::new(
            "empty-links.recolor",
            "Change the primary color",
            move |_| {
                let mut tokens = palette.get_val();
                tokens.primary = Color::rgb(0, 142, 88);
                palette.set(tokens);
                Ok(())
            },
        );
        let owner = self.root.id();
        self.root.on_mounted(ctx, move |event| {
            event.build_context()?.register_command(owner, &recolor)?;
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
        title: "Native Empty description links".into(),
        width: 560,
        height: 300,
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
            AutomationScenario::new("empty-links").step(
                "Direct selectors, paint, live primary and activation",
                |ui| capture::run(ui, "empty"),
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
