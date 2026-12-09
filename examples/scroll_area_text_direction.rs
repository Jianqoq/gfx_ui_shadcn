//! Actual native paragraph fragments under independent CSS and nonvisual direction scopes.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Empty, Rect, Text, TextSelection},
        layout::StyleExt,
        lib::{
            cosmic_text::Cursor,
            taffy::{Dimension, Display, Overflow},
        },
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        text::{TextAlign, TextDirection, TextLineHeight, TextStyle, TextWrap},
        var::{State, StateCell},
    },
    scroll_area::{ScrollArea, ScrollAreaProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
#[path = "scroll_area_text_direction/capture.rs"]
mod capture;
const COPY: [&str; 3] = ["AAPL 42.50 USD", "BTC 63,420.50 USDT", "Net P&L +84.00 USD"];
fn choice() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_TEXT_DIRECTION_CASE").unwrap_or_else(|_| "rtl-inherit".into()),
    )
}
fn dir(value: &str) -> Direction {
    if value == "rtl" {
        Direction::Rtl
    } else {
        Direction::Ltr
    }
}
fn flip(value: Direction) -> Direction {
    if value == Direction::Rtl {
        Direction::Ltr
    } else {
        Direction::Rtl
    }
}
#[component(hierarchy:root {line})]
struct Body {
    #[child]
    root: Rect,
    #[child]
    line: Text,
}
#[component(hierarchy:root {move_button context resize css read})]
struct Actions {
    #[child]
    root: Empty,
    #[child]
    move_button: Button,
    #[child]
    context: Button,
    #[child]
    resize: Button,
    #[child]
    css: Button,
    #[child]
    read: Button,
}
#[component(hierarchy:root {scope actions status},prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    scope: DirectionProvider<ScrollArea<Body>>,
    #[child]
    actions: Actions,
    #[child]
    status: Rect,
    #[default(State::new("{}".to_owned()))]
    report: State<String>,
}
impl Scene {
    fn prepare(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let area = &self.scope.root;
        let body = area.content();
        let fragments: Option<Vec<_>> = COPY
            .iter()
            .enumerate()
            .map(|(line, source)| {
                body.line
                    .range_rects(TextSelection::new(
                        Some(Cursor::new(line, 0)),
                        Some(Cursor::new(line, source.len())),
                    ))
                    .map(|rects| {
                        rects
                            .into_iter()
                            .map(|(x, _, width, _)| json!({"x":x,"width":width}))
                            .collect::<Vec<_>>()
                    })
            })
            .collect();
        // Read is a real control in both fixtures. After an operation settles, its redraw lets
        // this prepare hook read committed glyph geometry, rather than guessing future layout.
        let Some(fragments) = fragments else {
            return Ok(());
        };
        let Some(rtl) = body
            .line
            .get_buffer()
            .layout_runs()
            .next()
            .map(|run| run.rtl)
        else {
            return Ok(());
        };
        let s = area.context().snapshot()?;
        let (x, y) = body.root.get_base().get_global_pos();
        let (width, height) = body.root.get_size();
        let report = json!({"cssDirection":if s.direction==Direction::Rtl{"rtl"}else{"ltr"},
            "paragraphDirection":if rtl{"rtl"}else{"ltr"},"offset":[s.offset.0,s.offset.1],
            "content":{"x":x,"y":y,"width":width,"height":height},"fragments":fragments})
        .to_string();
        if *self.report.get_ref() != report {
            self.report.set(report);
        }
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, case) = choice();
        let parts: Vec<_> = case.split('-').collect();
        anyhow::ensure!(
            parts.len() == 2 || parts.len() == 3 && parts[1] == "body",
            "Expected CSS-alignment or CSS-body-direction"
        );
        let css = StateCell::new(dir(parts[0]));
        let context = StateCell::new(flip(css.get_val()));
        let width = StateCell::new(Dimension::length(240.));
        let height = StateCell::new(Dimension::length(160.));
        let theme = Theme::new(
            if mode == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if style == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        self.root
            .display(Display::Block)
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        ctx.provide_text_style(
            self.id(),
            TextStyle {
                family: Some(FONT_FAMILY),
                font_size: Some(14.),
                line_height: Some(TextLineHeight::Pixels(24.)),
                color: Some(gfx_ui::Brush::Solid(theme.tokens.get_val().foreground)),
                ..Default::default()
            },
        )?;
        self.scope.configure(ctx, Some(&context))?;
        let area = &mut self.scope.root;
        area.position(absolute())
            .inset_left(px(24.))
            .inset_top(px(24.))
            .width(&width)
            .height(&height);
        area.inner
            .root
            .border_widths(gfx_ui::props::BorderWidths::all(1.))
            .border_color(theme.tokens.get_val().border);
        area.border_radius(gfx_ui::props::BorderRadius::all(8.));
        area.configure(
            ctx,
            &theme,
            ScrollAreaProps {
                direction_source: Some(&css),
                horizontal_scrollbar: true,
                ..Default::default()
            },
        )?;
        area.automation_id("area");
        let controller = area.context();
        let body = area.content_mut();
        body.root
            .display(Display::Block)
            .width(px(360.))
            .height(px(520.))
            .pad(px(16.))
            .overflow_x(Overflow::Clip)
            .overflow_y(Overflow::Clip)
            .clip_children(true)
            .color(gfx_ui::Color::TRANSPARENT);
        body.line
            .text(COPY.join("\n"))
            .font_size(14.)
            .line_height(24.)
            .width(pct(100.));
        body.line.wrap(TextWrap::None);
        if parts[1] == "body" {
            let direction = match parts[2] {
                "ltr" => TextDirection::Ltr,
                "rtl" => TextDirection::Rtl,
                "auto" => TextDirection::Auto,
                _ => anyhow::bail!("Invalid body direction"),
            };
            ctx.provide_text_style(
                body.root.id(),
                TextStyle {
                    direction: Some(direction),
                    ..Default::default()
                },
            )?;
        } else if parts[1] != "inherit" {
            body.line.align(match parts[1] {
                "start" => TextAlign::Start,
                "end" => TextAlign::End,
                "left" => TextAlign::Left,
                "right" => TextAlign::Right,
                "center" => TextAlign::Center,
                _ => anyhow::bail!("Invalid alignment"),
            });
        }
        self.status
            .width(px(0.))
            .height(px(0.))
            .automation_id("status")
            .semantic_value(&self.report);
        self.actions.move_button.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Move",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                controller.scroll_to(61., 37.)?;
                Ok(())
            }),
        )?;
        self.actions.context.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Context",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                context.set(flip(context.get_val()));
                Ok(())
            }),
        )?;
        self.actions.resize.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Resize",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                width.set(Dimension::length(280.));
                height.set(Dimension::length(180.));
                Ok(())
            }),
        )?;
        self.actions.css.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "CSS",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                css.set(flip(css.get_val()));
                Ok(())
            }),
        )?;
        self.actions.read.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Read",
                ..Default::default()
            },
            ButtonEvents::new(|event| {
                event.request_redraw();
                Ok(())
            }),
        )?;
        self.actions
            .root
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(216.))
            .gap(px(8.));
        for (button, id) in [
            (&mut self.actions.move_button, "move"),
            (&mut self.actions.context, "context"),
            (&mut self.actions.resize, "resize"),
            (&mut self.actions.css, "css"),
            (&mut self.actions.read, "read"),
        ] {
            button.automation_id(id);
        }
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct TextDirectionApp {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Scroll Area text directions".into(),
        width: 540,
        height: 320,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("scroll-area-text-direction")
                .step("Committed paragraph geometry", capture::capture),
        );
    }
    AppRunner::new(TextDirectionApp { window }).run(())
}
