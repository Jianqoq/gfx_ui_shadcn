use super::family::{CodePart, Facts, Kind};
use crate::{
    button::{
        Button, ButtonEvents, ButtonProps, ButtonSize, ButtonStyle, ButtonVariant,
        ButtonVisualState, ControlColors,
    },
    theme::{Theme, Tokens, alpha},
};
use gfx_ui::{
    Brush,
    build::{BuildContext, FrameCallbackTrigger, Widget},
    elements::SvgDocument,
    macros::component,
    var::{Dependency, State, StateCell},
};
use std::time::Duration;

// Pinned Lucide Copy and Check, with currentColor resolved by Button.
const COPY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/></svg>"#;
const CHECK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#;
const COPIED_FOR: Duration = Duration::from_secs(2);

#[derive(Clone, Copy)]
pub struct CodeBlockCopyButtonProps<'a> {
    pub value: &'a State<String>,
    pub variant: ButtonVariant,
    pub size: ButtonSize,
    pub disabled: Option<&'a StateCell<bool>>,
    pub accessible_name: Option<&'a str>,
}
impl<'a> CodeBlockCopyButtonProps<'a> {
    pub fn new(value: &'a State<String>) -> Self {
        Self {
            value,
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconXs,
            disabled: None,
            accessible_name: None,
        }
    }
}

/// The inherited foreground and floating surface of buttons inside CodeBlockActions.
#[derive(Clone)]
pub struct CodeBlockActionStyle {
    facts: StateCell<Facts>,
    tokens: StateCell<Tokens>,
}
impl CodeBlockActionStyle {
    pub(super) fn new(facts: StateCell<Facts>, theme: &Theme) -> Self {
        Self {
            facts,
            tokens: theme.tokens.clone(),
        }
    }
}
impl ButtonStyle for CodeBlockActionStyle {
    fn color_dependencies(&self) -> Vec<Dependency> {
        vec![self.facts.dependency(), self.tokens.dependency()]
    }
    fn colors(&self, state: ButtonVisualState, mut base: ControlColors) -> ControlColors {
        let facts = self.facts.get_val();
        let tokens = self.tokens.get_val();
        if facts.floating {
            base.background = tokens.background;
        }
        if matches!(state.variant, ButtonVariant::Ghost | ButtonVariant::Outline)
            && (!state.hovered || state.disabled)
            && !state.expanded
        {
            base.foreground = match facts.section {
                Some(Kind::Footer) => tokens.muted_foreground,
                _ if facts.destructive() => tokens.destructive,
                Some(Kind::Header) => tokens.muted_foreground,
                _ => tokens.foreground,
            };
        }
        base
    }
}

#[component(hierarchy:button,initialize:initialize,prepare:prepare)]
pub struct CodeBlockCopyButton {
    #[child]
    pub button: Button,
    #[default(None)]
    part: Option<CodePart>,
    #[default(None)]
    timeout: Option<FrameCallbackTrigger>,
    #[default(StateCell::new(false))]
    copied: StateCell<bool>,
    #[default(None)]
    icons: Option<(SvgDocument, SvgDocument)>,
    #[default(None)]
    applied: Option<bool>,
}
impl CodeBlockCopyButton {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(CodePart::new(ctx, self.button.as_ref(), Kind::Copy)?);
        let copied = self.copied.clone();
        self.timeout = Some(ctx.frame_callback(self.id(), move || {
            copied.set_if_changed(false);
            Ok(())
        })?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)?;
        let copied = self.copied.get_val();
        if self.applied != Some(copied)
            && let Some((normal, success)) = &self.icons
        {
            self.button
                .leading
                .document(if copied { success } else { normal }.clone());
            self.applied = Some(copied);
        }
        Ok(())
    }

    pub fn copied(&self) -> bool {
        self.copied.get_val()
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: CodeBlockCopyButtonProps<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.part.validate(ctx)?;
        let color = theme.tokens.get_val().foreground;
        let assets = (
            SvgDocument::parse(COPY, color)?,
            SvgDocument::parse(CHECK, color)?,
        );
        let value = props.value.clone();
        let timeout = self.timeout.as_ref().unwrap().clone();
        let copied = self.copied.clone();
        self.button.configure_with_style(
            ctx,
            theme,
            ButtonProps {
                variant: props.variant,
                size: props.size,
                leading_icon: Some(COPY),
                disabled: props.disabled,
                accessible_name: Some(props.accessible_name.unwrap_or("Copy")),
                ..Default::default()
            },
            ButtonEvents::new(move |event| {
                if let Some(handler) = &events.on_activate {
                    handler(event)?;
                }
                if gfx_ui::clipboard::set_text(value.get_ref().as_str()).is_ok()
                    && !copied.get_val()
                    && timeout.request_after(COPIED_FOR)
                {
                    // Setting the same React state again keeps the original timeout.
                    copied.set_if_changed(true);
                }
                Ok(())
            }),
            CodeBlockActionStyle::new(part.facts(), theme),
        )?;
        let b = &part.part.bindings;
        b.clear();
        let copied = self.copied.clone();
        let attributes = part.attributes();
        part.data(
            ctx,
            b.value([copied.dependency()], move || {
                let attrs = attributes.clone();
                if copied.get_val() {
                    attrs.with("copied", "true")
                } else {
                    attrs
                }
            })
            .as_state(),
        )?;
        if props.accessible_name.is_none() {
            let copied = self.copied.clone();
            self.button.root.accessible_name(
                b.value([copied.dependency()], move || {
                    if copied.get_val() {
                        "Copied".to_owned()
                    } else {
                        "Copy".to_owned()
                    }
                })
                .as_state(),
            );
        }
        let redraw = self.button.root.get_base().get_redraw_signal();
        b.watch(&self.copied, move |_| redraw.set(true));
        let f = part.facts();
        let tokens = theme.tokens.clone();
        self.button.root.ring(
            &b.cell(
                [f.dependency()],
                move || if f.get_val().floating { 1. } else { 0. },
            ),
            b.value([tokens.dependency()], move || {
                Brush::Solid(alpha(tokens.get_val().foreground, 0.1))
            }),
        );
        self.icons = Some(assets);
        self.applied = None;
        Ok(())
    }
}
