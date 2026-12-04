use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    combobox::*,
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::{State, StateCell},
    },
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc};
#[component(hierarchy:root {empty list})]
pub struct Body {
    #[child]
    pub root: Rect,
    #[child]
    pub empty: ComboboxEmpty,
    #[child]
    pub list: ComboboxList,
    #[default(None)]
    collection: Option<ComboboxCollection>,
}
#[component(hierarchy:root {owner input outside disable readonly})]
pub struct Case {
    #[child]
    pub root: Rect,
    #[child]
    pub owner: Combobox,
    #[child]
    pub input: ComboboxInput,
    #[child]
    pub outside: Button,
    #[child]
    pub disable: Button,
    #[child]
    pub readonly: Button,
    #[default(State::new(String::new()))]
    readout: State<String>,
}
impl Case {
    pub fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> anyhow::Result<()> {
        // Final-state captures use reduced motion; a focused input otherwise has a perpetual caret cycle.
        theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .color(theme.tokens.get_val().background)
            .automation_id("combobox-case")
            .semantic_value(&self.readout);
        ctx.provide_text_style(
            self.id(),
            theme.tokens.map_state(|t| gfx_ui::text::TextStyle {
                family: Some(gfx_ui_shadcn::theme::FONT_FAMILY),
                font_size: Some(14.),
                line_height: Some(20.0.into()),
                color: Some(gfx_ui::Brush::Solid(t.foreground)),
                ..Default::default()
            }),
        )?;
        let kind = super::kind();
        let state = ComboboxState::new((kind == "selected").then(|| "Apple".to_owned()));
        let state = if kind == "grid" {
            state.grid.set(true);
            state.input_value.set("ab".into());
            state.with_filter(|_, _| true)
        } else {
            state
        };
        let events = Rc::new(RefCell::new(Vec::<serde_json::Value>::new()));
        let v = events.clone();
        let q = events.clone();
        let o = events.clone();
        self.owner.configure(
            ctx,
            &state,
            ComboboxEvents {
                on_value_change: Some(Rc::new(move |e| {
                    v.borrow_mut().push(serde_json::json!([
                        "value",
                        match e.value {
                            ComboboxSelection::Single(value) => serde_json::json!(value),
                            ComboboxSelection::Multiple(values) => serde_json::json!(values),
                        },
                        format!("{:?}", e.reason)
                    ]));
                    Ok(())
                })),
                on_input_value_change: Some(Rc::new(move |e| {
                    q.borrow_mut().push(serde_json::json!([
                        "input",
                        e.value,
                        format!("{:?}", e.reason)
                    ]));
                    Ok(())
                })),
                on_open_change: Some(Rc::new(move |e| {
                    o.borrow_mut().push(serde_json::json!([
                        "open",
                        e.value,
                        format!("{:?}", e.reason)
                    ]));
                    Ok(())
                })),
                ..Default::default()
            },
            Some(&State::new(
                ["Apple", "Banana", "Blueberry", "Café", "Äpfel", "東京都"]
                    .map(str::to_owned)
                    .to_vec(),
            )),
            Some("en-US"),
        )?;
        let context = self.owner.context();
        self.input.configure(
            ctx,
            theme,
            &context,
            ComboboxInputProps {
                accessible_name: "Fruit",
                placeholder: "Choose fruit",
                show_clear: true,
                ..Default::default()
            },
        )?;
        self.input.width(px(280.));
        self.input.editor_mut().automation_id("input");
        self.input.clear_button_mut().automation_id("clear");
        let t = theme.clone();
        self.owner.set_content::<Body, _>(
            ctx,
            theme,
            ComboboxContentProps::default(),
            move |content, ctx, c| {
                content.popup_mut().automation_id("content");
                let body = content.body_mut();
                body.empty.configure(ctx, &t, c, "No fruit found.")?;
                body.empty.automation_id("empty");
                body.list.configure(ctx, &t, c)?;
                body.list.automation_id("list");
                let c = c.clone();
                let t = t.clone();
                body.collection = Some(ComboboxCollection::mount::<ComboboxItem>(
                    ctx,
                    body.list.body_mut(),
                    &c.clone(),
                    move |item, ctx, data| {
                        let value = data.value.get_ref().clone();
                        item.configure_collection_item(
                            ctx,
                            &t,
                            &c,
                            data,
                            Some(&StateCell::new(value == "Banana")),
                        )?;
                        item.automation_id(format!("item-{value}"));
                        Ok(())
                    },
                )?);
                Ok(())
            },
        )?;
        self.outside.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Outside",
                variant: ButtonVariant::Ghost,
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.outside
            .position(absolute())
            .inset_left(px(600.))
            .inset_top(px(300.))
            .automation_id("outside");
        let disabled = state.disabled.clone();
        self.disable.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Disable",
                variant: ButtonVariant::Ghost,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                disabled.set(!disabled.get_val());
                Ok(())
            }),
        )?;
        self.disable
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(550.))
            .automation_id("disable");
        let readonly = state.read_only.clone();
        self.readonly.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Read only",
                variant: ButtonVariant::Ghost,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                readonly.set(!readonly.get_val());
                Ok(())
            }),
        )?;
        self.readonly
            .position(absolute())
            .inset_left(px(120.))
            .inset_top(px(550.))
            .automation_id("readonly");
        for button in [&mut self.outside, &mut self.disable, &mut self.readonly] {
            button.height(px(20.));
            button.surface.pad(px(0.));
            button.label.weight(gfx_ui::text::TextWeight::NORMAL);
        }
        let readout = self.readout.clone();
        let c = context.clone();
        let command = gfx_ui::Command::new("combobox.read", "Read Combobox", move |_| {
            let state = c.state()?;
            readout.set(serde_json::json!({"value":match &*state.value.get_ref(){ComboboxSelection::Single(value)=>serde_json::json!(value),ComboboxSelection::Multiple(values)=>serde_json::json!(values)},"input":state.input_value.get_ref().clone(),"open":state.open.get_val(),"active":c.active_item()?,"events":events.borrow().clone(),"disabled":state.disabled.get_val(),"readOnly":state.read_only.get_val()}).to_string());
            Ok(())
        });
        let id = self.id();
        self.root.on_mounted(ctx, move |event| {
            event.build_context()?.register_command(id, &command)?;
            Ok(())
        });
        Ok(())
    }
}
