//! Actual independent CSS, Viewport-provider and Scrollbar-provider direction acceptance.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Empty, Rect, Text},
        input::MouseButton,
        layout::StyleExt,
        lib::taffy::{Display, Overflow},
        macros::{app, component},
        prelude::*,
        semantics::{AutomationBounds, AutomationValue},
        text::{TextStyle, TextWrap},
        var::{State, StateCell},
    },
    scroll_area::{
        ScrollArea, ScrollAreaContext, ScrollAreaProps, ScrollBar, ScrollBarProps,
        ScrollOrientation,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
#[path = "scroll_area_direction/capture.rs"]
mod capture;
#[path = "scroll_area_direction/fractional.rs"]
mod fractional;
#[path = "support/scroll_area_refresh.rs"]
mod scroll_area_refresh;
fn choice() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_DIRECTION_CASE").unwrap_or_else(|_| "ltr-ltr-ltr".into()),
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
#[component(hierarchy:root {label})]
struct Content {
    #[child]
    root: Rect,
    #[child]
    label: Text,
}
#[component(hierarchy:area {bar})]
struct Panel {
    #[child]
    area: ScrollArea<Content>,
    #[child]
    bar: DirectionProvider<ScrollBar>,
}
#[component(hierarchy:root {move_button context rewind css})]
struct Actions {
    #[child]
    root: Empty,
    #[child]
    move_button: Button,
    #[child]
    context: Button,
    #[child]
    rewind: Button,
    #[child]
    css: Button,
}
#[component(hierarchy:root {scope actions status},prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    scope: DirectionProvider<Panel>,
    #[child]
    actions: Actions,
    #[child]
    status: Rect,
    #[default(None)]
    report: Option<ScrollAreaContext>,
    #[default(State::new("{}".to_owned()))]
    report_text: State<String>,
}
impl Scene {
    fn prepare(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if let Some(c) = &self.report {
            let s = c.snapshot()?;
            let edges = c.overflow_state()?;
            let text = json!({
                "cssDirection": if s.direction == Direction::Rtl { "rtl" } else { "ltr" },
                "rawScrollLeft": s.offset.0 * if s.direction == Direction::Rtl { -1. } else { 1. },
                "scrollTop": s.offset.1,
                "offset": s.offset.0,
                "edges": {"xStart":edges.x_start,"xEnd":edges.x_end},
            })
            .to_string();
            if *self.report_text.get_ref() != text {
                self.report_text.set(text);
            }
        }
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, case) = choice();
        let fractional = fractional::Case::read()?;
        let left = fractional.as_ref().map_or(24., |case| case.left);
        let [width, height] = fractional.as_ref().map_or([240., 160.], |case| case.area);
        let [content_width, content_height] = fractional
            .as_ref()
            .map_or([360., 520.], |case| case.content);
        let move_y = if fractional.is_some() { 137. } else { 0. };
        let parts: Vec<_> = case.split('-').collect();
        anyhow::ensure!(parts.len() == 3, "Expected CSS-context-bar directions");
        let css = StateCell::new(dir(parts[0]));
        let rail_css_case = std::env::var("SHADCN_RAIL_CSS_CASE").ok();
        use gfx_ui::lib::taffy::Direction as CssDirection;
        let rail_css = StateCell::new(match css.get_val() {
            Direction::Ltr => CssDirection::Rtl,
            Direction::Rtl => CssDirection::Ltr,
        });
        let context = StateCell::new(dir(parts[1]));
        let bar = StateCell::new(dir(parts[2]));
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
        theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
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
                line_height: Some(24.0.into()),
                color: Some(gfx_ui::Brush::Solid(theme.tokens.get_val().foreground)),
                ..Default::default()
            },
        )?;
        self.scope.configure(ctx, Some(&context))?;
        self.scope.root.bar.configure(ctx, Some(&bar))?;
        let panel = &mut self.scope.root;
        panel
            .area
            .position(absolute())
            .inset_left(px(left))
            .inset_top(px(24.))
            .width(px(width))
            .height(px(height));
        panel
            .area
            .inner
            .root
            .border_widths(gfx_ui::props::BorderWidths::all(1.))
            .border_color(theme.tokens.get_val().border);
        panel
            .area
            .border_radius(gfx_ui::props::BorderRadius::all(8.));
        panel.area.configure(
            ctx,
            &theme,
            ScrollAreaProps {
                direction_source: Some(&css),
                ..Default::default()
            },
        )?;
        panel.area.automation_id("area");
        let c = panel.area.context();
        panel.bar.root.configure(
            ctx,
            &theme,
            &c,
            ScrollBarProps {
                orientation: ScrollOrientation::Horizontal,
                ..Default::default()
            },
        )?;
        panel.bar.root.automation_id("horizontal");
        panel.bar.root.thumb_mut().automation_id("thumb");
        if let Some(case) = rail_css_case.as_deref() {
            anyhow::ensure!(
                matches!(case, "inherited" | "authored"),
                "Unknown rail CSS case"
            );
            panel.bar.root.layout_direction(&rail_css);
            let thumb = panel.bar.root.thumb_mut();
            thumb.margin_left(px(5.)).margin_right(px(16.));
            if case == "authored" {
                thumb.layout_direction(match css.get_val() {
                    Direction::Ltr => CssDirection::Ltr,
                    Direction::Rtl => CssDirection::Rtl,
                });
            }
        }
        if let Some(case) = fractional.as_ref() {
            case.style_rails(&mut panel.area, &mut panel.bar.root);
        }
        let body = panel.area.content_mut();
        body.root
            .display(Display::Block)
            .width(px(content_width))
            .height(px(content_height))
            .pad(px(16.))
            .overflow_x(Overflow::Clip)
            .overflow_y(Overflow::Clip)
            .clip_children(true)
            .color(gfx_ui::Color::TRANSPARENT)
            .automation_id("content");
        body.label
            .text(
                (1..=20)
                    .map(|i| format!("Observation {i:02} \u{b7} AAPL"))
                    .collect::<Vec<_>>()
                    .join("\n"),
            )
            .font_size(14.)
            .line_height(24.)
            .wrap(TextWrap::None);
        self.status
            .width(px(0.))
            .height(px(0.))
            .automation_id("status")
            .semantic_value(&self.report_text);
        self.report = Some(c.clone());
        if fractional.is_some() || rail_css_case.is_some() {
            scroll_area_refresh::install(ctx, self.id(), c.clone())?;
        }
        let move_c = c.clone();
        self.actions.move_button.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Move",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                move_c.scroll_to(61., move_y)?;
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
                if rail_css_case.is_some() {
                    rail_css.set(match rail_css.get_val() {
                        CssDirection::Ltr => CssDirection::Rtl,
                        CssDirection::Rtl => CssDirection::Ltr,
                    });
                } else {
                    context.set(flip(context.get_val()));
                }
                Ok(())
            }),
        )?;
        self.actions.rewind.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Rewind",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                c.scroll_to(0., 0.)?;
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
        self.actions
            .root
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(216.))
            .gap(px(8.));
        for (b, id) in [
            (&mut self.actions.move_button, "move"),
            (&mut self.actions.context, "context"),
            (&mut self.actions.rewind, "rewind"),
            (&mut self.actions.css, "css"),
        ] {
            b.automation_id(id);
        }
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct DirectionApp {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Scroll Area independent directions".into(),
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
            AutomationScenario::new("scroll-area-direction")
                .step("Independent context and CSS direction", capture::capture),
        );
    }
    AppRunner::new(DirectionApp { window }).run(())
}
