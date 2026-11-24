//! Real native validation and disclosure focus for the official Combobox.
#[path = "combobox_validation/disclosure.rs"]
mod disclosure;
use anyhow::{Context, ensure};
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    combobox::{
        Combobox, ComboboxInput, ComboboxInputProps, ComboboxItem, ComboboxItemProps, ComboboxList,
        ComboboxState, ComboboxTrigger,
    },
    form::{FieldProps, Form, FormEvents},
    gfx_ui::{
        self, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        var::{State, StateCell},
    },
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};
use serde_json::Value;
use std::time::Duration;

#[component(hierarchy:root {form {marker combo editor trigger}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    marker: Button,
    #[child]
    combo: Combobox,
    #[child]
    editor: ComboboxInput,
    #[child]
    trigger: ComboboxTrigger,
}

#[component(hierarchy:root {editor list})]
struct PopupBody {
    #[child]
    root: Rect,
    #[child]
    editor: ComboboxInput,
    #[child]
    list: ComboboxList,
}

fn configure_editor(
    editor: &mut ComboboxInput,
    ctx: &mut BuildContext,
    theme: &Theme,
    combo: &gfx_ui_shadcn::combobox::ComboboxContext,
    show_trigger: bool,
) -> gfx_ui::errors::Result<()> {
    editor.configure(
        ctx,
        theme,
        combo,
        ComboboxInputProps {
            show_trigger,
            ..Default::default()
        },
    )?;
    editor.width(px(220.));
    editor.editor_mut().automation_id("editor");
    Ok(())
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let theme = Theme::default();
        theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
        theme.provide_window_text_style(ctx)?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .automation_id("result");
        self.form
            .width(px(220.))
            .flex_direction(flex_column())
            .gap(px(8.));
        self.marker.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Focus marker",
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.marker.automation_id("sentinel");

        let form = self.form.context();
        let state = ComboboxState::<String>::new(None);
        state.required.set(true);
        self.combo
            .configure(ctx, &state, Default::default(), None, Some("en-US"))?;
        form.bind(
            ctx,
            self.combo.as_ref(),
            FieldProps {
                name: Some("fruit"),
            },
        )?;
        let combo = self.combo.context();
        let portal = disclosure::profile().as_deref() != Some("external");
        self.editor.visible(&StateCell::new(!portal));
        self.trigger.visible(&StateCell::new(portal));
        if portal {
            self.trigger
                .configure(ctx, &theme, &combo, Default::default())?;
            self.trigger
                .root_mut()
                .automation_id("trigger")
                .height(px(32.));
        } else {
            configure_editor(&mut self.editor, ctx, &theme, &combo, true)?;
        }
        let popup_theme = theme.clone();
        let show_trigger = !profile().ends_with("no-disclosure");
        self.combo.set_content::<PopupBody, _>(
            ctx,
            &theme,
            Default::default(),
            move |popup, ctx, combo| {
                let body = popup.body_mut();
                body.root.flex_direction(flex_column());
                if portal {
                    configure_editor(&mut body.editor, ctx, &popup_theme, combo, show_trigger)?;
                } else {
                    body.editor.visible(&StateCell::new(false));
                }
                body.list.configure(ctx, &popup_theme, combo)?;
                for value in ["Apple", "Banana"] {
                    let theme = popup_theme.clone();
                    let combo = combo.clone();
                    body.list
                        .body_mut()
                        .handle()
                        .push_with::<ComboboxItem, _>(move |item, ctx| {
                            item.configure(
                                ctx,
                                &theme,
                                &combo,
                                ComboboxItemProps::new(value.to_owned(), value),
                            )
                        })
                        .expect("queue disclosure fixture option");
                }
                Ok(())
            },
        )?;

        let result = State::new(String::new());
        self.root.semantic_value(&result);
        let submits = result.clone();
        self.form.configure(
            ctx,
            Default::default(),
            FormEvents {
                on_submit: Some(std::rc::Rc::new(move |_, _| {
                    submits.set("submitted".to_owned());
                    Ok(())
                })),
                ..Default::default()
            },
        )?;
        for operation in ["check", "report", "submit"] {
            let form = form.clone();
            let result = result.clone();
            self.root.register_command(
                ctx,
                &Command::new(
                    format!("validation.{operation}"),
                    format!("Validation {operation}"),
                    move |event| {
                        match operation {
                            "check" => result
                                .set(form.check_validity(&event.build_context()?)?.to_string()),
                            "report" => result.set(form.report_validity(event)?.to_string()),
                            _ => {
                                result.set(String::new());
                                form.submit(event)?;
                            }
                        }
                        Ok(())
                    },
                ),
            )?;
        }
        Ok(())
    }
}

fn profile() -> String {
    std::env::var("SHADCN_COMBOBOX_VALIDATION_CASE").unwrap_or_else(|_| "portal-open".into())
}

async fn replay(ui: UiAutomation) -> anyhow::Result<()> {
    if let Some(kind) = disclosure::profile() {
        return disclosure::replay(ui, &kind).await;
    }
    let profile = profile();
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../tests/fixtures/combobox-validation-browser.json"
    ))?;
    let case = cases
        .iter()
        .find(|entry| entry["kind"] == profile)
        .context("official portal case")?;
    if profile.starts_with("portal-open") {
        ui.find_by_id("trigger").await?.click().await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
    }
    for step in case["states"]
        .as_array()
        .context("official validation states")?
    {
        let action = step["action"].as_str().context("validation action")?;
        ui.find_by_id(step["before"].as_str().context("initial focus")?)
            .await?
            .focus()
            .await?;
        ui.invoke_command(format!("validation.{action}")).await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        let scene = ui.semantics_snapshot().await?;
        let actual = scene
            .nodes
            .iter()
            .find(|node| node.focused)
            .context("focused native part")?;
        let expected = if step["focusedElement"]["slot"] == "input-group-button" {
            "Show options"
        } else {
            step["after"].as_str().context("official focused part")?
        };
        ensure!(
            actual.automation_id.as_deref().or(actual.name.as_deref()) == Some(expected),
            "{profile} {action}: focus {:?} / {:?}, expected {expected}",
            actual.automation_id,
            actual.name
        );
        let expanded = scene
            .unique_node_by_automation_id("trigger")
            .and_then(|trigger| trigger.expanded);
        ensure!(
            expanded == step["expanded"].as_bool(),
            "{profile} {action}: popup open={expanded:?}"
        );
        let output = scene
            .unique_node_by_automation_id("result")
            .context("validation result")?;
        let Some(AutomationValue::Text(value)) = &output.value else {
            anyhow::bail!("missing validation result")
        };
        let expected_result = step["result"]
            .as_bool()
            .map_or(String::new(), |valid| valid.to_string());
        ensure!(
            *value == expected_result,
            "{profile} {action}: result {value:?}"
        );
    }
    println!("{profile}: native validation focus matches the official browser");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Combobox validation focus replay".into(),
        width: 480,
        height: 420,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("combobox-validation")
            .step("Portal validation follows source focus", replay),
    );
    AppRunner::new(Demo { window }).run(())
}
