//! Grouped submit and reset buttons use the same real form behavior as standalone buttons.
use gfx_ui_shadcn::{
    button::{ButtonEvents, ButtonFormProps, ButtonType},
    form::{FieldProps, Form, FormEvents, FormProps},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        var::State,
    },
    input::{InputEvents, InputProps, InputState},
    input_group::{
        InputGroup, InputGroupAddon, InputGroupAddonProps, InputGroupAlign, InputGroupButton,
        InputGroupButtonProps, InputGroupInput,
    },
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};
use std::{cell::Cell, rc::Rc};

#[component(hierarchy:root {group {input addon {plain submit reset}} status})]
struct Fixture {
    #[child]
    root: Form,
    #[child]
    group: InputGroup,
    #[child]
    input: InputGroupInput,
    #[child]
    addon: InputGroupAddon,
    #[child]
    plain: InputGroupButton,
    #[child]
    submit: InputGroupButton,
    #[child]
    reset: InputGroupButton,
    #[child]
    status: Rect,
}

impl WidgetInit for Fixture {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let theme = Theme::default();
        theme.provide_text_style(ctx, self.id())?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .flex_direction(flex_column());
        self.group.configure(ctx, &theme)?;
        self.addon.configure(
            ctx,
            &theme,
            InputGroupAddonProps {
                align: InputGroupAlign::InlineEnd,
                ..Default::default()
            },
            Default::default(),
        )?;
        let input = InputState::default();
        input.required.set(true);
        self.input.configure(
            ctx,
            &theme,
            &input,
            InputProps {
                accessible_name: "Symbol",
                ..Default::default()
            },
            InputEvents::default(),
        )?;
        self.input.automation_id("symbol");
        self.plain.configure(
            ctx,
            &theme,
            InputGroupButtonProps {
                label: "Help",
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.plain.automation_id("plain");
        for (button, id, label, form) in [
            (
                &mut self.submit,
                "submit",
                "Run",
                ButtonFormProps {
                    button_type: ButtonType::Submit,
                    name: Some("intent"),
                    value: "run",
                    ..Default::default()
                },
            ),
            (
                &mut self.reset,
                "reset",
                "Reset",
                ButtonFormProps {
                    button_type: ButtonType::Reset,
                    ..Default::default()
                },
            ),
        ] {
            button.configure(
                ctx,
                &theme,
                InputGroupButtonProps {
                    label,
                    form,
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            button.automation_id(id);
        }
        let status = State::new("Ready".to_owned());
        self.status.automation_id("status").semantic_value(&status);
        let submitter = self.submit.id();
        let count = Cell::new(0);
        let after_submit = status.clone();
        self.root.configure(
            ctx,
            FormProps::default(),
            FormEvents {
                on_submit: Some(Rc::new(move |data, event| {
                    anyhow::ensure!(event.submitter() == Some(submitter), "Wrong submitter");
                    anyhow::ensure!(data.get("intent") == Some("run"), "Missing submitter value");
                    let symbol = data
                        .get("symbol")
                        .ok_or_else(|| anyhow::anyhow!("Missing grouped input value"))?;
                    count.set(count.get() + 1);
                    after_submit.set(format!("{} {symbol}", count.get()));
                    Ok(())
                })),
                on_reset: Some(Rc::new(move |_| {
                    status.set("Reset".to_owned());
                    Ok(())
                })),
            },
        )?;
        self.root.context().bind(
            ctx,
            self.input.as_ref(),
            FieldProps {
                name: Some("symbol"),
            },
        )?;
        Ok(())
    }
}

async fn check(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("status").value("Ready").await?;
    ui.find_by_id("submit").await?.click().await?;
    ui.wait_for_id("symbol").focused(true).await?;
    ui.wait_for_id("status").value("Ready").await?;
    ui.type_text("BTC").await?;
    ui.find_by_id("plain").await?.click().await?;
    ui.wait_for_id("status").value("Ready").await?;
    ui.find_by_id("symbol").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.wait_for_id("status").value("1 BTC").await?;
    ui.find_by_id("submit").await?.click().await?;
    ui.wait_for_id("status").value("2 BTC").await?;
    ui.find_by_id("reset").await?.click().await?;
    ui.wait_for_id("status").value("Reset").await?;
    ui.wait_for_id("symbol").value("").await?;
    println!("Input Group form actions verified");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct App {
    window: Window<Fixture>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Input Group form actions".to_owned(),
        width: 480,
        height: 160,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("input-group-form").step("Grouped Button defaults", check),
    );
    AppRunner::new(App { window }).run(())
}
