//! Native typed control composition for the official hidden-input/FormData comparisons.
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::DynChildren,
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::State,
    },
    select::*,
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::{Value, json};
#[derive(Clone, PartialEq)]
pub struct Object {
    pub id: String,
    pub title: String,
}
#[component(hierarchy:root {select trigger})]
pub struct Case<T: Clone + PartialEq + 'static> {
    #[child]
    pub root: DynChildren,
    #[child]
    pub select: Select<T>,
    #[child]
    pub trigger: SelectTrigger<T, SelectValue>,
}
fn title(value: &str, empty: bool) -> String {
    if empty {
        String::new()
    } else if value.is_empty() {
        "Empty choice".into()
    } else {
        let first = value.chars().next().unwrap();
        format!(
            "{}{} display",
            first.to_uppercase(),
            &value[first.len_utf8()..]
        )
    }
}
pub fn string_state(spec: &Value) -> SelectState<String> {
    let empty = spec["emptyLabel"] == true;
    let mut state = if spec["multiple"] == true {
        SelectState::multiple_with(
            spec["value"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_owned())
                .collect(),
            move |v: &String| title(v, empty),
        )
    } else {
        SelectState::single_with(
            spec["value"].as_str().map(str::to_owned),
            move |v: &String| title(v, empty),
        )
    };
    if spec["customWire"] == true {
        state = state.with_submission(|v| format!("wire:{v}"));
    }
    state
}
pub fn object_state(spec: &Value) -> SelectState<Object> {
    SelectState::with_serializers(
        SelectSelection::Single(Some(Object {
            id: spec["value"]["id"].as_str().unwrap().into(),
            title: spec["value"]["title"].as_str().unwrap().into(),
        })),
        |v| v.title.clone(),
        |v| v.id.clone(),
    )
}
pub fn flags<T: Clone + PartialEq + 'static>(state: &SelectState<T>, spec: &Value) {
    state.disabled.set(spec["disabled"] == true);
    state.read_only.set(spec["readOnly"] == true);
    state.required.set(spec["required"] == true);
}
pub fn snapshot(value: &SelectFormSnapshot) -> Value {
    json!({"entries":value.entries,"will_validate":value.will_validate,"value_missing":value.value_missing,"valid":value.valid})
}
impl<T: Clone + PartialEq + 'static> Case<T> {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &SelectState<T>,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .width(px(220.))
            .flex_direction(flex_column())
            .automation_id("form-case");
        self.select.configure(ctx, state, SelectEvents::default())?;
        let owner = self.select.context();
        self.trigger.configure(
            ctx,
            theme,
            &owner,
            SelectTriggerProps {
                accessible_name: Some("Fruit"),
                ..Default::default()
            },
        )?;
        self.trigger.width(px(220.)).automation_id("form-trigger");
        self.trigger
            .content_mut()
            .configure(ctx, &owner, "Choose fruit")?;
        Ok(())
    }
    fn commands(
        &mut self,
        ctx: &mut BuildContext,
        state: &SelectState<T>,
        spec: &Value,
        next: SelectSelection<T>,
        root: gfx_ui::ids::ElementId,
    ) -> gfx_ui::errors::Result<()> {
        let owner = self.select.context();
        let output = State::new(String::new());
        self.root.semantic_value(&output);
        let name = spec["fieldName"].as_str().unwrap_or("fruit").to_owned();
        let read = gfx_ui::Command::new(
            "form.read",
            "Read actual native Select submission",
            move |_| {
                output.set(snapshot(&owner.form_snapshot(Some(&name))?).to_string());
                Ok(())
            },
        );
        let state = state.clone();
        let change = gfx_ui::Command::new(
            "form.change",
            "Publish the app-owned next value",
            move |_| {
                state.value.set(next.clone());
                Ok(())
            },
        );
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            ctx.register_command(root, &read)?;
            ctx.register_command(root, &change)?;
            Ok(())
        });
        Ok(())
    }
}
pub fn populate(root: &mut DynChildren, style: Style) -> gfx_ui::errors::Result<()> {
    root.width(px(760.))
        .height(px(360.))
        .pad_left(px(24.))
        .pad_top(px(24.))
        .flex_direction(flex_column())
        .align_items(align_start());
    let cases: Value =
        serde_json::from_str(include_str!("../../tests/fixtures/select-form-cases.json")).unwrap();
    let name = std::env::var("SHADCN_SELECT_FORM").unwrap();
    let spec = cases
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == name)
        .unwrap()
        .clone();
    let theme = Theme::new(Mode::Light, style);
    theme
        .motion
        .set(gfx_ui::animation::VisualTransition::Instant);
    root.surface_mut().color(theme.tokens.get_val().background);
    let command_owner = root.id();
    if spec["object"] == true {
        root.handle()
            .push_with::<Case<Object>, _>(move |case, ctx| {
                theme.provide_text_style(ctx, case.id())?;
                let state = object_state(&spec);
                flags(&state, &spec);
                case.configure(ctx, &theme, &state)?;
                case.commands(
                    ctx,
                    &state,
                    &spec,
                    SelectSelection::Single(Some(Object {
                        id: "beta".into(),
                        title: "Object beta".into(),
                    })),
                    command_owner,
                )
            })
            .map_err(anyhow::Error::from)?;
    } else {
        root.handle()
            .push_with::<Case<String>, _>(move |case, ctx| {
                theme.provide_text_style(ctx, case.id())?;
                let state = string_state(&spec);
                flags(&state, &spec);
                case.configure(ctx, &theme, &state)?;
                let next = if spec["multiple"] == true {
                    SelectSelection::Multiple(vec!["banana".into(), "apple".into()])
                } else {
                    SelectSelection::Single(Some("banana".into()))
                };
                case.commands(ctx, &state, &spec, next, command_owner)
            })
            .map_err(anyhow::Error::from)?;
    }
    Ok(())
}
