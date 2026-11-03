//! Native app composition for the official Select accessibility acceptance sequences.
use gfx_ui_shadcn::{
    field::FieldContext,
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{DynChildren, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::SemanticRole,
        var::{State, StateCell},
    },
    label::{Label, LabelProps},
    select::*,
    style::Style,
    theme::{Mode, Theme},
};
#[component(hierarchy:root {label select trigger description error})]
struct Case {
    #[child]
    root: DynChildren,
    #[child]
    label: Label,
    #[child]
    select: Select<String>,
    #[child]
    trigger: SelectTrigger<String, SelectValue>,
    #[child]
    description: Text,
    #[child]
    error: Text,
}
#[component(hierarchy:root {group {label items}})]
struct Menu {
    #[child]
    root: DynChildren,
    #[child]
    group: SelectGroup,
    #[child]
    label: SelectLabel,
    #[child]
    items: DynChildren,
}
fn label(value: &str) -> String {
    match value {
        "apple" => "Apple",
        "banana" => "Banana",
        "cherry" => "Cherry",
        value => value,
    }
    .to_owned()
}
fn value(selection: &SelectSelection<String>) -> serde_json::Value {
    match selection {
        SelectSelection::Single(value) => serde_json::json!(value),
        SelectSelection::Multiple(values) => serde_json::json!(values),
    }
}
impl Case {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        spec: &serde_json::Value,
        command_owner: gfx_ui::ids::ElementId,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(8.))
            .automation_id("ax-case");
        let mut state = if spec["multiple"] == true {
            SelectState::multiple_with(
                spec["value"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap().to_owned())
                    .collect(),
                |value: &String| label(value),
            )
        } else {
            SelectState::single_with(
                spec["value"].as_str().map(str::to_owned),
                |value: &String| label(value),
            )
        };
        let field = FieldContext::default();
        if spec["field"] == true {
            state = state.with_field(&field);
        }
        state = state.with_controlled_open(StateCell::new(false));
        state.disabled.set(spec["disabled"] == true);
        state.read_only.set(spec["readOnly"] == true);
        state.required.set(spec["required"] == true);
        state.invalid.set(spec["invalid"] == true);
        let opened = state.open.clone();
        self.select.configure(
            ctx,
            &state,
            SelectEvents {
                on_open_change: Some(std::rc::Rc::new(move |next, _| {
                    opened.set(next);
                    Ok(())
                })),
                ..Default::default()
            },
        )?;
        let owner = self.select.context();
        self.trigger
            .configure(ctx, theme, &owner, SelectTriggerProps::default())?;
        self.trigger.width(px(220.)).automation_id("ax-trigger");
        self.trigger
            .content_mut()
            .configure(ctx, &owner, "Choose fruit")?;
        self.label.configure(
            ctx,
            theme,
            LabelProps {
                text: "Fruit",
                target: Some(self.trigger.id()),
                ..Default::default()
            },
        )?;
        self.label.automation_id("ax-label");
        self.label.link().connect(ctx, self.trigger.as_mut())?;
        let description = StateCell::new(true);
        let error = StateCell::new(spec["invalid"] == true);
        self.description
            .text("Choose a fruit.".to_owned())
            .font_size(14.)
            .line_height(20.)
            .color(theme.tokens.get_val().foreground)
            .automation_id("ax-description")
            .semantic_role(SemanticRole::Label)
            .accessible_name("Choose a fruit.")
            .visible(&description);
        self.error
            .text("A fruit is required.".to_owned())
            .font_size(14.)
            .line_height(20.)
            .color(theme.tokens.get_val().destructive)
            .automation_id("ax-error")
            .semantic_role(SemanticRole::Label)
            .accessible_name("A fruit is required.")
            .visible(&error);
        self.trigger.semantic_described_by([self.description.id()]);
        let semantics = self.trigger.semantics_handle();
        if spec["invalid"] == true {
            semantics.set_error_message(self.error.id());
        }
        let trigger = self.trigger.id();
        let output = State::new(String::new());
        self.root.semantic_value(&output);
        let observed = state.clone();
        let mut commands = vec![gfx_ui::Command::new(
            "ax.read",
            "Read native accessibility state",
            move |_| {
                output.set(serde_json::json!({"open":observed.open.get_val(),"value":value(&observed.value.get_ref())}).to_string());
                Ok(())
            },
        )];
        let initial_multiple = spec["multiple"] == true;
        for op in [
            "open",
            "close",
            "activate",
            "mode",
            "detach",
            "field-update",
        ] {
            let state = state.clone();
            let semantics = semantics.clone();
            let (description, error) = (description.clone(), error.clone());
            let field = field.clone();
            commands.push(gfx_ui::Command::new(format!("ax.{op}"), op, move |event| {
                match op {
                    "open" => state.open.set(true),
                    "close" => state.open.set(false),
                    "activate" => {
                        event.request_activation(trigger);
                    }
                    "mode" => state.value.set(if initial_multiple {
                        SelectSelection::Single(Some("banana".into()))
                    } else {
                        SelectSelection::Multiple(vec!["banana".into()])
                    }),
                    "detach" => {
                        description.set(false);
                        error.set(false);
                        semantics.clear_described_by();
                        semantics.clear_error_message();
                    }
                    "field-update" => {
                        field.disabled.set(true);
                        field.invalid.set(true);
                    }
                    _ => unreachable!(),
                };
                Ok(())
            }));
        }
        let mounted = commands.clone();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            for command in &mounted {
                ctx.register_command(command_owner, command)?;
            }
            Ok(())
        });
        let palette = theme.clone();
        self.select.set_content::<Menu, _>(
            ctx,
            theme,
            SelectContentProps {
                align_item_with_trigger: false,
                ..Default::default()
            },
            move |content, ctx, owner| {
                content.popup_mut().automation_id("ax-popup");
                for command in &commands {
                    content.popup_mut().register_command(ctx, command)?;
                }
                let menu = content.body_mut();
                menu.root.width(pct(100.)).flex_direction(flex_column());
                menu.group
                    .width(pct(100.))
                    .flex_shrink(0.)
                    .automation_id("ax-group");
                menu.label
                    .configure(ctx, &palette, &menu.group.context(), "Fruits")?;
                menu.label.automation_id("ax-group-label");
                menu.items.width(pct(100.)).flex_direction(flex_column());
                for name in ["apple", "banana", "cherry"] {
                    let (theme, owner) = (palette.clone(), owner.clone());
                    menu.items
                        .handle()
                        .push_with::<SelectItem<String>, _>(move |item, ctx| {
                            item.configure(
                                ctx,
                                &theme,
                                &owner,
                                SelectItemProps::new(name.to_owned(), &label(name)),
                            )?;
                            item.automation_id(format!("ax-{name}"));
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            },
        )?;
        Ok(())
    }
}
pub fn populate(root: &mut DynChildren, style: Style) -> gfx_ui::errors::Result<()> {
    root.width(px(1040.))
        .height(px(480.))
        .pad_left(px(24.))
        .pad_top(px(24.))
        .flex_direction(flex_column())
        .align_items(align_start());
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/select-accessibility-cases.json"
    ))
    .unwrap();
    let name = std::env::var("SHADCN_SELECT_ACCESSIBILITY").unwrap();
    let spec = cases
        .as_array()
        .unwrap()
        .iter()
        .find(|spec| spec["name"] == name)
        .unwrap()
        .clone();
    let theme = Theme::new(Mode::Light, style);
    theme
        .motion
        .set(gfx_ui::animation::VisualTransition::Instant);
    root.surface_mut().color(theme.tokens.get_val().background);
    let command_owner = root.id();
    root.handle()
        .push_with::<Case, _>(move |case, ctx| {
            theme.provide_text_style(ctx, case.id())?;
            case.configure(ctx, &theme, &spec, command_owner)
        })
        .map_err(anyhow::Error::from)?;
    Ok(())
}
