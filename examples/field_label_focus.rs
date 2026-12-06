use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize},
    checkable::CheckableState,
    checkbox::{Checkbox, CheckboxProps, CheckboxRenderProps},
    field::{FieldContext, FieldLabel, FieldLabelMode, FieldLabelProps, FieldRoot, LabelPlacement},
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, DynChildrenHandle, Rect},
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationValue, SemanticRole, SemanticValue},
        var::StateCell,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Duration};

const STEPS: &str = include_str!("../tests/fixtures/field-label-focus.json");
const SIZE: (u32, u32) = (276, 126);
const FRAMES: &[&str] = &[
    "release-label",
    "disabled-label",
    "native-mode",
    "focus-only-again",
];

#[component(hierarchy:root { field { target label_host } other empty_field { orphan } })]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    field: FieldRoot,
    #[child]
    target: Checkbox,
    #[child]
    label_host: DynChildren,
    #[child]
    other: Checkbox,
    #[child]
    empty_field: FieldRoot,
    #[child]
    orphan: FieldLabel,
}

fn at(widget: &mut impl StyleExt, x: f32, y: f32, width: f32) {
    widget
        .position(absolute())
        .inset_left(px(x))
        .inset_top(px(y))
        .width(px(width));
}

fn configure_label(
    label: &mut FieldLabel,
    ctx: &mut BuildContext,
    theme: &Theme,
    id: &str,
    text: &str,
    mode: FieldLabelMode,
    has_custom_content: bool,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    label.configure_base_with_mode(
        ctx,
        theme,
        &FieldContext::default(),
        FieldLabelProps {
            text,
            placement: LabelPlacement::Content,
            has_custom_content,
            ..Default::default()
        },
        mode,
    )?;
    label.automation_id(id);
    Ok(())
}

fn set_label(
    handle: &DynChildrenHandle,
    theme: &Theme,
    native: bool,
    clicks: Option<&StateCell<usize>>,
) -> anyhow::Result<()> {
    let theme = theme.clone();
    let clicks = clicks.cloned();
    let mut batch = handle.batch();
    batch.clear()?;
    batch.push_with::<FieldLabel, _>(move |widget, ctx| {
        let mode = if native {
            FieldLabelMode::Native
        } else {
            FieldLabelMode::FocusOnly
        };
        configure_label(
            widget,
            ctx,
            &theme,
            "label",
            "Delivery notices",
            mode,
            clicks.is_some(),
        )?;
        if let Some(clicks) = clicks {
            widget.text.automation_id("caption");
            widget
                .content
                .handle()
                .push_with::<Button, _>(move |button, ctx| {
                    button.configure(
                        ctx,
                        &theme,
                        ButtonProps {
                            label: "Options",
                            size: ButtonSize::Xs,
                            ..Default::default()
                        },
                        ButtonEvents::new(move |_| {
                            clicks.set(clicks.get_val() + 1);
                            Ok(())
                        }),
                    )?;
                    button.automation_id("nested");
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
        }
        Ok(())
    })?;
    handle.submit(batch)?;
    Ok(())
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let theme = Theme::new(
            if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
                Mode::Dark
            } else {
                Mode::Light
            },
            if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background)
            .automation_id("report");
        theme.provide_text_style(ctx, self.root.id())?;
        at(self.field.as_mut(), 20., 24., 250.);
        self.field.height(px(38.));
        at(self.label_host.as_mut(), 25., 0., 148.);
        let host = self.label_host.handle();
        set_label(&host, &theme, false, None)?;

        at(self.empty_field.as_mut(), 45., 78., 170.);
        configure_label(
            &mut self.orphan,
            ctx,
            &theme,
            "orphan",
            "Unassigned label",
            FieldLabelMode::FocusOnly,
            false,
        )?;

        let target = CheckableState::default();
        self.target.configure_render(
            ctx,
            &theme,
            &target,
            CheckboxRenderProps {
                checkbox: CheckboxProps {
                    accessible_name: "Target fallback",
                    ..Default::default()
                },
                native_button: std::env::var("SHADCN_FOCUS_TARGET_KIND").as_deref() == Ok("button"),
                ..Default::default()
            },
            Default::default(),
        )?;
        at(self.target.as_mut(), 0., 0., 16.);
        self.target.automation_id("target");

        self.other.configure(
            ctx,
            &theme,
            &CheckableState::default(),
            CheckboxProps {
                accessible_name: "Other option",
                ..Default::default()
            },
            Default::default(),
        )?;
        at(self.other.as_mut(), 20., 82., 16.);
        self.other.automation_id("other");

        let visible = StateCell::new(None);
        for (id, control) in [("target", self.target.id()), ("other", self.other.id())] {
            let focus = visible.clone();
            ctx.observe_focused(control, move |event| {
                focus.set_if_changed(event.event.is_focus_visible().then_some(id));
                Ok(())
            })?;
            let blur = visible.clone();
            ctx.observe_blurred(control, move |_| {
                if blur.get_val() == Some(id) {
                    blur.set(None);
                }
                Ok(())
            })?;
        }
        let clicks = StateCell::new(0_usize);
        let current_count = clicks.clone();
        self.root.semantic_value(SemanticValue::computed(move || {
            AutomationValue::Text(json!((visible.get_val(), current_count.get_val())).to_string())
        }));

        for step in serde_json::from_str::<Vec<Value>>(STEPS)? {
            if let Some(patch) = step.get("patch").cloned() {
                let name = format!("patch-{}", step["phase"].as_str().unwrap());
                let host = host.clone();
                let theme = theme.clone();
                let disabled = target.disabled.clone();
                let clicks = clicks.clone();
                ctx.register_command(
                    self.id(),
                    &Command::new(name, "Update Field label or availability", move |_| {
                        if let Some(value) = patch["disabled"].as_bool() {
                            disabled.set_if_changed(value);
                        }
                        if let Some(native) = patch["native"].as_bool() {
                            let nested = patch["nested"]
                                .as_bool()
                                .unwrap_or(false)
                                .then_some(&clicks);
                            set_label(&host, &theme, native, nested)?;
                        }
                        Ok(())
                    }),
                )?;
            }
        }
        Ok(())
    }
}

