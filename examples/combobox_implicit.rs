//! Replay the official Combobox form gestures through native window keyboard dispatch.
use anyhow::{Context, ensure};
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    combobox::{
        Combobox, ComboboxContext, ComboboxInput, ComboboxItem, ComboboxItemProps, ComboboxList,
        ComboboxState, ComboboxTrigger, ComboboxTriggerProps,
    },
    form::{FieldProps, Form, FormEvents, FormProps},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        var::{State, StateCell},
    },
    input::{Input, InputState},
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};
use serde_json::Value;
use std::{cell::Cell, rc::Rc, time::Duration};

#[component(hierarchy:root {input list})]
struct Popup {
    #[child]
    root: Rect,
    #[child]
    input: ComboboxInput,
    #[child]
    list: ComboboxList,
}

#[component(hierarchy:root {form {combo editor trigger notes primary secondary}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    combo: Combobox,
    #[child]
    editor: ComboboxInput,
    #[child]
    trigger: ComboboxTrigger,
    #[child]
    notes: Input,
    #[child]
    primary: Button,
    #[child]
    secondary: Button,
}

fn input(
    widget: &mut ComboboxInput,
    ctx: &mut BuildContext,
    theme: &Theme,
    combo: &ComboboxContext,
) -> anyhow::Result<()> {
    widget.configure(ctx, theme, combo, Default::default())?;
    widget.width(px(220.));
    widget.editor_mut().automation_id("editor");
    Ok(())
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let kind = case();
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
        let portal = kind.starts_with("portal");
        self.editor.visible(&StateCell::new(!portal));
        self.trigger.visible(&StateCell::new(portal));
        self.notes.visible(&StateCell::new(kind == "notes"));
        let has_default = kind.ends_with("default") || kind == "disabled-first";
        self.primary.visible(&StateCell::new(has_default));
        self.secondary.visible(&StateCell::new(has_default));

        let form = self.form.context();
        let state = ComboboxState::new(None);
        let items = State::new(vec!["Apple".to_owned(), "Banana".to_owned()]);
        self.combo
            .configure(ctx, &state, Default::default(), Some(&items), Some("en-US"))?;
        let props = FieldProps {
            name: Some("fruit"),
        };
        if kind.starts_with("portal-explicit") {
            self.combo.bind_form(ctx, &form, props)?;
        } else {
            form.bind(ctx, self.combo.as_ref(), props)?;
        }
        let combo = self.combo.context();
        if portal {
            self.trigger.configure(
                ctx,
                &theme,
                &combo,
                ComboboxTriggerProps {
                    accessible_name: Some("Choose fruit"),
                    ..Default::default()
                },
            )?;
            self.trigger
                .root_mut()
                .automation_id("trigger")
                .height(px(32.));
        } else {
            input(&mut self.editor, ctx, &theme, &combo)?;
        }
        let popup_theme = theme.clone();
        self.combo.set_content::<Popup, _>(
            ctx,
            &theme,
            Default::default(),
            move |popup, ctx, combo| {
                let body = popup.body_mut();
                body.root.width(px(220.)).flex_direction(flex_column());
                if portal {
                    input(&mut body.input, ctx, &popup_theme, combo)?;
                } else {
                    body.input.visible(&StateCell::new(false));
                }
                body.list.configure(ctx, &popup_theme, combo)?;
                for label in ["Apple", "Banana"] {
                    let (theme, combo) = (popup_theme.clone(), combo.clone());
                    body.list
                        .body_mut()
                        .handle()
                        .push_with::<ComboboxItem, _>(move |option, ctx| {
                            option.configure(
                                ctx,
                                &theme,
                                &combo,
                                ComboboxItemProps {
                                    value: label.to_owned(),
                                    label,
                                    disabled: None,
                                },
                            )
                        })
                        .map_err(|e| anyhow::anyhow!("{e:?}"))?;
                }
                Ok(())
            },
        )?;

        if kind == "notes" {
            self.notes.configure(
                ctx,
                &theme,
                &InputState::new(""),
                Default::default(),
                Default::default(),
            )?;
            form.bind(
                ctx,
                self.notes.as_ref(),
                FieldProps {
                    name: Some("notes"),
                },
            )?;
        }
        let submits = State::new("[]".to_owned());
        self.root.semantic_value(&submits);
        let source = Rc::new(Cell::new("form"));
        let submitter = source.clone();
        self.form.configure(
            ctx,
            FormProps {
                default_submitter: has_default.then(|| self.primary.id()),
                ..Default::default()
            },
            FormEvents {
                on_submit: Some(Rc::new(move |_, _| {
                    let mut events: Vec<String> = serde_json::from_str(&submits.get_ref())?;
                    events.push(submitter.get().to_owned());
                    submits.set(serde_json::to_string(&events)?);
                    Ok(())
                })),
                ..Default::default()
            },
        )?;
        if has_default {
            for (button, name) in [
                (&mut self.primary, "primary"),
                (&mut self.secondary, "secondary"),
            ] {
                let form = form.clone();
                let source = source.clone();
                button.configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label: name,
                        disabled: Some(&StateCell::new(
                            kind == "disabled-first" && name == "primary",
                        )),
                        ..Default::default()
                    },
                    ButtonEvents::new(move |event| {
                        source.set(name);
                        let result = form.submit(event);
                        source.set("form");
                        result?;
                        Ok(())
                    }),
                )?;
            }
        }
        Ok(())
    }
}

