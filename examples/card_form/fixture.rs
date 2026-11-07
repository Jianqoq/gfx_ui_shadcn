//! A real composed Card: controls keep their own state across presentation changes.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    card::{
        Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardProps,
        CardSectionProps, CardSize, CardTitle,
    },
    checkable::{CheckableEvents, CheckableState},
    checkbox::{Checkbox, CheckboxProps},
    gfx_ui::{
        Brush,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::{AutomationValue, SemanticValue},
        var::{Derived, DerivedCell, StateCell},
    },
    input::{Input, InputEvents, InputProps},
    label::{Label, LabelProps},
    style::Style,
    switch::{Switch, SwitchProps},
    text_field::TextFieldState,
    theme::{Mode, Theme},
};
#[derive(Clone, Default)]
struct FormState {
    name: TextFieldState,
    private: CheckableState,
    notifications: CheckableState,
    saves: StateCell<u32>,
    size: StateCell<CardSize>,
}
#[component(hierarchy:root {controls {mode size} card {header {title {heading} description {copy} action {reset}} content {form {name_row {name_label name} private_row {private private_label} notifications_row {notifications notifications_label}}} footer {status save}}})]
pub struct Scene {
    #[child]
    pub root: Rect,
    #[child]
    controls: Rect,
    #[child]
    mode: Button,
    #[child]
    size: Button,
    #[child]
    card: Card,
    #[child]
    header: CardHeader,
    #[child]
    title: CardTitle,
    #[child]
    heading: Text,
    #[child]
    description: CardDescription,
    #[child]
    copy: Text,
    #[child]
    action: CardAction,
    #[child]
    reset: Button,
    #[child]
    content: CardContent,
    #[child]
    form: Rect,
    #[child]
    name_row: Rect,
    #[child]
    name_label: Label,
    #[child]
    name: Input,
    #[child]
    private_row: Rect,
    #[child]
    private: Checkbox,
    #[child]
    private_label: Label,
    #[child]
    notifications_row: Rect,
    #[child]
    notifications: Switch,
    #[child]
    notifications_label: Label,
    #[child]
    footer: CardFooter,
    #[child]
    status: Text,
    #[child]
    save: Button,
    #[default(FormState::default())]
    state: FormState,
    #[default(None)]
    disabled: Option<DerivedCell<bool>>,
}
impl Scene {
    pub fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> anyhow::Result<()> {
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .gap(px(16.))
            .flex_direction(flex_column());
        let tokens = theme.tokens.clone();
        self.root
            .color(Derived::computed_eq([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().background)
            }));
        theme.provide_text_style(ctx, self.root.id())?;
        self.controls.flex_direction(flex_row()).gap(px(8.));
        for (button, id, label) in [
            (&mut self.mode, "mode", "Theme"),
            (&mut self.size, "size", "Size"),
        ] {
            let selected = theme.clone();
            let size = self.state.size.clone();
            button.configure(
                ctx,
                theme,
                ButtonProps {
                    label,
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    ..Default::default()
                },
                ButtonEvents::new(move |_| {
                    if id == "mode" {
                        selected.set_mode(if selected.tokens.get_val().mode == Mode::Light {
                            Mode::Dark
                        } else {
                            Mode::Light
                        });
                    } else {
                        size.set(if size.get_val() == CardSize::Default {
                            CardSize::Sm
                        } else {
                            CardSize::Default
                        });
                    }
                    Ok(())
                }),
            )?;
            button.automation_id(id);
        }
        self.card.configure(
            ctx,
            theme,
            CardProps {
                size_source: Some(&self.state.size),
                ..Default::default()
            },
        )?;
        self.header
            .configure(ctx, theme, CardSectionProps::default())?;
        self.title.configure(ctx, theme)?;
        self.description.configure(ctx, theme)?;
        self.action.configure(ctx, theme)?;
        self.content.configure(ctx, theme)?;
        self.footer
            .configure(ctx, theme, CardSectionProps { border: true })?;
        self.footer
            .justify_content(justify_space_between())
            .gap(px(16.));
        self.heading.text("Project preferences".to_owned());
        self.copy
            .text("Choose how this project is shared.".to_owned());
        self.form.flex_direction(flex_column()).gap(px(16.));
        self.name_row.flex_direction(flex_column()).gap(px(8.));
        for row in [&mut self.private_row, &mut self.notifications_row] {
            row.flex_direction(flex_row())
                .align_items(align_center())
                .gap(px(8.));
        }
        self.name.configure(
            ctx,
            theme,
            &self.state.name,
            InputProps {
                placeholder: "Project name",
                ..Default::default()
            },
            InputEvents::default(),
        )?;
        self.private.configure(
            ctx,
            theme,
            &self.state.private,
            CheckboxProps::default(),
            CheckableEvents::default(),
        )?;
        self.notifications.configure(
            ctx,
            theme,
            &self.state.notifications,
            SwitchProps::default(),
            CheckableEvents::default(),
        )?;
        for (label, text, target) in [
            (&mut self.name_label, "Project name", self.name.id()),
            (
                &mut self.private_label,
                "Keep project private",
                self.private.id(),
            ),
            (
                &mut self.notifications_label,
                "Email notifications",
                self.notifications.id(),
            ),
        ] {
            label.configure(
                ctx,
                theme,
                LabelProps {
                    text,
                    target: Some(target),
                    ..Default::default()
                },
            )?;
        }
        self.name_label
            .link()
            .connect_text_input(ctx, self.name.as_mut())?;
        self.private_label
            .link()
            .connect(ctx, self.private.as_mut())?;
        self.notifications_label
            .link()
            .connect(ctx, self.notifications.as_mut())?;
        let name = self.state.name.value.clone();
        self.disabled = Some(DerivedCell::computed_eq([name.dependency()], move || {
            name.get_ref().trim().is_empty()
        }));
        let saves = self.state.saves.clone();
        self.save.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Save changes",
                disabled: self.disabled.as_ref().map(DerivedCell::as_state),
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                saves.set(saves.get_val() + 1);
                Ok(())
            }),
        )?;
        let reset = self.state.clone();
        self.reset.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Reset",
                size: ButtonSize::Xs,
                variant: ButtonVariant::Ghost,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                reset.name.value.set(String::new());
                reset.private.checked.set(false);
                reset.notifications.checked.set(false);
                reset.saves.set(0);
                Ok(())
            }),
        )?;
        let saves = self.state.saves.clone();
        self.status
            .text(Derived::computed_eq([saves.dependency()], move || {
                format!("{} saves", saves.get_val())
            }));
        for (widget, id) in [
            (&mut self.card.root, "card"),
            (&mut self.header.root, "header"),
            (&mut self.title.root, "title"),
            (&mut self.description.root, "description"),
            (&mut self.action.root, "action"),
            (&mut self.content.root, "content"),
            (&mut self.footer.root, "footer"),
        ] {
            widget.automation_id(id);
        }
        self.name.automation_id("name");
        self.name_label.automation_id("name-label");
        self.private.automation_id("private");
        self.private_label.automation_id("private-label");
        self.notifications.automation_id("notifications");
        self.notifications_label
            .automation_id("notifications-label");
        self.save.automation_id("save");
        self.reset.automation_id("reset");
        let data = self.state.clone();
        let theme = theme.clone();
        self.root.automation_id("data").semantic_value(SemanticValue::computed(move||AutomationValue::Text(
            serde_json::json!({"name":data.name.value.get_ref().as_str(),"private":data.private.checked.get_val(),
                "notifications":data.notifications.checked.get_val(),"saves":data.saves.get_val(),
                "size":if data.size.get_val()==CardSize::Sm{"sm"}else{"default"},
                "style":if theme.style.get_val()==Style::Nova{"nova"}else{"vega"},
                "mode":if theme.tokens.get_val().mode==Mode::Light{"light"}else{"dark"}}).to_string()
        )));
        Ok(())
    }
}
