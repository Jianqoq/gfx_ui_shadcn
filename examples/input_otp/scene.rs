use gfx_ui_shadcn::{
    form::{FieldProps, Form, FormEvents},
    gfx_ui::{
        Command,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        ids::ElementId,
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::SemanticRole,
        var::State,
    },
    input_otp::*,
    text_field::TextFieldEvents,
    theme::{FONT_FAMILY, Theme},
};
use serde_json::json;
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

type Boxes = Rc<RefCell<BTreeMap<String, ElementId>>>;

#[component(hierarchy:root {form {otp outside {label}}})]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    otp: InputOTP,
    #[child]
    outside: Rect,
    #[child]
    label: Text,
}

impl Scene {
    pub fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> anyhow::Result<()> {
        let tokens = theme.tokens.get_val();
        let readout = State::new(String::new());
        self.root
            .color(tokens.background)
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .flex_direction(flex_column())
            .automation_id("fixture")
            .semantic_value(&readout);
        self.form
            .flex_direction(flex_column())
            .align_items(align_flex_start())
            .gap(px(20.0));
        self.outside
            .width(px(70.0))
            .height(px(20.0))
            .semantic_role(SemanticRole::Button)
            .automation_id("outside")
            .accessible_name("Outside");
        self.outside.interaction_handle().set_focus_target(true);
        self.outside.on_activated(ctx, |_| Ok(()));
        self.label
            .text("Outside".to_owned())
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .color(tokens.foreground);

        let state = InputOTPState::default();
        state.required.set(true);
        let formatter = State::<Option<InputOTPPasteTransformer>>::new(None);
        let completions = Rc::new(RefCell::new(Vec::new()));
        let changes = Rc::new(RefCell::new(Vec::new()));
        let submissions = Rc::new(RefCell::new(Vec::new()));
        let on_change = changes.clone();
        let on_complete = completions.clone();
        self.otp.configure(
            ctx,
            theme,
            &state,
            InputOTPProps {
                max_length: 6,
                accessible_name: "Verification code",
                placeholder: "Six-digit code",
                pattern: Some(Rc::new(|text| {
                    text.bytes().all(|byte| byte.is_ascii_digit())
                })),
                paste_transformer: formatter.clone(),
            },
            InputOTPEvents {
                edit: TextFieldEvents::new(move |change| {
                    on_change.borrow_mut().push(change.value.to_owned());
                    Ok(())
                }),
                on_complete: Some(Rc::new(move |value| {
                    on_complete.borrow_mut().push(value.to_owned())
                })),
            },
        )?;
        self.otp.automation_id("otp");
        let submit = submissions.clone();
        self.form.configure(
            ctx,
            Default::default(),
            FormEvents {
                on_submit: Some(Rc::new(move |data, _| {
                    submit
                        .borrow_mut()
                        .push(data.get("otp").unwrap_or("").to_owned());
                    Ok(())
                })),
                ..Default::default()
            },
        )?;
        let form = self.form.context();
        form.bind(ctx, self.otp.as_ref(), FieldProps { name: Some("otp") })?;

        let context = self.otp.context();
        let bounds = Boxes::default();
        bounds
            .borrow_mut()
            .insert("container".into(), self.otp.id());
        let children = self.otp.content.handle();
        for (group_number, start) in [0, 3].into_iter().enumerate() {
            if group_number == 1 {
                let boxes = bounds.clone();
                let theme = theme.clone();
                children.push_with::<InputOTPSeparator, _>(move |separator, ctx| {
                    separator.configure(ctx, &theme)?;
                    boxes
                        .borrow_mut()
                        .insert("separator".into(), separator.id());
                    Ok(())
                })?;
            }
            let theme = theme.clone();
            let context = context.clone();
            let boxes = bounds.clone();
            let invalid = state.invalid.clone();
            children.push_with::<InputOTPGroup, _>(move |group, ctx| {
                group.configure(ctx, &theme)?;
                boxes
                    .borrow_mut()
                    .insert(format!("group-{group_number}"), group.id());
                for index in start..start + 3 {
                    let theme = theme.clone();
                    let context = context.clone();
                    let boxes = boxes.clone();
                    let invalid = if group_number == 0 {
                        invalid.clone()
                    } else {
                        Default::default()
                    };
                    group
                        .root
                        .handle()
                        .push_with::<InputOTPSlot, _>(move |slot, ctx| {
                            slot.configure(
                                ctx,
                                &theme,
                                &context,
                                InputOTPSlotProps {
                                    index,
                                    invalid: invalid.clone(),
                                },
                            )?;
                            boxes
                                .borrow_mut()
                                .insert(format!("slot-{index}"), slot.id());
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            })?;
        }

        for (name, flag) in [
            ("otp.invalid", state.invalid.clone()),
            ("otp.read-only", state.read_only.clone()),
            ("otp.disabled", state.disabled.clone()),
        ] {
            self.root.register_command(
                ctx,
                &Command::new(name, name, move |_| {
                    flag.set(true);
                    Ok(())
                }),
            )?;
        }
        for (name, value) in [("otp.short", "70"), ("otp.full", "701234")] {
            let target = state.value.clone();
            self.root.register_command(
                ctx,
                &Command::new(name, name, move |_| {
                    target.set(value.to_owned());
                    Ok(())
                }),
            )?;
        }
        self.root.register_command(
            ctx,
            &Command::new("otp.transform", "Install paste formatter", move |_| {
                formatter.set(Some(Rc::new(|text| text.replace('-', ""))));
                Ok(())
            }),
        )?;
        self.root.register_command(
            ctx,
            &Command::new("otp.read", "Read OTP fixture", move |event| {
                let mut boxes = BTreeMap::new();
                for (name, id) in bounds.borrow().iter() {
                    if let Some((x, y)) = event.global_pos(*id) {
                        let (width, height) = event.size(*id)?;
                        boxes.insert(
                            name.clone(),
                            json!({ "x": x, "y": y, "width": width, "height": height }),
                        );
                    }
                }
                let selection = context.selection().map(|selection| {
                    json!([
                        selection.start,
                        selection.end,
                        if selection.backward {
                            "backward"
                        } else {
                            "forward"
                        }
                    ])
                });
                let slots: Vec<_> = (0..6).map(|index| context.slot(index).unwrap()).collect();
                let active: Vec<_> = slots
                    .iter()
                    .enumerate()
                    .filter_map(|(index, slot)| slot.active.then_some(index))
                    .collect();
                let caret = slots.iter().position(|slot| slot.fake_caret);
                let chars: Vec<_> = slots
                    .iter()
                    .map(|slot| {
                        slot.character
                            .map_or_else(String::new, |unit| String::from_utf16_lossy(&[unit]))
                    })
                    .collect();
                let ctx = event.build_context()?;
                let value = json!({
                    "value": &*state.value.get_ref(),
                    "selection": selection,
                    "slots": chars,
                    "active": active,
                    "caret": caret,
                    "changes": &*changes.borrow(),
                    "completions": &*completions.borrow(),
                    "submissions": &*submissions.borrow(),
                    "submitted": form.data(&ctx)?.get("otp"),
                    "valid": form.check_validity(&ctx)?,
                    "disabled": state.disabled.get_val(),
                    "readOnly": state.read_only.get_val(),
                    "boxes": boxes,
                });
                readout.set_if_changed(value.to_string());
                Ok(())
            }),
        )?;
        Ok(())
    }
}
