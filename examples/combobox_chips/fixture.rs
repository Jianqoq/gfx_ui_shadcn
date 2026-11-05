use gfx_ui_shadcn::{
    combobox::*,
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        lib::taffy::Dimension,
        macros::component,
        prelude::*,
        var::{State, StateCell},
    },
    input::InputProps,
    theme::Theme,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
#[component(hierarchy:root {list})]
pub struct Body {
    #[child]
    pub root: Rect,
    #[child]
    pub list: ComboboxList,
    #[default(None)]
    collection: Option<ComboboxCollection>,
}
#[component(hierarchy:root {owner field})]
pub struct Case {
    #[child]
    pub root: Rect,
    #[child]
    pub owner: Combobox,
    #[child]
    pub field: DirectionProvider<ComboboxChips>,
    #[default(None)]
    collection: Option<ComboboxCollection>,
}
fn reason(reason: ComboboxChangeReason) -> &'static str {
    match reason {
        ComboboxChangeReason::None => "none",
        ComboboxChangeReason::ChipRemove => "chip-remove-press",
        ComboboxChangeReason::InputChange => "input-change",
        ComboboxChangeReason::InputPress => "input-press",
        ComboboxChangeReason::Keyboard => "list-navigation",
        ComboboxChangeReason::FocusOut => "focus-out",
        ComboboxChangeReason::EscapeKey => "escape-key",
        _ => "other",
    }
}
impl Case {
    pub fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> anyhow::Result<()> {
        theme
            .motion
            .set(gfx_ui::animation::VisualTransition::Instant);
        self.root
            .flex_direction(flex_column())
            .align_items(align_start())
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .color(theme.tokens.get_val().background)
            .automation_id("case");
        ctx.provide_text_style(
            self.id(),
            gfx_ui::text::TextStyle {
                family: Some(gfx_ui_shadcn::theme::FONT_FAMILY),
                font_size: Some(14.),
                line_height: Some(20.),
                color: Some(gfx_ui::Brush::Solid(theme.tokens.get_val().foreground)),
                ..Default::default()
            },
        )?;
        self.field.configure(
            ctx,
            Some(&StateCell::new(if super::direction() == "rtl" {
                Direction::Rtl
            } else {
                Direction::Ltr
            })),
        )?;
        let state = ComboboxState::multiple_values(vec!["Apple".into(), "Blueberry".into()]);
        let events = Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
        let veto = Rc::new(Cell::new(false));
        let value_events = events.clone();
        let input_events = events.clone();
        let open_events = events.clone();
        let reject = veto.clone();
        self.owner.configure(
            ctx,
            &state,
            ComboboxEvents {
                on_value_change: Some(Rc::new(move |e| {
                    value_events.borrow_mut().push(serde_json::json!([
                        "value",
                        e.value.values(),
                        reason(e.reason)
                    ]));
                    if reject.get() {
                        e.cancel();
                    }
                    Ok(())
                })),
                on_input_value_change: Some(Rc::new(move |e| {
                    input_events.borrow_mut().push(serde_json::json!([
                        "input",
                        e.value,
                        reason(e.reason)
                    ]));
                    Ok(())
                })),
                on_open_change: Some(Rc::new(move |e| {
                    open_events.borrow_mut().push(serde_json::json!([
                        "open",
                        e.value,
                        reason(e.reason)
                    ]));
                    Ok(())
                })),
                ..Default::default()
            },
            Some(&State::new(vec![
                "Apple".into(),
                "Blueberry".into(),
                "Café".into(),
            ])),
            Some("en-US"),
        )?;
        let c = self.owner.context();
        let chips = self.field.root.as_mut();
        chips.configure(ctx, theme, &c)?;
        let width = StateCell::new(Dimension::length(280.));
        chips.width(&width).automation_id("chips");
        let anchor = use_combobox_anchor();
        anchor.bind(ctx, chips)?;
        let input_id = Rc::new(Cell::new(None));
        let target = input_id.clone();
        let t = theme.clone();
        let root = c.clone();
        chips
            .body_mut()
            .handle()
            .push_with::<ComboboxChipsInput, _>(move |input, ctx| {
                input.configure(
                    ctx,
                    &t,
                    &root,
                    InputProps {
                        accessible_name: "Fruit",
                        placeholder: "Choose fruit",
                    },
                )?;
                input.automation_id("input");
                target.set(Some(input.id()));
                Ok(())
            })?;
        let t = theme.clone();
        let container = chips.context();
        self.collection = Some(ComboboxValue::render::<_, ComboboxChip>(
            ctx,
            chips.body_mut(),
            &c,
            move |chip, ctx, item| {
                let value = item.value.get_ref().clone();
                chip.configure_collection_item(ctx, &t, &container, item, Default::default())?;
                chip.automation_id(format!("chip-{value}"));
                chip.remove_button_mut()
                    .automation_id(format!("remove-{value}"));
                Ok(())
            },
        )?);
        let t = theme.clone();
        self.owner.set_content::<Body, _>(
            ctx,
            theme,
            ComboboxContentProps {
                anchor: Some(anchor),
                ..Default::default()
            },
            move |content, ctx, c| {
                content.popup_mut().automation_id("content");
                let body = content.body_mut();
                body.list.configure(ctx, &t, c)?;
                let root = c.clone();
                let t = t.clone();
                body.collection = Some(ComboboxCollection::mount::<ComboboxItem>(
                    ctx,
                    body.list.body_mut(),
                    c,
                    move |row, ctx, item| {
                        let value = item.value.get_ref().clone();
                        row.configure_collection_item(ctx, &t, &root, item, None)?;
                        row.automation_id(format!("item-{value}"));
                        Ok(())
                    },
                )?);
                Ok(())
            },
        )?;
        let mut commands = Vec::new();
        for name in [
            "reset", "veto", "readonly", "disabled", "narrow", "focus", "read",
        ] {
            let state = state.clone();
            let width = width.clone();
            let events = events.clone();
            let veto = veto.clone();
            let input = input_id.clone();
            let output = self.root.semantics_handle();
            commands.push(gfx_ui::Command::new(format!("chips.{name}"),name,move|e|{match name {
    "reset"=>{state.value.set(ComboboxSelection::Multiple(vec!["Apple".into(),"Blueberry".into()]));state.input_value.set(String::new());state.open.set(false);state.disabled.set(false);state.read_only.set(false);veto.set(false);width.set(Dimension::length(280.));events.borrow_mut().clear();},
    "veto"=>veto.set(true),"readonly"=>state.read_only.set(true),"disabled"=>state.disabled.set(true),"narrow"=>width.set(Dimension::length(140.)),
    "focus"=>{if let Some(id)=input.get(){e.request_focus(id);}},
    "read"=>output.set_value(serde_json::json!({"value":state.value.get_ref().values(),"query":*state.input_value.get_ref(),"open":state.open.get_val(),"disabled":state.disabled.get_val(),"readOnly":state.read_only.get_val(),"veto":veto.get(),"width":if width.get_val()==Dimension::length(140.){140}else{280},"events":*events.borrow()}).to_string()),_=>unreachable!()
   };Ok(())}));
        }
        let id = self.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            for command in &commands {
                ctx.register_command(id, command)?;
            }
            Ok(())
        });
        Ok(())
    }
}
