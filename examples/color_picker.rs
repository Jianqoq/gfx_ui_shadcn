//! A host-owned Popover with exact RGBA preview and explicit Apply/Cancel.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    color_picker::{ColorPicker, ColorPickerEvents, ColorPickerState, ColorPickerSubscription},
    gfx_ui::{
        self, Color, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        var::{State, StateCell},
    },
    popover::{
        Popover, PopoverActionEvents, PopoverEvents, PopoverProps, PopoverState, PopoverTrigger,
        PopoverTriggerProps,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::rc::Rc;
mod color_picker {
    pub mod capture;
}
fn choice() -> (String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
    )
}
fn bytes(c: Color) -> [u8; 4] {
    [c.r, c.g, c.b, c.a]
}
#[component(hierarchy:root {picker actions {cancel apply}})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    picker: ColorPicker,
    #[child]
    actions: Rect,
    #[child]
    cancel: Button,
    #[child]
    apply: Button,
    #[default(None)]
    subscription: Option<ColorPickerSubscription>,
}
impl Panel {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &ColorPickerState,
        preview: &StateCell<Color>,
        packet: &State<String>,
        replace_next_preview: &StateCell<bool>,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .width(pct(100.))
            .flex_direction(flex_column())
            .gap(px(16.));
        let drawing = preview.clone();
        let source = state.value.clone();
        let replace = replace_next_preview.clone();
        self.picker.configure(
            ctx,
            theme,
            state,
            Default::default(),
            ColorPickerEvents {
                on_preview: Some(Rc::new(move |value| {
                    drawing.set_if_changed(value);
                    if replace.get_val() {
                        replace.set(false);
                        source.set(Color {
                            r: 1,
                            g: 35,
                            b: 171,
                            a: 128,
                        });
                    }
                })),
                ..Default::default()
            },
        )?;
        self.picker.width(pct(100.)).automation_id("picker");
        self.picker.area.height(px(180.)).automation_id("area");
        self.picker.hue.automation_id("hue");
        self.picker.alpha.automation_id("alpha");
        self.picker.hex.automation_id("hex");
        self.actions
            .width(pct(100.))
            .justify_content(justify_flex_end())
            .gap(px(8.));
        let current = self.picker.context();
        let active = state.active.clone();
        self.cancel.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Cancel",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                current.cancel()?;
                active.set(false);
                Ok(())
            }),
        )?;
        self.cancel.automation_id("cancel");
        let current = self.picker.context();
        let active = state.active.clone();
        let disabled = StateCell::new(true);
        self.apply.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Apply",
                disabled: Some(&disabled),
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                if current.commit()? {
                    active.set(false);
                }
                Ok(())
            }),
        )?;
        self.apply.automation_id("apply");
        let packet = packet.clone();
        self.subscription = Some(self.picker.context().observe(move |s| {
            disabled.set_if_changed(!(s.active && !s.disabled && s.valid && s.dirty));
            packet.set_if_changed(json!({
                "value":bytes(s.value), "preview":bytes(s.preview), "hex":s.hex,
                "hue":s.hue,"saturation":s.saturation,"brightness":s.brightness,
                "alpha":s.alpha,"valid":s.valid,"dirty":s.dirty,"active":s.active,"disabled":s.disabled
            }).to_string());
        })?);
        Ok(())
    }
}
#[component(hierarchy:root {title trigger preview status popup},prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    title: Text,
    #[child]
    trigger: PopoverTrigger<Button>,
    #[child]
    preview: Rect,
    #[child]
    status: Rect,
    #[child]
    popup: Popover,
    #[default(ColorPickerState::new(Color {r:24,g:96,b:192,a:128}))]
    state: ColorPickerState,
    #[default(StateCell::new(Color {r:24,g:96,b:192,a:128}))]
    drawing: StateCell<Color>,
    #[default(StateCell::new(false))]
    replace_next_preview: StateCell<bool>,
    #[default(State::new("{}".to_owned()))]
    packet: State<String>,
    #[default(State::new("{}".to_owned()))]
    status_value: State<String>,
}
impl Scene {
    fn prepare(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let mut packet: Value =
            serde_json::from_str(&self.packet.get_ref()).map_err(anyhow::Error::new)?;
        packet["committed"] = json!(bytes(self.state.value.get_val()));
        packet["drawing"] = json!(bytes(self.drawing.get_val()));
        packet["open"] = json!(self.state.active.get_val());
        self.status_value.set_if_changed(packet.to_string());
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode) = choice();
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
        theme.provide_text_style(ctx, self.root.id())?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background)
            .automation_id("page");
        self.root.interaction_handle().set_focus_target(true);
        self.title
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(20.))
            .text("RGBA color".to_owned());
        self.preview
            .position(absolute())
            .inset_left(px(440.))
            .inset_top(px(130.))
            .width(px(80.))
            .height(px(80.))
            .color(&self.drawing);
        let popup_state = PopoverState::default();
        self.state.active = popup_state.open.clone();
        let state = self.state.clone();
        let drawing = self.drawing.clone();
        let packet = self.packet.clone();
        let replace_next_preview = self.replace_next_preview.clone();
        self.popup.configure::<Panel, _>(
            ctx,
            &theme,
            &popup_state,
            PopoverProps::default(),
            PopoverEvents::default(),
            move |content, ctx, context| {
                content.inner.popup.width(px(338.)).automation_id("popup");
                content.body_mut().configure(
                    ctx,
                    &context.theme()?,
                    &state,
                    &drawing,
                    &packet,
                    &replace_next_preview,
                )
            },
        )?;
        self.trigger.configure(
            ctx,
            &theme,
            &self.popup.context(),
            PopoverTriggerProps::new(ButtonProps {
                label: "Edit color",
                variant: ButtonVariant::Outline,
                ..Default::default()
            }),
            PopoverActionEvents::default(),
        )?;
        self.trigger
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(64.))
            .automation_id("trigger");
        self.status
            .width(px(1.))
            .height(px(1.))
            .position(absolute())
            .semantic_value(&self.status_value)
            .automation_id("status");
        let source = self.state.value.clone();
        let reset = Command::new("color.reset", "Reset exact RGBA bytes", move |_| {
            source.set(Color::WHITE);
            Ok(())
        });
        let source = self.state.value.clone();
        let replace = Command::new("color.source", "External source publication", move |_| {
            source.set(Color {
                r: 1,
                g: 35,
                b: 171,
                a: 128,
            });
            Ok(())
        });
        let disabled = self.state.disabled.clone();
        let toggle = Command::new("color.disable", "Toggle picker disability", move |_| {
            disabled.set(!disabled.get_val());
            Ok(())
        });
        let active = self.state.active.clone();
        let close = Command::new("color.close", "Close host popup", move |_| {
            active.set(false);
            Ok(())
        });
        let armed = self.replace_next_preview.clone();
        let arm = Command::new(
            "color.replace-next-preview",
            "Publish a source from the next native preview",
            move |_| {
                armed.set(true);
                Ok(())
            },
        );
        let owner = self.root.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            for command in [&reset, &replace, &toggle, &close, &arm] {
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
        title: "Native RGBA color picker".into(),
        width: 600,
        height: 520,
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
            AutomationScenario::new("rgba-color-picker")
                .step("Native RGBA editing", color_picker::capture::run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
