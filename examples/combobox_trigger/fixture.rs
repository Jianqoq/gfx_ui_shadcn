use gfx_ui_shadcn::{
    combobox::*,
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        lib::taffy::{Dimension, Display},
        macros::component,
        prelude::*,
        props::{BorderRadius, BorderWidths},
        var::{State, StateCell},
    },
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc};
#[component(hierarchy:root {input list})]
pub struct Body {
    #[child]
    pub root: Rect,
    #[child]
    pub input: ComboboxInput,
    #[child]
    pub list: ComboboxList,
    #[default(None)]
    collection: Option<ComboboxCollection>,
}
#[component(hierarchy:root {owner column {input trigger} outside {outside_label}})]
pub struct Case {
    #[child]
    pub root: Rect,
    #[child]
    pub owner: Combobox,
    #[child]
    pub column: Rect,
    #[child]
    pub input: ComboboxInput,
    #[child]
    pub trigger: ComboboxTrigger,
    #[child]
    pub outside: Rect,
    #[child]
    pub outside_label: Text,
}
fn reason(reason: ComboboxChangeReason) -> &'static str {
    match reason {
        ComboboxChangeReason::None => "none",
        ComboboxChangeReason::TriggerPress => "trigger-press",
        ComboboxChangeReason::ItemPress => "item-press",
        ComboboxChangeReason::InputChange => "input-change",
        ComboboxChangeReason::InputClear => "input-clear",
        ComboboxChangeReason::InputPress => "input-press",
        ComboboxChangeReason::Keyboard => "list-navigation",
        ComboboxChangeReason::OutsidePress => "outside-press",
        ComboboxChangeReason::EscapeKey => "escape-key",
        ComboboxChangeReason::FocusOut => "focus-out",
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
        let width = StateCell::new(Dimension::length(280.));
        self.column
            .width(&width)
            .flex_direction(flex_column())
            .gap(px(8.));
        let state = ComboboxState::new(None::<String>);
        let events = Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
        let value_events = events.clone();
        let input_events = events.clone();
        let open_events = events.clone();
        self.owner.configure(
            ctx,
            &state,
            ComboboxEvents {
                on_value_change: Some(Rc::new(move |e| {
                    value_events.borrow_mut().push(serde_json::json!([
                        "value",
                        e.value.values().first(),
                        reason(e.reason)
                    ]));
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
                "Banana".into(),
                "Blueberry".into(),
            ])),
            Some("en-US"),
        )?;
        let c = self.owner.context();
        if super::kind() == "embedded" {
            self.input.configure(
                ctx,
                theme,
                &c,
                ComboboxInputProps {
                    accessible_name: "Fruit",
                    show_trigger: false,
                    ..Default::default()
                },
            )?;
            self.input.editor_mut().automation_id("input");
        } else {
            self.input.display(Display::None);
            self.input.semantics_handle().set_excluded(true);
        }
        let own_disabled = StateCell::new(false);
        self.trigger.configure_value(
            ctx,
            theme,
            &c,
            ComboboxTriggerProps {
                accessible_name: Some("Choose fruit"),
                disabled: Some(&own_disabled),
            },
            "Choose fruit",
        )?;
        self.trigger
            .width(pct(100.))
            .height(px(32.))
            .gap(px(8.))
            .pad_left(px(12.))
            .pad_right(px(12.))
            .justify_content(justify_space_between())
            .automation_id("trigger");
        self.trigger
            .root_mut()
            .border_widths(BorderWidths::all(1.))
            .border_color(theme.tokens.get_val().input)
            .border_radius(BorderRadius::all(
                (theme.tokens.get_val().radius - 2.).max(0.),
            ));
        let t = theme.clone();
        self.owner.set_content::<Body, _>(
            ctx,
            theme,
            Default::default(),
            move |content, ctx, c| {
                content.popup_mut().automation_id("content");
                let body = content.body_mut();
                if super::kind() == "popup" {
                    body.input.configure(
                        ctx,
                        &t,
                        c,
                        ComboboxInputProps {
                            accessible_name: "Fruit",
                            show_trigger: false,
                            ..Default::default()
                        },
                    )?;
                    body.input.editor_mut().automation_id("input");
                } else {
                    body.input.display(Display::None);
                    body.input.semantics_handle().set_excluded(true);
                }
                body.list.configure(ctx, &t, c)?;
                body.list.automation_id("list");
                let t = t.clone();
                let root = c.clone();
                body.collection = Some(ComboboxCollection::mount::<ComboboxItem>(
                    ctx,
                    body.list.body_mut(),
                    c,
                    move |row, ctx, item| {
                        let name = item.value.get_ref().clone();
                        row.configure_collection_item(
                            ctx,
                            &t,
                            &root,
                            item,
                            Some(&StateCell::new(name == "Banana")),
                        )?;
                        row.automation_id(format!("item-{name}"));
                        Ok(())
                    },
                )?);
                Ok(())
            },
        )?;
        // The Source fixture uses a plain reset HTML button, not a styled shadcn Button.
        self.outside
            .color(gfx_ui::Color::TRANSPARENT)
            .flex_direction(flex_row())
            .align_items(align_center())
            .height(px(20.))
            .semantic_role(gfx_ui::semantics::SemanticRole::Button)
            .accessible_name("Outside".to_owned());
        self.outside.interaction_handle().set_focus_target(true);
        self.outside.on_activated(ctx, |_| Ok(()));
        self.outside_label
            .text("Outside".to_owned())
            .exclude_from_semantics();
        self.outside_label
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        self.outside
            .position(absolute())
            .inset_left(px(600.))
            .inset_top(px(300.))
            .automation_id("outside");
        let target = self.trigger.id();
        let mut commands = Vec::new();
        for name in [
            "reset",
            "disabled",
            "readonly",
            "own-disabled",
            "resize",
            "focus",
            "read",
        ] {
            let state = state.clone();
            let events = events.clone();
            let disabled = own_disabled.clone();
            let width = width.clone();
            let output = self.root.semantics_handle();
            commands.push(gfx_ui::Command::new(format!("trigger.{name}"),name,move|e|{match name {
    "reset"=>{state.value.set(ComboboxSelection::Single(None));state.input_value.set(String::new());state.open.set(false);state.disabled.set(false);state.read_only.set(false);disabled.set(false);width.set(Dimension::length(280.));events.borrow_mut().clear();},
    "disabled"=>state.disabled.set(true),"readonly"=>state.read_only.set(true),"own-disabled"=>disabled.set(true),"resize"=>width.set(Dimension::length(360.)),"focus"=>{e.request_focus(target);},
    "read"=>output.set_value(serde_json::json!({"value":state.value.get_ref().values().first(),"query":*state.input_value.get_ref(),"open":state.open.get_val(),"disabled":state.disabled.get_val(),"readOnly":state.read_only.get_val(),"ownDisabled":disabled.get_val(),"width":if width.get_val()==Dimension::length(360.){360}else{280},"events":*events.borrow()}).to_string()),_=>unreachable!()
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