fn platform_target_name() -> anyhow::Result<Value> {
    let mut query = std::process::Command::new("pwsh.exe");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        query.creation_flags(CREATE_NO_WINDOW);
    }
    let output = query
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-File",
            "tools/capture_checkbox_field_uia.ps1",
            "-TargetProcessId",
            &std::process::id().to_string(),
            "-AutomationIds",
            "target",
        ])
        .output()?;
    anyhow::ensure!(
        output.status.success(),
        "Windows UIA inspection failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let properties: Value = serde_json::from_slice(&output.stdout)?;
    Ok(properties["target"]["name"].clone())
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let output = PathBuf::from(std::env::var_os("SHADCN_FIELD_LABEL_FOCUS_ARTIFACTS").unwrap());
    let idle = Duration::from_secs(4);
    let mut states = Vec::new();
    ui.wait_for_id("label").visible().await?;
    for step in serde_json::from_str::<Vec<Value>>(STEPS)? {
        let phase = step["phase"].as_str().unwrap();
        if step.get("patch").is_some() {
            ui.invoke_command(format!("patch-{phase}")).await?;
            ui.wait_until_idle(idle).await?;
        }
        if let Some(id) = step["click"].as_str().or_else(|| step["down"].as_str()) {
            let snapshot = ui.semantics_snapshot().await?;
            let bounds = snapshot.unique_node_by_automation_id(id).unwrap().bounds;
            let point = (bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.);
            if step.get("click").is_some() {
                ui.click(point, MouseButton::Left).await?;
            } else {
                ui.mouse_down_at(point, MouseButton::Left).await?;
            }
        }
        if step.get("up").is_some() {
            ui.mouse_up(MouseButton::Left).await?;
        }
        for (name, key) in [("space", NamedKey::Space), ("tab", NamedKey::Tab)] {
            if step.get(name).is_some() {
                ui.press_key(Key::Named(key)).await?;
            }
        }
        ui.wait_until_idle(idle).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let find = |id| snapshot.unique_node_by_automation_id(id).unwrap();
        let Some(AutomationValue::Text(report)) = &find("report").value else {
            anyhow::bail!("Field fixture focus report is missing");
        };
        let (visible, nested_clicks): (Option<&str>, usize) = serde_json::from_str(report)?;
        let controls = ["target", "other"].map(|id| {
            let node = find(id);
            let b = node.bounds;
            json!({
                "id": id, "focused": node.focused, "visibleFocus": Some(id) == visible,
                "checked": node.checked.unwrap(), "disabled": node.disabled,
                "bounds": [b.x, b.y, b.width, b.height],
            })
        });
        let label = find("label");
        let mut state = json!({
            "phase": phase, "controls": controls,
            "nativeLabel": label.role == SemanticRole::Label,
            "labelAssociated": find("target").labelled_by.as_slice() == [label.id],
            "nestedClicks": nested_clicks,
            "nestedFocused": snapshot.unique_node_by_automation_id("nested").is_some_and(|node| node.focused),
        });
        if FRAMES.contains(&phase) {
            state["targetName"] = platform_target_name()?;
            ui.screenshot_logical((0, 0, SIZE.0, SIZE.1))
                .await?
                .save(output.join(format!("native-{phase}.png")))?;
        }
        states.push(state);
    }
    std::fs::write(
        output.join("native.json"),
        serde_json::to_vec_pretty(&states)?,
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct App {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Field label focus".into(),
        width: SIZE.0,
        height: SIZE.1,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("field-label-focus")
            .step("Associated label focus behavior", capture),
    );
    AppRunner::new(App { window }).run(())
}
