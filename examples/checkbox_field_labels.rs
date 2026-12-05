//! Capture automatic Base Field label and description associations in native Checkbox groups.
use gfx_ui_shadcn::{
    checkable::CheckableState,
    checkbox::{
        Checkbox, CheckboxFieldOptions, CheckboxFieldState, CheckboxGroup, CheckboxGroupMember,
        CheckboxGroupState, CheckboxProps, CheckboxRenderProps,
    },
    field::{
        DescriptionPosition, FieldContext, FieldDescription, FieldItem, FieldLabel,
        FieldLabelProps, FieldRoot, LabelPlacement,
    },
    form::ValidationMode,
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, DynChildrenHandle, Rect},
        input::MouseButton,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        var::StateCell,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Duration};

const STEPS: &str = include_str!("../tests/fixtures/checkbox-field-labels.json");
const SIZE: (u32, u32) = (378, 208);
const CONTROLS: [&str; 4] = ["group", "a", "b", "solo"];
const PARTS: [&str; 8] = [
    "group-label",
    "shared",
    "label-a",
    "hint-a",
    "label-b",
    "hint-b",
    "label-solo",
    "hint-solo",
];
const CAPTURES: [&str; 3] = ["initial", "first-label", "restore-local-parts"];

#[component(hierarchy:root { field { group_label shared group { first { a label_a_host hint_a_host }
                                                second { b label_b hint_b } } authored solo_field { solo solo_label solo_hint } } })]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    field: FieldRoot,
    #[child]
    group_label: FieldLabel,
    #[child]
    shared: FieldDescription,
    #[child]
    group: CheckboxGroup,
    #[child]
    first: FieldItem,
    #[child]
    second: FieldItem,
    #[child]
    a: Checkbox,
    #[child]
    b: Checkbox,
    #[child]
    label_a_host: DynChildren,
    #[child]
    hint_a_host: DynChildren,
    #[child]
    label_b: FieldLabel,
    #[child]
    hint_b: FieldDescription,
    #[child]
    authored: FieldLabel,
    #[child]
    solo_field: FieldRoot,
    #[child]
    solo: Checkbox,
    #[child]
    solo_label: FieldLabel,
    #[child]
    solo_hint: FieldDescription,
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
    name: &str,
    base: bool,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    let field = FieldContext {
        horizontal: StateCell::new(true),
        ..Default::default()
    };
    let props = FieldLabelProps {
        text: name,
        placement: LabelPlacement::Content,
        ..Default::default()
    };
    if base {
        label.configure_base(ctx, theme, &field, props)?;
    } else {
        label.configure(ctx, theme, &field, props)?;
    }
    label.automation_id(id);
    Ok(())
}

fn configure_hint(hint: &mut FieldDescription, theme: &Theme, id: &str, text: &str) {
    hint.configure_base(theme, text, DescriptionPosition::Normal);
    hint.automation_id(id);
}

fn replace_label(handle: &DynChildrenHandle, theme: &Theme, present: bool) -> anyhow::Result<()> {
    let mut batch = handle.batch();
    batch.clear()?;
    if present {
        let theme = theme.clone();
        batch.push_with::<FieldLabel, _>(move |label, ctx| {
            configure_label(label, ctx, &theme, "label-a", "First channel", true)
        })?;
    }
    handle.submit(batch)?;
    Ok(())
}

