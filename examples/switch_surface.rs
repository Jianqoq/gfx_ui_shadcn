//! Real-window acceptance for the official Switch pointer, keyboard, form and paint sequence.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    checkable::{ChangeDecision, CheckableEvents, CheckableState},
    form::{ButtonFormProps, ButtonType, FieldProps, Form, FormEvents, FormProps},
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        rendering::capture::CaptureSize,
        semantics::{AutomationValue, SemanticRole, SemanticValue},
        var::State,
    },
    style::Style,
    switch::{Switch, SwitchProps, SwitchSize},
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    path::PathBuf,
    rc::Rc,
    time::Duration,
};

const WIDTH: u32 = 288;
const HEIGHT: u32 = 190;
const SCALES: [f32; 4] = [1., 1.25, 1.5, 2.];
const CAPTURE_SCALES: &str = "switch.capture-scales";

struct CaptureScales;

#[component(hierarchy:root {form})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[default(State::new(String::new()))]
    capture_status: State<String>,
}

fn appearance() -> (Style, Mode) {
    let style = match std::env::var("SHADCN_STYLE").as_deref() {
        Ok("vega") => Style::Vega,
        _ => Style::Nova,
    };
    let mode = match std::env::var("SHADCN_MODE").as_deref() {
        Ok("dark") => Mode::Dark,
        _ => Mode::Light,
    };
    (style, mode)
}

fn at(widget: &mut impl StyleExt, (left, top): (f32, f32)) {
    widget
        .position(absolute())
        .inset_left(px(left))
        .inset_top(px(top));
}

impl Scene {
    fn populate(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        checked_alerts: bool,
    ) -> anyhow::Result<()> {
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;
        self.form.root.width(pct(100.)).height(pct(100.));
        self.form
            .configure(ctx, FormProps::default(), FormEvents::default())?;
        let owner = self.form.context();
        let children = self.form.root.handle();
        let changes = Rc::new(Cell::new(0));
        let alerts = Rc::new(RefCell::new(None));

        let add_button = |id, label, point, button_type| {
            let theme = theme.clone();
            children.push_with::<Button, _>(move |button, ctx| {
                button.configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label,
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        form: ButtonFormProps {
                            button_type,
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )?;
                at(button.as_mut(), point);
                button.automation_id(id);
                Ok(())
            })
        };
        add_button("before", "Before", (24., 34.), ButtonType::Button)?;
        for (id, name, point, size, initial) in [
            ("alerts", "Alerts", (112., 40.), SwitchSize::Default, false),
            (
                "disabled",
                "Disabled",
                (112., 88.),
                SwitchSize::Default,
                true,
            ),
            ("read-only", "Read only", (190., 88.), SwitchSize::Sm, true),
            (
                "invalid",
                "Invalid",
                (112., 145.),
                SwitchSize::Default,
                false,
            ),
            ("small", "Small", (190., 145.), SwitchSize::Sm, false),
        ] {
            let (theme, owner, count, context) = (
                theme.clone(),
                owner.clone(),
                changes.clone(),
                alerts.clone(),
            );
            children.push_with::<Switch, _>(move |switch, ctx| {
                let state = CheckableState::new(initial || (checked_alerts && id == "alerts"));
                state.disabled.set(id == "disabled");
                state.read_only.set(id == "read-only");
                state.invalid.set(id == "invalid");
                state.required.set(id == "alerts");
                let events = if id == "alerts" {
                    state.unchecked_value.set(Some("off".to_owned()));
                    CheckableEvents::new(move |_, _| {
                        count.set(count.get() + 1);
                        Ok(ChangeDecision::Accept)
                    })
                } else {
                    CheckableEvents::default()
                };
                switch.configure(
                    ctx,
                    &theme,
                    &state,
                    SwitchProps {
                        accessible_name: name,
                        size,
                    },
                    events,
                )?;
                at(switch.as_mut(), point);
                switch.automation_id(id);
                if id == "alerts" {
                    owner.bind(ctx, switch.as_ref(), FieldProps { name: Some(id) })?;
                    context.replace(Some(switch.context()));
                }
                Ok(())
            })?;
        }
        add_button("reset", "Reset", (24., 82.), ButtonType::Reset)?;
        self.root
            .automation_id("data")
            .semantic_value(SemanticValue::computed(move || {
                let data = alerts.borrow();
                let snapshot = data
                    .as_ref()
                    .and_then(|model| model.form_snapshot(Some("alerts")).ok());
                AutomationValue::Text(snapshot.map_or_else(String::new, |snapshot| {
                    json!({
                        "inputChecked": snapshot.checked, "valid": snapshot.valid,
                        "entries": snapshot.entries, "changes": changes.get(),
                    })
                    .to_string()
                }))
            }));
        Ok(())
    }
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode) = appearance();
        self.populate(ctx, &Theme::new(mode, style), false)?;
        if std::env::var_os("SHADCN_SWITCH_SCALES").is_some() {
            self.form
                .automation_id("scale-capture")
                .semantic_value(&self.capture_status);
            ctx.register_command(
                self.id(),
                &Command::new(CAPTURE_SCALES, "Capture Switch scales", |event| {
                    event.sender().send(CaptureScales)?;
                    Ok(())
                }),
            )?;
        }
        Ok(())
    }
}

