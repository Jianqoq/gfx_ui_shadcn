//! Ordinary composition: controls explicitly join a native Form, including its default button.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    form::{FieldProps, Form, FormEvents, FormProps},
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{DynChildren, Rect},
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::{State, StateCell},
    },
    input::{Input, InputEvents, InputProps, InputState},
    radio_group::*,
    select::*,
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::json;
use std::{cell::RefCell, rc::Rc};
#[component(hierarchy:root {form {note select trigger group submit reset}})]
struct Case {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    note: Input,
    #[child]
    select: Select<String>,
    #[child]
    trigger: SelectTrigger<String, SelectValue>,
    #[child]
    group: RadioGroup,
    #[child]
    submit: Button,
    #[child]
    reset: Button,
}
impl Case {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        variant: &str,
        command_owner: gfx_ui::ids::ElementId,
    ) -> gfx_ui::errors::Result<()> {
        self.root.width(px(280.)).automation_id("mixed-state");
        self.form
            .root
            .width(pct(100.))
            .flex_direction(flex_column())
            .gap(px(16.));
        let note = InputState::new("");
        note.required.set(true);
        self.note.configure(
            ctx,
            theme,
            &note,
            InputProps {
                accessible_name: "Note",
                ..Default::default()
            },
            InputEvents::default(),
        )?;
        self.note.automation_id("mixed-note");
        let fruit = SelectState::single_with(None, |v: &String| {
            if v == "banana" {
                "Banana".into()
            } else {
                "Apple".into()
            }
        });
        fruit.required.set(true);
        self.select
            .configure(ctx, &fruit, SelectEvents::default())?;
        let selection = self.select.context();
        self.trigger.configure(
            ctx,
            theme,
            &selection,
            SelectTriggerProps {
                accessible_name: Some("Fruit"),
                ..Default::default()
            },
        )?;
        self.trigger.width(px(280.)).automation_id("mixed-fruit");
        self.trigger
            .content_mut()
            .configure(ctx, &selection, "Fruit")?;
        let palette = theme.clone();
        self.select.set_content::<DynChildren, _>(
            ctx,
            theme,
            SelectContentProps::default(),
            move |content, _ctx, owner| {
                content
                    .body_mut()
                    .width(pct(100.))
                    .flex_direction(flex_column());
                for (value, label) in [("apple", "Apple"), ("banana", "Banana")] {
                    let (theme, owner) = (palette.clone(), owner.clone());
                    content
                        .body_mut()
                        .handle()
                        .push_with::<SelectItem<String>, _>(move |item, ctx| {
                            item.configure(
                                ctx,
                                &theme,
                                &owner,
                                SelectItemProps::new(value.into(), label),
                            )?;
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            },
        )?;
        let account = RadioGroupState::controlled(State::new(None));
        account.required.set(true);
        self.group.configure(
            ctx,
            theme,
            &account,
            RadioGroupProps {
                accessible_name: Some("Account"),
                ..Default::default()
            },
            RadioGroupEvents::default(),
        )?;
        self.group.automation_id("mixed-account");
        for (value, label) in [("cash", "Cash"), ("margin", "Margin")] {
            let (theme, owner) = (theme.clone(), self.group.context());
            self.group
                .handle()
                .push_with::<RadioGroupItem, _>(move |item, ctx| {
                    item.configure(
                        ctx,
                        &theme,
                        &RadioGroupItemState::default(),
                        RadioGroupItemProps {
                            group: Some(&owner),
                            accessible_name: Some(label),
                            ..RadioGroupItemProps::new(value.into())
                        },
                    )?;
                    item.automation_id(format!("mixed-{value}"));
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
        }
        let owner = self.form.context();
        owner.bind(ctx, self.note.as_ref(), FieldProps { name: Some("note") })?;
        owner.bind(
            ctx,
            self.select.as_ref(),
            FieldProps {
                name: Some("fruit"),
            },
        )?;
        owner.bind(
            ctx,
            self.group.as_ref(),
            FieldProps {
                name: Some("account"),
            },
        )?;
        let events = Rc::new(RefCell::new(Vec::new()));
        let submits = events.clone();
        let resets = events.clone();
        let cancel = variant == "cancel-reset";
        self.form.configure(
            ctx,
            FormProps {
                no_validate: variant == "no-validate",
                default_submitter: (variant != "no-default").then(|| self.submit.id()),
            },
            FormEvents {
                on_submit: Some(Rc::new(move |data, event| {
                    submits
                        .borrow_mut()
                        .push(json!({"kind":"submit","entries":data.entries}));
                    event.cancel();
                    Ok(())
                })),
                on_reset: Some(Rc::new(move |event| {
                    resets.borrow_mut().push(json!({"kind":"reset"}));
                    if cancel {
                        event.cancel();
                    }
                    Ok(())
                })),
            },
        )?;
        let submit_owner = owner.clone();
        let submit_action = variant != "no-default";
        self.submit.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Submit",
                disabled: Some(&StateCell::new(variant == "disabled-default")),
                ..Default::default()
            },
            ButtonEvents::new(move |event| {
                if submit_action {
                    submit_owner.submit(event)?;
                }
                Ok(())
            }),
        )?;
        self.submit.automation_id("mixed-submit");
        let reset_owner = owner.clone();
        self.reset.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Reset",
                ..Default::default()
            },
            ButtonEvents::new(move |event| {
                reset_owner.reset(event)?;
                Ok(())
            }),
        )?;
        self.reset.automation_id("mixed-reset");
        let output = State::new(String::new());
        self.root.semantic_value(&output);
        let mut commands = Vec::new();
        let (read_owner, observed_fruit, observed_account) =
            (owner.clone(), fruit.clone(), account.clone());
        commands.push(gfx_ui::Command::new("mixed.read","Read native form",move|event|{
            let ctx=event.build_context()?;
            let fruit=match &*observed_fruit.value.get_ref(){SelectSelection::Single(v)=>v.clone(),_=>unreachable!()};
            output.set(json!({"entries":read_owner.data(&ctx)?.entries,"valid":read_owner.check_validity(&ctx)?,"meta":{"fruit":fruit,"account":observed_account.value.get_ref().clone(),"events":events.borrow().clone()}}).to_string());Ok(())
        }));
        let submit_owner = owner.clone();
        commands.push(gfx_ui::Command::new(
            "mixed.submit",
            "Request form submission",
            move |event| {
                submit_owner.submit(event)?;
                Ok(())
            },
        ));
        commands.push(gfx_ui::Command::new(
            "mixed.reset",
            "Request form reset",
            move |event| {
                owner.reset(event)?;
                Ok(())
            },
        ));
        let fruit_value = fruit.value.clone();
        commands.push(gfx_ui::Command::new(
            "mixed.fruit",
            "Publish fruit",
            move |_| {
                fruit_value.set(SelectSelection::Single(Some("banana".into())));
                Ok(())
            },
        ));
        commands.push(gfx_ui::Command::new(
            "mixed.values",
            "Publish controlled values",
            move |_| {
                fruit
                    .value
                    .set(SelectSelection::Single(Some("banana".into())));
                account.value.set(Some("cash".into()));
                Ok(())
            },
        ));
        let root = command_owner;
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            for command in &commands {
                ctx.register_command(root, command)?;
            }
            Ok(())
        });
        Ok(())
    }
}
pub fn populate(
    root: &mut DynChildren,
    style: Style,
    command_owner: gfx_ui::ids::ElementId,
) -> gfx_ui::errors::Result<()> {
    root.width(px(760.))
        .height(px(640.))
        .pad_left(px(24.))
        .pad_top(px(24.))
        .flex_direction(flex_column())
        .align_items(align_start());
    let theme = Theme::new(Mode::Light, style);
    theme
        .motion
        .set(gfx_ui::animation::VisualTransition::Instant);
    let variant = std::env::var("SHADCN_FORM").unwrap_or_else(|_| "basic".into());
    root.handle()
        .push_with::<Case, _>(move |case, ctx| case.configure(ctx, &theme, &variant, command_owner))
        .map_err(anyhow::Error::from)?;
    Ok(())
}
