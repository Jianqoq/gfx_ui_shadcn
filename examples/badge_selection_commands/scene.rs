use gfx_ui_shadcn::{
    badge::{Badge, BadgeProps, BadgeVariant},
    gfx_ui::{
        Command,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, TextSelectionGroup, TextSelectionMember},
        layout::StyleExt,
        macros::component,
        prelude::*,
    },
    input::{Input, InputEvents, InputProps, InputState},
    style::Style,
    theme::{Mode, Theme},
};
use std::cell::Cell;

#[component(hierarchy:root {badges {first second} input})]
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
    input: Input,
    #[default(TextSelectionGroup::default())]
    selection: TextSelectionGroup,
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
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (_, _, theme) = appearance();
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .gap(px(24.))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(theme.tokens.get_val().background)
            .automation_id("document");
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
        self.selection.replace_members(vec![
            TextSelectionMember::new(
                self.first.label.id(),
                self.first.label.selection_handle(),
                "",
            ),
            TextSelectionMember::new(
                self.second.label.id(),
                self.second.label.selection_handle(),
                "\n",
            ),
        ])?;
        let document = self.selection.clone();
        let prepared = Cell::new(false);
        ctx.on_layout_inputs_prepared(self.id(), move |_| {
            // Static text needs one initial reconciliation, not a source scan on animation frames.
            if !prepared.replace(true) {
                document.reconcile();
            }
            Ok(false)
        })?;
        let commands = self.selection.commands();
        ctx.register_fallback_command(self.id(), &commands.copy)?;
        ctx.register_fallback_command(self.id(), &commands.select_all)?;
        let document = self.selection.clone();
        ctx.register_command(
            self.id(),
            &Command::new("selection.clear", "Clear document selection", move |_| {
                document.pointer_cancelled();
                document.clear();
                Ok(())
            }),
        )?;
        crate::pointer::install(ctx, self.id(), &self.selection)?;
        Ok(())
    }
}
