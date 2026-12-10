//! Native Field description links using the authored-content host.
use gfx_ui_shadcn::{
    field::{DescriptionPosition, FieldDescription, FieldTextProps},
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

#[component(hierarchy:root {link})]
struct WrappedLink {
    #[child]
    root: Rect,
    #[child]
    link: TextLink,
}

#[component(hierarchy:root {direct nested status})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    direct: FieldDescription,
    #[child]
    nested: FieldDescription,
    #[child]
    status: Text,
}

fn style() -> Style {
    if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        Style::Vega
    } else {
        Style::Nova
    }
}

fn configure_link(
    link: &mut TextLink,
    ctx: &mut BuildContext,
    theme: &Theme,
    id: &str,
    href: &str,
    events: TextLinkEvents,
) -> gfx_ui::errors::Result<()> {
    link.configure(
        ctx,
        theme,
        None,
        TextLinkProps {
            label: "View details",
            href: Some(href),
            ..Default::default()
        },
        events,
    )?;
    link.width(px(140.)).height(px(24.)).automation_id(id);
    link.label.automation_id(format!("{id}-label"));
    Ok(())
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
            .color(tokens.background);
        self.root.interaction_handle().set_focus_target(true);
        for (description, y) in [(&mut self.direct, 80.), (&mut self.nested, 164.)] {
            description.configure(
                &theme,
                FieldTextProps {
                    text: "",
                    custom: true,
                },
                DescriptionPosition::default(),
            );
            description
                .position(absolute())
                .inset_left(px(24.))
                .inset_top(px(y))
                .width(px(320.))
                .height(px(32.));
        }

        let status = State::new("Ready".to_owned());
        let activations = StateCell::new(0_u32);
        let events = TextLinkEvents::new({
            let status = status.clone();
            move |href, _| {
                let count = activations.get_val() + 1;
                activations.set(count);
                status.set(format!("{href} · {count}"));
                Ok(())
            }
        });
        let direct_theme = theme.clone();
        let direct_events = events.clone();
        self.direct
            .content
            .handle()
            .push_with::<TextLink, _>(move |link, ctx| {
                configure_link(link, ctx, &direct_theme, "direct", "#direct", direct_events)
            })
            .map_err(anyhow::Error::from)?;
        let nested_theme = theme.clone();
        self.nested
            .content
            .handle()
            .push_with::<WrappedLink, _>(move |wrapper, ctx| {
                wrapper
                    .root
                    .width(px(140.))
                    .height(px(24.))
                    .color(Color::TRANSPARENT);
                configure_link(
                    &mut wrapper.link,
                    ctx,
                    &nested_theme,
                    "nested",
                    "#nested",
                    events,
                )
            })
            .map_err(anyhow::Error::from)?;
        self.status
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(242.))
            .text(&status)
            .accessible_name(&status)
            .semantic_role(SemanticRole::Status)
            .automation_id("status");

        let palette = theme.tokens.clone();
        let recolor = Command::new(
            "field-links.recolor",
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
        title: "Native Field description links".into(),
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
            AutomationScenario::new("field-description-links").step(
                "Verify direct and nested anchor paint, theme updates and keyboard behavior",
                |ui| capture::run(ui, "field"),
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
