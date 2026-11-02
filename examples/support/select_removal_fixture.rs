//! Application-owned data and native part handles for removal/empty-list acceptance.
use super::fixture::Case;
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        build::{BuildContext, InteractionHandle, Widget},
        elements::{DynChildId, DynChildren, DynChildrenHandle},
        layout::StyleExt,
        prelude::*,
        var::{State, StateCell},
    },
    select::*,
    style::Style,
    theme::{Mode, Theme},
};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};
fn label(value: &str) -> String {
    match value {
        "a" => "Alpha",
        "b" => "Beta",
        "c" => "Gamma",
        "d" => "Delta",
        other => other,
    }
    .to_owned()
}
fn value(selection: &SelectSelection<String>) -> serde_json::Value {
    match selection {
        SelectSelection::Single(value) => serde_json::json!(value),
        SelectSelection::Multiple(values) => serde_json::json!(values),
    }
}
#[derive(Clone, Default)]
struct Rows {
    handle: Rc<RefCell<Option<DynChildrenHandle>>>,
    keys: Rc<RefCell<BTreeMap<String, DynChildId>>>,
    flags: Rc<RefCell<BTreeMap<String, InteractionHandle>>>,
}
impl Rows {
    fn handle(&self) -> anyhow::Result<DynChildrenHandle> {
        self.handle
            .borrow()
            .clone()
            .ok_or_else(|| anyhow::anyhow!("removal collection is not mounted"))
    }
    fn add(&self, theme: &Theme, owner: &SelectContext<String>, name: &str) -> anyhow::Result<()> {
        let (theme, owner, name) = (theme.clone(), owner.clone(), name.to_owned());
        let key = name.clone();
        let flags = self.flags.clone();
        let (id, _) = self
            .handle()?
            .push_with::<SelectItem<String>, _>(move |item, ctx| {
                let text = label(&name);
                item.configure(
                    ctx,
                    &theme,
                    &owner,
                    SelectItemProps::new(name.clone(), &text),
                )?;
                item.automation_id(format!("removal-{name}"));
                flags.borrow_mut().insert(name, item.interaction_handle());
                Ok(())
            })?;
        self.keys.borrow_mut().insert(key, id);
        Ok(())
    }
    fn remove(&self, name: &str) -> anyhow::Result<()> {
        let key = self.keys.borrow_mut().remove(name);
        self.flags.borrow_mut().remove(name);
        if let Some(key) = key {
            self.handle()?.remove(key)?;
        }
        Ok(())
    }
    fn clear(&self) -> anyhow::Result<()> {
        self.handle()?.clear()?;
        self.keys.borrow_mut().clear();
        self.flags.borrow_mut().clear();
        Ok(())
    }
}
impl Case {
    fn configure_removal(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        spec: &serde_json::Value,
        command_owner: gfx_ui::ids::ElementId,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .width(px(220.))
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(8.))
            .automation_id("removal-case");
        self.description
            .text("removal".to_owned())
            .font_size(12.)
            .line_height(16.);
        let initial = if spec["multiple"] == true {
            SelectSelection::Multiple(
                spec["initial"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap().to_owned())
                    .collect(),
            )
        } else {
            SelectSelection::Single(spec["initial"].as_str().map(str::to_owned))
        };
        let mut state = if spec["controlled"] == true {
            SelectState::controlled_with(State::new(initial.clone()), |v: &String| label(v))
        } else {
            match initial {
                SelectSelection::Single(v) => SelectState::single_with(v, |v: &String| label(v)),
                SelectSelection::Multiple(v) => {
                    SelectState::multiple_with(v, |v: &String| label(v))
                }
            }
        };
        let open = StateCell::new(false);
        state = state.with_controlled_open(open.clone());
        let events = Rc::new(RefCell::new(Vec::new()));
        let out = events.clone();
        let cancel = spec["cancel"] == true;
        let controlled = spec["controlled"] == true;
        let parent = state.clone();
        let opened = events.clone();
        self.select.configure(ctx,&state,SelectEvents {
            on_value_change:Some(Rc::new(move |next,event| {
                out.borrow_mut().push(serde_json::json!({"kind":"value","value":value(next),"reason":format!("{:?}",event.reason)}));
                if cancel && event.reason==SelectChangeReason::None { event.cancel(); }
                else if controlled && event.reason==SelectChangeReason::ItemPress { parent.value.set(next.clone()); }
                Ok(())
            })),
            on_open_change:Some(Rc::new(move |next,event| {
                opened.borrow_mut().push(serde_json::json!({"kind":"open","value":next,"reason":format!("{:?}",event.reason)}));
                open.set(next);Ok(())
            })),..Default::default()
        })?;
        let owner = self.select.context();
        self.trigger.configure(
            ctx,
            theme,
            &owner,
            SelectTriggerProps {
                accessible_name: Some("removal"),
                ..Default::default()
            },
        )?;
        self.trigger
            .width(px(220.))
            .automation_id("removal-trigger");
        self.trigger
            .content_mut()
            .configure(ctx, &owner, "Choose")?;
        let rows = Rows::default();
        let mut commands = Vec::new();
        let output = State::new(String::new());
        self.root.semantic_value(&output);
        let observed = state.clone();
        let observed_rows = rows.clone();
        commands.push(gfx_ui::Command::new("removal.read","Read native removal state",move |_| {
            let tabs: BTreeMap<_,_>=observed_rows.flags.borrow().iter().map(|(name,handle)|(format!("removal-{name}"),if handle.is_tab_stop(){0}else{-1})).collect();
            output.set_if_changed(serde_json::json!({"value":value(&observed.value.get_ref()),"open":observed.open.get_val(),"events":*events.borrow(),"tabs":tabs}).to_string());
            Ok(())
        }));
        for operation in [
            "open",
            "disabled",
            "readonly",
            "remove-b",
            "remove-a",
            "clear",
            "refill",
            "restore-b",
            "swap",
        ] {
            let rows = rows.clone();
            let state = state.clone();
            let palette = theme.clone();
            let owner = owner.clone();
            commands.push(gfx_ui::Command::new(
                format!("removal.{operation}"),
                operation,
                move |_| {
                    match operation {
                        "open" => state.open.set_if_changed(true),
                        "disabled" => state.disabled.set_if_changed(true),
                        "readonly" => state.read_only.set_if_changed(true),
                        "remove-b" => rows.remove("b")?,
                        "remove-a" => rows.remove("a")?,
                        "clear" => rows.clear()?,
                        "refill" => {
                            rows.clear()?;
                            for name in ["c", "d"] {
                                rows.add(&palette, &owner, name)?;
                            }
                        }
                        "restore-b" => rows.add(&palette, &owner, "b")?,
                        "swap" => {
                            let keys = rows.keys.borrow();
                            rows.handle()?.move_child(keys["c"], 0)?;
                            rows.handle()?.move_child(keys["b"], 1)?;
                        }
                        _ => unreachable!(),
                    };
                    Ok(())
                },
            ));
        }
        let root_commands = commands.clone();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            for command in &root_commands {
                ctx.register_command(command_owner, command)?;
            }
            Ok(())
        });
        let mounted = rows.clone();
        let empty = spec["empty"] == true;
        let palette = theme.clone();
        self.select.set_content::<DynChildren, _>(
            ctx,
            theme,
            SelectContentProps {
                align_item_with_trigger: std::env::var("SHADCN_SELECT_ALIGN").as_deref()
                    != Ok("false"),
                ..Default::default()
            },
            move |content, ctx, owner| {
                content.popup_mut().automation_id("removal-popup");
                for command in &commands {
                    content.popup_mut().register_command(ctx, command)?;
                }
                mounted.handle.replace(Some(content.body_mut().handle()));
                if !empty {
                    for name in ["a", "b", "c"] {
                        mounted
                            .add(&palette, owner, name)
                            .map_err(gfx_ui::errors::AppError::from)?;
                    }
                }
                Ok(())
            },
        )?;
        Ok(())
    }
}
pub fn populate(root: &mut DynChildren, style: Style) -> gfx_ui::errors::Result<()> {
    root.surface_mut().color(gfx_ui::Color::WHITE);
    root.width(px(1040.))
        .height(px(360.))
        .pad_left(px(24.))
        .pad_top(px(24.))
        .flex_direction(flex_column())
        .align_items(align_start());
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/select-removal-cases.json"
    ))
    .unwrap();
    let name = std::env::var("SHADCN_SELECT_REMOVAL").unwrap();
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
    let command_owner = root.id();
    root.handle()
        .push_with::<Case, _>(move |case, ctx| {
            theme.provide_text_style(ctx, case.id())?;
            case.configure_removal(ctx, &theme, &spec, command_owner)
        })
        .map_err(anyhow::Error::from)?;
    Ok(())
}