fn case() -> String {
    std::env::var("SHADCN_COMBOBOX_IMPLICIT_CASE").unwrap_or_else(|_| "external-default".to_owned())
}

async fn replay(ui: UiAutomation) -> anyhow::Result<()> {
    let kind = case();
    let portal = kind.starts_with("portal");
    let browser: Vec<Value> = serde_json::from_str(include_str!(
        "../tests/fixtures/combobox-implicit-browser.json"
    ))?;
    let profile = browser
        .iter()
        .find(|entry| entry["kind"] == kind)
        .context("browser profile")?;
    if portal {
        ui.find_by_id("trigger").await?.click().await?;
    }
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let editor = ui.find_by_id("editor").await?;
    editor.focus().await?;
    for step in profile["states"].as_array().context("browser actions")? {
        let op = step["action"].as_str().context("browser action")?;
        match op {
            "initial" => {}
            "enter" | "enter-open" | "enter-unhighlighted" => {
                ui.press_key(Key::Named(NamedKey::Enter)).await?;
            }
            "open" => ui.press_key(Key::Named(NamedKey::ArrowDown)).await?,
            "open-unhighlighted" => {
                ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
                for _ in 0..3 {
                    ui.wait_until_idle(Duration::from_secs(3)).await?;
                    let scene = ui.semantics_snapshot().await?;
                    if scene
                        .unique_node_by_automation_id("editor")
                        .is_some_and(|n| n.active_descendant.is_none())
                    {
                        break;
                    }
                    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
                }
            }
            _ => anyhow::bail!("unexpected official action {op}"),
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let scene = ui.semantics_snapshot().await?;
        let result = scene
            .unique_node_by_automation_id("result")
            .context("native form result")?;
        let Some(AutomationValue::Text(submits)) = &result.value else {
            anyhow::bail!("native form did not publish submission state");
        };
        let submits: Value = serde_json::from_str(submits)?;
        ensure!(
            submits == step["submissions"],
            "{kind} {op}: submissions {submits}, expected {}",
            step["submissions"]
        );
        let editor = scene
            .unique_node_by_automation_id("editor")
            .filter(|node| node.visible);
        let open = if portal {
            scene
                .unique_node_by_automation_id("trigger")
                .and_then(|node| node.expanded)
        } else {
            editor.and_then(|node| node.expanded)
        };
        ensure!(open == step["open"].as_bool(), "{kind} {op}: open {open:?}");
        let active = editor.is_some_and(|node| node.active_descendant.is_some());
        ensure!(
            Some(active) == step["active"].as_bool(),
            "{kind} {op}: active {active}"
        );
    }
    println!("{kind}: native Enter actions match the official browser");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Combobox form keyboard replay".into(),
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
        AutomationScenario::new("combobox-implicit")
            .step("Enter matches official form submissions", replay),
    );
    AppRunner::new(Demo { window }).run(())
}
