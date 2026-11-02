//! Real native Sheet acceptance: identical authored form and all four official edge recipes.
use gfx_ui_shadcn::{
    button::{Button, ButtonProps, ButtonVariant},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        text::TextWeight,
        var::State,
    },
    input::{Input, InputEvents, InputProps, InputState},
    sheet::*,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
#[path = "support/capture.rs"]
mod capture;
#[path = "sheets/scenario.rs"]
mod scenario;
#[component(hierarchy:root {title description})]
struct Heading {
    #[child]
    root: Rect,
    #[child]
    title: SheetTitle,
    #[child]
    description: SheetDescription,
}
#[component(hierarchy:root {label input})]
struct Fields {
    #[child]
    root: Rect,
    #[child]
    label: Text,
    #[child]
    input: Input,
}
#[component(hierarchy:root {save cancel})]
struct Actions {
    #[child]
    root: Rect,
    #[child]
    save: SheetClose<Button>,
    #[child]
    cancel: SheetClose<Button>,
}
#[component(hierarchy:root {header fields footer})]
struct Form {
    #[child]
    root: Rect,
    #[child]
    header: SheetHeader<Heading>,
    #[child]
    fields: Fields,
    #[child]
    footer: SheetFooter<Actions>,
}
impl Form {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        context: &SheetContext,
    ) -> gfx_ui::errors::Result<()> {
        let theme = context.theme()?;
        context
            .popup_semantics()
            .unwrap()
            .set_automation_id("content".to_owned());
        self.header.configure(&theme);
        self.header.automation_id("header");
        self.header
            .root
            .title
            .configure_in(ctx, &theme, "Edit profile", context)?;
        self.header.root.title.automation_id("title");
        self.header.root.description.configure_in(
            ctx,
            &theme,
            "Make changes to your profile here.",
            context,
        )?;
        self.header.root.description.automation_id("description");
        self.fields
            .root
            .pad(px(16.0))
            .gap(px(8.0))
            .flex_direction(flex_column())
            .automation_id("fields");
        self.fields
            .label
            .text("Name".to_owned())
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .automation_id("name-label");
        self.fields.input.configure(
            ctx,
            &theme,
            &InputState::new("Ada Lovelace"),
            InputProps {
                accessible_name: "Name",
                ..Default::default()
            },
            InputEvents::default(),
        )?;
        self.fields.input.automation_id("name");
        self.footer.configure();
        self.footer.automation_id("footer");
        for (part, label, id, variant) in [
            (
                &mut self.footer.root.save,
                "Save changes",
                "save",
                ButtonVariant::Default,
            ),
            (
                &mut self.footer.root.cancel,
                "Cancel",
                "cancel",
                ButtonVariant::Outline,
            ),
        ] {
            part.configure(
                ctx,
                &theme,
                context,
                ButtonProps {
                    label,
                    variant,
                    ..Default::default()
                },
                SheetActionEvents::default(),
            )?;
            part.automation_id(id);
        }
        Ok(())
    }
}
#[component(hierarchy:root {heading trigger log sheet},initialize:initialize)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    trigger: SheetTrigger<Button>,
    #[child]
    log: Text,
    #[child]
    sheet: Sheet,
    #[default(State::new(String::new()))]
    events: State<String>,
    #[default(State::new(String::new()))]
    completion: State<String>,
}
fn style() -> Style {
    if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        Style::Vega
    } else {
        Style::Nova
    }
}
fn mode() -> Mode {
    if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
        Mode::Dark
    } else {
        Mode::Light
    }
}
fn side() -> SheetSide {
    match std::env::var("SHADCN_SIDE").as_deref() {
        Ok("top") => SheetSide::Top,
        Ok("bottom") => SheetSide::Bottom,
        Ok("left") => SheetSide::Left,
        _ => SheetSide::Right,
    }
}
impl Scene {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let theme = Theme::new(mode(), style());
        theme.provide_text_style(ctx, self.root.id())?;
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background)
            .pad(px(24.0))
            .gap(px(16.0))
            .flex_direction(flex_column())
            .align_items(align_start());
        self.heading
            .text("Sheet".to_owned())
            .font_size(20.0)
            .line_height(28.0)
            .weight(TextWeight::SEMIBOLD)
            .automation_id("heading");
        let log = self.events.clone();
        let moving = self.completion.clone();
        let completed = self.completion.clone();
        let phase = self.completion.clone();
        self.sheet.configure::<Form, _>(
            ctx,
            &theme,
            &SheetState::new(false),
            SheetProps {
                side: side(),
                ..Default::default()
            },
            SheetEvents {
                on_open_change: Some(std::rc::Rc::new(move |open, event| {
                    moving.set("moving".to_owned());
                    let reason = match event.reason {
                        SheetChangeReason::TriggerPress => "trigger-press",
                        SheetChangeReason::EscapeKey => "escape-key",
                        SheetChangeReason::ClosePress => "close-press",
                        _ => "other",
                    };
                    log.set(format!("{}{open}:{reason};", log.get_ref()));
                    Ok(())
                })),
                on_open_change_complete: Some(std::rc::Rc::new(move |open| {
                    completed.set(if open { "open" } else { "closed" }.to_owned());
                    Ok(())
                })),
            },
            move |form, ctx, context| {
                form.root.automation_id("completion").semantic_value(&phase);
                form.configure(ctx, context)
            },
        )?;
        self.trigger.configure(
            ctx,
            &theme,
            &self.sheet.context(),
            ButtonProps {
                label: "Open sheet",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            None,
            SheetActionEvents::default(),
        )?;
        self.trigger.automation_id("trigger");
        self.log
            .position(absolute())
            .width(px(0.0))
            .height(px(0.0))
            .automation_id("events")
            .semantic_value(&self.events);
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let width = if std::env::var_os("SHADCN_NARROW").is_some() {
        480
    } else {
        960
    };
    let style = if style() == Style::Nova {
        "nova"
    } else {
        "vega"
    };
    let mode = if mode() == Mode::Light {
        "light"
    } else {
        "dark"
    };
    let side = match side() {
        SheetSide::Top => "top",
        SheetSide::Right => "right",
        SheetSide::Bottom => "bottom",
        SheetSide::Left => "left",
    };
    let suffix = if width < 640 { "-narrow" } else { "" };
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native Sheet".into(),
        width,
        height: 720,
        pixel_align: false,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(1, scenario::build(width, style, mode, side, suffix));
    }
    AppRunner::new(Demo { window }).run(())
}
