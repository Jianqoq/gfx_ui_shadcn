use gfx_ui_shadcn::{
    badge::{Badge, BadgeProps, BadgeVariant},
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        Command,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, TextSelectionDocument, TextSelectionStyle, TextUserSelect},
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::{State, StateCell},
    },
    input::{Input, InputEvents, InputProps, InputState},
    prose::{TextLink, TextLinkEvents, TextLinkProps},
    style::Style,
    theme::{Mode, Theme},
};
#[component(hierarchy:root {badges {first second button link} input},prepare:prepare)]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    badges: Rect,
    #[child]
    first: Badge,
    #[child]
    second: Badge,
    #[child]
    button: Button,
    #[child]
    link: TextLink,
    #[child]
    input: Input,
    #[default(Theme::default())]
    theme: Theme,
    #[default(StateCell::new(false))]
    first_atomic: StateCell<bool>,
    #[default(StateCell::new(false))]
    button_text: StateCell<bool>,
    #[default(StateCell::new(false))]
    placeholder: StateCell<bool>,
    #[default(None)]
    prepared_link: Option<bool>,
}
pub fn appearance() -> (String, String, Theme) {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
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
    (style, mode, theme)
}
impl Scene {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        ctx.provide_text_selection_style(
            self.first.id(),
            TextSelectionStyle {
                user_select: self.first_atomic.get_val().then_some(TextUserSelect::All),
                ..Default::default()
            },
        )?;
        ctx.provide_text_selection_style(
            self.button.id(),
            TextSelectionStyle {
                user_select: self.button_text.get_val().then_some(TextUserSelect::Text),
                ..Default::default()
            },
        )?;
        let placeholder = self.placeholder.get_val();
        if self.prepared_link != Some(placeholder) {
            self.link.configure(
                ctx,
                &self.theme,
                None,
                TextLinkProps {
                    label: "Link",
                    href: (!placeholder).then_some("#selection"),
                    ..Default::default()
                },
                if placeholder {
                    TextLinkEvents::default()
                } else {
                    TextLinkEvents::new(|_, _| Ok(()))
                },
            )?;
            self.prepared_link = Some(placeholder);
        }
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (_, _, theme) = appearance();
        self.theme = theme.clone();
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .gap(px(24.))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(theme.tokens.get_val().background)
            .automation_id("document");
        ctx.provide_text_style(
            self.root.id(),
            gfx_ui_shadcn::gfx_ui::text::TextStyle {
                family: Some(gfx_ui_shadcn::theme::FONT_FAMILY),
                font_size: Some(14.),
                line_height: Some(20.0.into()),
                color: Some(gfx_ui_shadcn::gfx_ui::Brush::Solid(
                    theme.tokens.get_val().foreground,
                )),
                ..Default::default()
            },
        )?;
        self.badges
            .flex_direction(flex_row())
            .gap(px(16.))
            .align_items(align_center());
        self.first.configure(
            &theme,
            BadgeProps {
                label: "Verified",
                ..Default::default()
            },
        )?;
        self.first.automation_id("first");
        self.first.label.automation_id("first-text");
        self.second.configure(
            &theme,
            BadgeProps {
                label: "Pending",
                variant: BadgeVariant::Secondary,
                ..Default::default()
            },
        )?;
        self.second.automation_id("second");
        self.second.label.automation_id("second-text");
        let text = State::new("Pending".to_owned());
        self.second.label.text(&text);
        ctx.register_command(
            self.id(),
            &Command::new("selection.rename", "Update second label", move |_| {
                text.set("Updated".to_owned());
                Ok(())
            }),
        )?;
        self.button.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Custom button",
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.button.automation_id("button");
        self.button.label.automation_id("button-text");
        self.link.automation_id("link");
        self.link.label.automation_id("link-text");
        self.input.configure(
            ctx,
            &theme,
            &InputState::new("Editor value"),
            InputProps {
                accessible_name: "Editor",
                ..Default::default()
            },
            InputEvents::default(),
        )?;
        self.input.width(px(260.)).automation_id("editor");
        // The real root owns registration, pointer input and native default commands.
        let document = TextSelectionDocument::new(ctx, self.root.as_ref())?.selection();
        ctx.register_command(
            self.id(),
            &Command::new("selection.clear", "Clear selection", move |_| {
                document.pointer_cancelled();
                document.clear();
                Ok(())
            }),
        )?;
        for (id, label, state, value) in [
            (
                "selection.first_all",
                "Select first Badge as a whole",
                self.first_atomic.clone(),
                true,
            ),
            (
                "selection.first_default",
                "Restore first Badge selection",
                self.first_atomic.clone(),
                false,
            ),
            (
                "selection.button_text",
                "Allow button text",
                self.button_text.clone(),
                true,
            ),
            (
                "selection.button_default",
                "Restore button default",
                self.button_text.clone(),
                false,
            ),
            (
                "selection.placeholder",
                "Remove link destination",
                self.placeholder.clone(),
                true,
            ),
        ] {
            ctx.register_command(
                self.id(),
                &Command::new(id, label, move |event| {
                    state.set_if_changed(value);
                    event.request_redraw();
                    Ok(())
                }),
            )?;
        }
        Ok(())
    }
}
