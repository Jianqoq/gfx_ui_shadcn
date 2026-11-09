use gfx_ui_shadcn::{
    accordion::*,
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        self,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        lib::taffy::Display,
        macros::component,
        prelude::*,
        text::{TextStyle, TextWeight},
        var::{State, StateCell},
    },
    input::{Input, InputEvents, InputProps, InputState},
    style::Style,
    theme::{Mode, Theme},
};
pub fn profile() -> (Style, Mode) {
    (
        if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        },
        if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        },
    )
}
#[component(hierarchy:root {caption editor})]
struct Body {
    #[child]
    root: Rect,
    #[child]
    caption: Text,
    #[child]
    editor: Input,
}
#[component(hierarchy:root {trigger panel})]
struct Parts {
    #[child]
    root: Rect,
    #[child]
    trigger: AccordionTrigger,
    #[child]
    panel: AccordionContent,
}
#[component(hierarchy:root {heading controls {padding skin keep} accordion {entry} status},initialize:initialize,prepare:prepare)]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    controls: Rect,
    #[child]
    padding: Button,
    #[child]
    skin: Button,
    #[child]
    keep: Button,
    #[child]
    accordion: Accordion,
    #[child]
    entry: AccordionItem<Parts>,
    #[child]
    status: Text,
    #[default(Theme::default())]
    theme: Theme,
    #[default(AccordionState::new(vec!["entry".into()]))]
    state: AccordionState,
    #[default(StateCell::new(gfx_ui::lib::taffy::LengthPercentage::length(12.)))]
    inset: StateCell<gfx_ui::lib::taffy::LengthPercentage>,
    #[default(State::new(String::new()))]
    status_text: State<String>,
    #[default(StateCell::new(0u32))]
    raw_keys: StateCell<u32>,
}
impl Scene {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let (style, mode) = profile();
        let theme = Theme::new(mode, style);
        // Official generated Button/Input modules are selected once by the profile URL.
        // The live stage authors Trigger class overrides; it does not replace those modules.
        let control_theme = Theme::new(mode, style);
        self.theme = theme.clone();
        theme.provide_text_style(ctx, self.root.id())?;
        ctx.provide_text_style(
            self.root.id(),
            TextStyle {
                font_size: Some(14.),
                line_height: Some(20.0.into()),
                ..Default::default()
            },
        )?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .flex_direction(flex_column())
            .gap(px(16.))
            .color(theme.tokens.get_val().background);
        self.heading
            .text("Accordion part styles".to_owned())
            .font_size(16.)
            .line_height(24.)
            .weight(TextWeight::MEDIUM);
        self.controls.gap(px(8.)).automation_id("controls");
        let inset = self.inset.clone();
        self.padding.configure(
            ctx,
            &control_theme,
            ButtonProps {
                label: "Padding",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                inset.set(gfx_ui::lib::taffy::LengthPercentage::length(
                    if inset.get_val() == gfx_ui::lib::taffy::LengthPercentage::length(12.) {
                        28.
                    } else {
                        12.
                    },
                ));
                Ok(())
            }),
        )?;
        self.padding.automation_id("padding");
        let skin = theme.style.clone();
        self.skin.configure(
            ctx,
            &control_theme,
            ButtonProps {
                label: "Style",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                skin.set(if skin.get_val() == Style::Nova {
                    Style::Vega
                } else {
                    Style::Nova
                });
                Ok(())
            }),
        )?;
        self.skin.automation_id("skin");
        let keep = self.state.keep_mounted.clone();
        self.keep.configure(
            ctx,
            &control_theme,
            ButtonProps {
                label: "Keep body",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                keep.set(!keep.get_val());
                Ok(())
            }),
        )?;
        self.keep.automation_id("keep");
        self.accordion
            .configure(ctx, &self.state, AccordionEvents::default())?;
        self.accordion
            .width(px(500.))
            .gap(px(8.))
            .automation_id("accordion");
        self.entry.configure(
            ctx,
            &theme,
            &self.accordion.context(),
            AccordionItemProps {
                value: Some("entry"),
                ..Default::default()
            },
            AccordionItemEvents::default(),
        )?;
        self.entry
            .pad_left(px(12.))
            .pad_right(px(12.))
            .automation_id("item");
        self.entry.content.root.display(Display::Block);
        self.entry.content.trigger.configure(
            ctx,
            &theme,
            &self.entry.context(),
            AccordionTriggerProps {
                label: "Custom content container",
                ..Default::default()
            },
        )?;
        self.entry
            .content
            .trigger
            .pad_left(px(10.))
            .pad_right(px(10.));
        self.entry
            .content
            .trigger
            .button_mut()
            .automation_id("trigger");
        if let Ok(mode) = std::env::var("SHADCN_FOCUS_EDGE") {
            let destination = self.skin.id();
            let handle = self.entry.content.trigger.button_mut().interaction_handle();
            self.entry
                .content
                .trigger
                .button_mut()
                .on_focused(ctx, move |ctx| {
                    if ctx.event.focus_visible
                        && ctx.event.origin
                            == gfx_ui::interaction::component_event::FocusOrigin::KeyboardInput
                    {
                        match mode.as_str() {
                            "redirect" => {
                                ctx.request_focus_with_visibility(destination, false);
                            }
                            "disable" => handle.set_enabled(false),
                            _ => {}
                        }
                    }
                    Ok(())
                });
            let raw = self.raw_keys.clone();
            self.entry
                .content
                .trigger
                .button_mut()
                .on_keyboard_input(ctx, move |ctx, _| {
                    if ctx.event.state == gfx_ui::input::ElementState::Pressed
                        && ctx.event.logical_key
                            == gfx_ui::input::Key::Named(gfx_ui::input::NamedKey::Space)
                    {
                        raw.set(raw.get_val() + 1);
                    }
                    Ok(())
                });
        }
        self.entry
            .content
            .panel
            .width(px(400.))
            .automation_id("panel");
        let inset = self.inset.clone();
        let body_theme = control_theme.clone();
        self.entry.content.panel.configure_with_inner::<Body, _>(
            ctx,
            &theme,
            &self.entry.context(),
            AccordionContentProps::default(),
            move |inner, body, ctx| {
                inner
                    .pad_left(&inset)
                    .pad_right(&inset)
                    .pad_top(px(6.))
                    .pad_bottom(px(4.))
                    .border_radius(gfx_ui::props::BorderRadius::all(4.))
                    .color(body_theme.tokens.get_val().muted)
                    .automation_id("inner");
                body.root
                    .width(pct(100.))
                    .flex_direction(flex_column())
                    .gap(px(8.))
                    .automation_id("body");
                body.caption
                    .text("Inner styles remain independent.".to_owned())
                    .width(pct(100.))
                    .height(px(20.))
                    .automation_id("caption");
                body.editor.configure(
                    ctx,
                    &body_theme,
                    &InputState::new("Fresh value"),
                    InputProps::default(),
                    InputEvents::default(),
                )?;
                body.editor.automation_id("editor");
                Ok(())
            },
        )?;
        self.status
            .text(&self.status_text)
            .semantic_value(&self.status_text)
            .height(px(20.))
            .color(theme.tokens.get_val().muted_foreground)
            .automation_id("status");
        Ok(())
    }
    fn prepare(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let suffix = if std::env::var_os("SHADCN_FOCUS_EDGE").is_some() {
            format!(" · Raw {}", self.raw_keys.get_val())
        } else {
            String::new()
        };
        self.status_text.set_if_changed(format!(
            "{} · {} · Keep {}{}",
            if self.inset.get_val() == gfx_ui::lib::taffy::LengthPercentage::length(12.) {
                "Compact"
            } else {
                "Roomy"
            },
            if self.theme.style.get_val() == Style::Nova {
                "Nova"
            } else {
                "Vega"
            },
            if self.state.keep_mounted.get_val() {
                "on"
            } else {
                "off"
            },
            suffix
        ));
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
}