fn directory() -> PathBuf {
    std::env::var_os("SHADCN_SWITCH_ARTIFACTS")
        .map(PathBuf::from)
        .unwrap_or_else(|| "artifacts/switch-surface".into())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = appearance();
    let style = if style == Style::Vega { "vega" } else { "nova" };
    let mode = if mode == Mode::Dark { "dark" } else { "light" };
    let directory = directory();
    std::fs::create_dir_all(&directory)?;
    let timeout = Duration::from_secs(3);
    ui.wait_for_id("alerts").visible().await?;
    let mut states = Vec::new();
    let mut bounds = BTreeMap::new();
    for phase in [
        "initial", "miss", "expanded", "reset", "focus", "space", "enter", "inert", "small",
    ] {
        match phase {
            "miss" => ui.click((99., 49.), MouseButton::Left).await?,
            "expanded" => ui.click((102., 49.), MouseButton::Left).await?,
            "reset" => ui.find_by_id("reset").await?.click().await?,
            "focus" => {
                ui.find_by_id("before").await?.click().await?;
                ui.press_key(Key::Named(NamedKey::Tab)).await?;
            }
            "space" => ui.press_key(Key::Named(NamedKey::Space)).await?,
            "enter" => ui.press_key(Key::Named(NamedKey::Enter)).await?,
            "inert" => {
                ui.click((102., 95.), MouseButton::Left).await?;
                ui.find_by_id("read-only").await?.click().await?;
            }
            "small" => ui.click((180., 152.), MouseButton::Left).await?,
            _ => {}
        }
        ui.wait_until_idle(timeout).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let node = |id| {
            snapshot
                .unique_node_by_automation_id(id)
                .ok_or_else(|| anyhow::anyhow!("missing {id} in {phase}"))
        };
        let Some(AutomationValue::Text(data)) = &node("data")?.value else {
            anyhow::bail!("missing Switch form readout");
        };
        let mut data: Value = serde_json::from_str(data)?;
        data["phase"] = json!(phase);
        for (id, key) in [
            ("alerts", "checked"),
            ("disabled", "disabledChecked"),
            ("read-only", "readOnlyChecked"),
            ("small", "smallChecked"),
        ] {
            let node = node(id)?;
            assert_eq!(node.role, SemanticRole::Switch);
            data[key] = json!(node.checked.unwrap());
            if phase == "initial" {
                let b = node.bounds;
                bounds.insert(id, [b.x, b.y, b.width, b.height]);
            }
        }
        data["focused"] = json!(node("alerts")?.focused);
        states.push(data);
        if matches!(phase, "initial" | "expanded" | "focus" | "enter" | "small") {
            ui.screenshot_logical((0, 0, 288, 190))
                .await?
                .save(directory.join(format!("native-{style}-{mode}-{phase}.png")))?;
        }
    }
    std::fs::write(
        directory.join(format!("native-{style}-{mode}.json")),
        serde_json::to_vec_pretty(
            &json!({"style":style, "mode":mode, "states":states, "bounds":bounds}),
        )?,
    )?;
    if std::env::var_os("SHADCN_SWITCH_SCALES").is_some() {
        ui.invoke_command(CAPTURE_SCALES).await?;
        ui.wait_for_id("scale-capture").value("done").await?;
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Switch surface".into(),
        width: WIDTH,
        height: HEIGHT,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("switch-surface").step("native surface and form", capture),
    );
    AppRunner::new(Demo { window })
        .on_message::<CaptureScales>(|_, app, _| {
            let (style, mode) = appearance();
            let theme = Theme::new(mode, style);
            let style = if style == Style::Vega { "vega" } else { "nova" };
            let mode = if mode == Mode::Dark { "dark" } else { "light" };
            let directory = directory();
            for scale in SCALES {
                for (phase, checked) in [("initial", false), ("expanded", true)] {
                    let image = app.window.capture_widget(
                        CaptureSize::new(WIDTH, HEIGHT, scale)?,
                        |ctx| {
                            let mut scene = Scene::build(ctx)?;
                            scene.populate(ctx, &theme, checked)?;
                            Ok(scene)
                        },
                    )?;
                    image.save(
                        directory.join(format!("native-{style}-{mode}-{phase}-{scale}.png")),
                    )?;
                }
            }
            app.window
                .get_widget_mut()
                .unwrap()
                .capture_status
                .set("done".to_owned());
            Ok(())
        })
        .run(())
}
