//! Instance-local Select trigger styling; the default recipe and native model stay unchanged.
use gfx_ui_shadcn::{
    gfx_ui::{
        self, Color, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        var::{Dependency, StateCell},
    },
    select::{
        ControlColors, Select, SelectEvents, SelectState, SelectTrigger, SelectTriggerProps,
        SelectTriggerStyle, SelectTriggerVisualState,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
};
mod select_trigger_style {
    pub mod capture;
}
struct AppStyle {
    border: StateCell<Color>,
}
impl SelectTriggerStyle for AppStyle {
    fn color_dependencies(&self) -> Vec<Dependency> {
        vec![self.border.dependency()]
    }
    fn colors(
        &self,
        tokens: Tokens,
        state: SelectTriggerVisualState,
        mut base: ControlColors,
    ) -> ControlColors {
        if !state.disabled && !state.invalid && !state.focus_visible {
            base.border = self.border.get_val();
            if state.hovered {
                base.background = tokens.accent;
            }
        }
        base
    }
}
#[component(hierarchy:root {title first_select first second_select second})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    title: Text,
    #[child]
    first_select: Select,
    #[child]
    first: SelectTrigger<String, Text>,
    #[child]
    second_select: Select,
    #[child]
    second: SelectTrigger<String, Text>,
    #[default(SelectState::new(None))]
    state: SelectState,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let dark = std::env::var("SHADCN_MODE").as_deref() == Ok("dark");
        let theme = Theme::new(if dark { Mode::Dark } else { Mode::Light }, Style::Nova);
        let mut tokens = theme.tokens.get_val();
        tokens.input = Color::rgb(100, 110, 120);
        tokens.border = Color::rgb(80, 90, 100);
        tokens.ring = Color::rgb(0, 80, 200);
        tokens.accent = Color::rgb(25, 99, 235);
        tokens.destructive = Color::rgb(220, 0, 0);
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
            .text("Select trigger styles".to_owned());
        self.first_select
            .configure(ctx, &SelectState::new(None), SelectEvents::default())?;
        self.second_select
            .configure(ctx, &self.state, SelectEvents::default())?;
        self.first.configure(
            ctx,
            &theme,
            &self.first_select.context(),
            SelectTriggerProps::default(),
        )?;
        let border = StateCell::new(tokens.border);
        self.second.configure_with_style(
            ctx,
            &theme,
            &self.second_select.context(),
            SelectTriggerProps::default(),
            AppStyle {
                border: border.clone(),
            },
        )?;
        for (trigger, id, label, y) in [
            (&mut self.first, "default", "Default", 60.),
            (&mut self.second, "custom", "Custom", 120.),
        ] {
            trigger
                .position(absolute())
                .inset_left(px(24.))
                .inset_top(px(y))
                .width(px(220.))
                .automation_id(id);
            trigger.content_mut().text(label.to_owned());
        }
        let palette = theme.tokens.clone();
        let recolor = Command::new("select.recolor", "Change the live accent", move |_| {
            let mut t = palette.get_val();
            t.accent = Color::rgb(0, 142, 88);
            palette.set(t);
            Ok(())
        });
        let outline = Command::new(
            "select.border",
            "Change the additional border source",
            move |_| {
                border.set(Color::rgb(200, 120, 0));
                Ok(())
            },
        );
        let invalid = self.state.invalid.clone();
        let toggle = Command::new("select.invalid", "Toggle invalid", move |_| {
            invalid.set(!invalid.get_val());
            Ok(())
        });
        let read_only = self.state.read_only.clone();
        let readonly = Command::new("select.readonly", "Toggle readonly", move |_| {
            read_only.set(!read_only.get_val());
            Ok(())
        });
        let state = self.state.clone();
        let disabled = Command::new("select.disable", "Disable the native control", move |_| {
            state.read_only.set(false);
            state.disabled.set(true);
            Ok(())
        });
        let owner = self.root.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            for command in [&recolor, &outline, &toggle, &readonly, &disabled] {
                ctx.register_command(owner, command)?;
            }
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
        title: "Native Select style".into(),
        width: 400,
        height: 240,
        pixel_align: false,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("select-trigger-style")
                .step("Native style and input", select_trigger_style::capture::run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
