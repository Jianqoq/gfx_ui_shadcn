use super::family::{CodePart, Facts, Kind};
use crate::{
    button::{
        Button, ButtonEvents, ButtonProps, ButtonSize, ButtonStyle, ButtonVariant,
        ButtonVisualState, ControlColors,
    },
    theme::{Theme, Tokens, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, FrameCallbackTrigger, Widget},
    elements::{Rect, SvgDocument},
    interaction::PointerEvents,
    layout::StyleExt,
    lib::taffy::Dimension,
    macros::component,
    prelude::{absolute, flex_row, px},
    semantics::SemanticRole,
    var::{Dependency, State, StateCell},
};
use std::time::Duration;

// Pinned Lucide Copy and Check, with currentColor resolved by Button.
const COPY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/></svg>"#;
const CHECK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#;
const COPIED_MESSAGE: &str = "Copied";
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

#[component(hierarchy:root {button announcement},initialize:initialize,prepare:prepare)]
pub struct CodeBlockCopyButton {
    #[child]
    root: Rect,
    #[child]
    pub button: Button,
    #[child]
    announcement: Rect,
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
        self.part = Some(CodePart::with_data_target(
            ctx,
            self.root.as_ref(),
            self.button.as_ref(),
            Kind::Copy,
        )?);
        self.root
            .flex_direction(flex_row())
            .width(Dimension::max_content())
            .height(Dimension::max_content())
            .flex_shrink(0.0);
        // The source returns a button and a visually hidden polite region. Keep a distinct
        // semantic sibling mounted through the full cycle without adding a layout item.
        self.announcement
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(px(1.0))
            .height(px(1.0))
            .color(Color::TRANSPARENT)
            .semantic_role(SemanticRole::Status);
        self.announcement.set_pointer_events(PointerEvents::None);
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
        let announcement = self.announcement.semantics_handle();
        b.watch(&self.copied, move |copied| {
            if copied {
                announcement.set_name(COPIED_MESSAGE);
            } else {
                // Remove the accessible label so expiry cannot enqueue another live event.
                announcement.clear_name();
            }
        });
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
                        COPIED_MESSAGE.to_owned()
                    } else {
                        "Copy".to_owned()
                    }
                })
                .as_state(),
            );
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_frames::idle;
    use gfx_ui::testing::with_build_context;

    #[test]
    fn copy_status_tracks_acknowledgement_even_with_an_authored_button_name() {
        with_build_context(|ctx| {
            let mut copy = CodeBlockCopyButton::build(ctx).unwrap();
            let value = State::new("cargo test".to_owned());
            let mut props = CodeBlockCopyButtonProps::new(&value);
            props.accessible_name = Some("Copy build command");
            copy.configure(ctx, &Theme::default(), props, ButtonEvents::default())
                .unwrap();
            copy.button.root.automation_id("copy-action");
            let mut status_id = None;
            for (copied, text) in [
                (false, None),
                (true, Some("Copied")),
                (true, Some("Copied")),
                (false, None),
            ] {
                copy.copied.set_if_changed(copied);
                let snapshot = idle(copy.as_mut(), ctx, (320., 200.)).unwrap();
                let button = snapshot
                    .unique_node_by_automation_id("copy-action")
                    .unwrap();
                assert_eq!(button.name.as_deref(), Some("Copy build command"));
                let status = snapshot
                    .nodes
                    .iter()
                    .find(|node| node.role == SemanticRole::Status)
                    .unwrap();
                assert_eq!(status.name.as_deref(), text);
                assert_eq!(*status_id.get_or_insert(status.id), status.id);
                assert_eq!(status.parent, button.parent);
            }
        });
    }
}