fn replace_hint(handle: &DynChildrenHandle, theme: &Theme, present: bool) -> anyhow::Result<()> {
    let mut batch = handle.batch();
    batch.clear()?;
    if present {
        let theme = theme.clone();
        batch.push_with::<FieldDescription, _>(move |hint, _| {
            configure_hint(hint, &theme, "hint-a", "First hint");
            Ok(())
        })?;
    }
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
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;
        at(self.field.as_mut(), 20., 20., 330.);
        self.field.height(px(168.));
        configure_label(
            &mut self.group_label,
            ctx,
            &theme,
            "group-label",
            "Delivery options",
            true,
        )?;
        at(self.group_label.as_mut(), 0., 0., 155.);
        configure_hint(
            &mut self.shared,
            &theme,
            "shared",
            "Shared delivery information",
        );
        at(self.shared.as_mut(), 0., 24., 320.);
        at(self.group.as_mut(), 0., 62., 330.);
        self.group.height(px(66.)).automation_id("group");
        at(self.first.as_mut(), 0., 0., 155.);
        self.first.height(px(60.));
        let disabled = StateCell::new(false);
        self.first.configure(ctx, &disabled)?;
        at(self.second.as_mut(), 160., 0., 155.);
        self.second.height(px(60.));
        at(self.label_a_host.as_mut(), 24., 0., 125.);
        at(self.hint_a_host.as_mut(), 24., 24., 125.);
        let label = self.label_a_host.handle();
        let hint = self.hint_a_host.handle();
        replace_label(&label, &theme, true)?;
        replace_hint(&hint, &theme, true)?;
        configure_label(
            &mut self.label_b,
            ctx,
            &theme,
            "label-b",
            "Second channel",
            true,
        )?;
        at(self.label_b.as_mut(), 24., 0., 125.);
        configure_hint(&mut self.hint_b, &theme, "hint-b", "Second hint");
        at(self.hint_b.as_mut(), 24., 24., 125.);
        configure_label(
            &mut self.authored,
            ctx,
            &theme,
            "authored",
            "Authored reference",
            false,
        )?;
        at(self.authored.as_mut(), 0., 133., 160.);

        at(self.solo_field.as_mut(), 168., 123., 155.);
        self.solo_field.height(px(48.));
        configure_label(
            &mut self.solo_label,
            ctx,
            &theme,
            "label-solo",
            "Standalone",
            true,
        )?;
        at(self.solo_label.as_mut(), 24., 0., 125.);
        configure_hint(&mut self.solo_hint, &theme, "hint-solo", "Standalone hint");
        at(self.solo_hint.as_mut(), 24., 24., 125.);
        self.solo.configure_validated(
            ctx,
            &theme,
            &CheckableState::default(),
            CheckboxRenderProps {
                checkbox: CheckboxProps {
                    accessible_name: "Solo fallback",
                    ..Default::default()
                },
                ..Default::default()
            },
            CheckboxFieldOptions {
                name: None,
                state: &CheckboxFieldState::default(),
                mode: ValidationMode::OnSubmit,
                validate: None,
            },
            Default::default(),
        )?;
        self.solo
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .automation_id("solo");

        let state = CheckboxGroupState::default();
        state.all_values.set(Some(vec!["a".into(), "b".into()]));
        self.group
            .configure(ctx, &state, "Delivery fallback", Default::default())?;
        let group = self.group.context();
        for (checkbox, id, name) in [
            (self.a.as_mut(), "a", "First fallback"),
            (self.b.as_mut(), "b", "Second fallback"),
        ] {
            let input = CheckableState::default();
            input.value.set(id.to_owned());
            checkbox.configure_grouped(
                ctx,
                &theme,
                &input,
                CheckboxRenderProps {
                    checkbox: CheckboxProps {
                        accessible_name: name,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                CheckboxGroupMember::Item(&group),
                Default::default(),
            )?;
            checkbox
                .position(absolute())
                .inset_left(px(0.))
                .inset_top(px(0.))
                .automation_id(id);
        }
        self.b.semantic_labelled_by([self.authored.id()]);
        self.b
            .set_field_description_targets([self.authored.id(), self.shared.id()]);

        for step in serde_json::from_str::<Vec<Value>>(STEPS)? {
            if let Some(patch) = step.get("patch").cloned() {
                let label = label.clone();
                let hint = hint.clone();
                let theme = theme.clone();
                let disabled = disabled.clone();
                let name = format!("patch-{}", step["phase"].as_str().unwrap());
                ctx.register_command(
                    self.id(),
                    &Command::new(name, "Replace the first Field parts", move |_| {
                        if let Some(value) = patch["disabled"].as_bool() {
                            disabled.set_if_changed(value);
                        }
                        if let Some(present) = patch["label"].as_bool() {
                            replace_label(&label, &theme, present)?;
                        }
                        if let Some(present) = patch["hint"].as_bool() {
                            replace_hint(&hint, &theme, present)?;
                        }
                        Ok(())
                    }),
                )?;
            }
        }

        let values = state.values.clone();
        self.root.automation_id("report").semantic_value(
            gfx_ui_shadcn::gfx_ui::semantics::SemanticValue::computed(move || {
                AutomationValue::Text(json!(*values.get_ref()).to_string())
            }),
        );
        Ok(())
    }
}

fn platform_associations() -> anyhow::Result<Value> {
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
        ])
        .output()?;
    anyhow::ensure!(
        output.status.success(),
        "Windows UIA inspection failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(serde_json::from_slice(&output.stdout)?)
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let output = PathBuf::from(std::env::var_os("SHADCN_FIELD_LABELS_ARTIFACTS").unwrap());
    let idle = Duration::from_secs(4);
    ui.wait_for_id("a").visible().await?;
    let mut states = Vec::new();
    for step in serde_json::from_str::<Vec<Value>>(STEPS)? {
        let phase = step["phase"].as_str().unwrap();
        if step.get("patch").is_some() {
            ui.invoke_command(format!("patch-{phase}")).await?;
            ui.wait_until_idle(idle).await?;
        }
        if let Some(click) = step["click"].as_str() {
            let snapshot = ui.semantics_snapshot().await?;
            let bounds = snapshot.unique_node_by_automation_id(click).unwrap().bounds;
            ui.click(
                (bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.),
                MouseButton::Left,
            )
            .await?;
        }
        ui.wait_until_idle(idle).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let Some(AutomationValue::Text(raw)) = &snapshot
            .unique_node_by_automation_id("report")
            .unwrap()
            .value
        else {
            anyhow::bail!("Missing CheckboxGroup report");
        };
        let values: Value = serde_json::from_str(raw)?;
        let ids = |relation: &[gfx_ui_shadcn::gfx_ui::semantics::AutomationNodeId]| -> Vec<String> {
            PARTS
                .into_iter()
                .chain(["authored"])
                .filter_map(|id| {
                    let node = snapshot.unique_node_by_automation_id(id)?;
                    relation
                        .iter()
                        .position(|target| *target == node.id)
                        .map(|order| (order, id))
                })
                .collect::<std::collections::BTreeMap<_, _>>()
                .into_values()
                .map(str::to_owned)
                .collect()
        };
        let platform = platform_associations()?;
        let controls = CONTROLS.map(|id| {
            let item = snapshot.unique_node_by_automation_id(id).unwrap();
            let bounds = item.bounds;
            json!({
                "id": id, "name": platform[id]["name"], "description": platform[id]["description"],
                "labelledBy": ids(&item.labelled_by),
                "describedBy": ids(&item.described_by), "focused": item.focused, "checked": item.checked,
                "bounds": [bounds.x, bounds.y, bounds.width, bounds.height],
            })
        });
        if CAPTURES.contains(&phase) {
            ui.screenshot_logical((0, 0, SIZE.0, SIZE.1))
                .await?
                .save(output.join(format!("native-{phase}.png")))?;
        }
        states.push(json!({"phase": phase, "values": values, "controls": controls}));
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
        title: "Checkbox Field associations".into(),
        width: SIZE.0,
        height: SIZE.1,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("checkbox-field-labels")
            .step("label and description association", capture),
    );
    AppRunner::new(App { window }).run(())
}
