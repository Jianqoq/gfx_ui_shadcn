//! Trusted pointer replay for stand-alone Labels and checkable controls in FieldSet.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    checkable::{ChangeDecision, CheckableEvents, CheckableState},
    checkbox::{Checkbox, CheckboxRenderProps},
    field::{FieldLegend, FieldSet, FieldTextProps, GroupKind, LegendVariant},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect},
        ids::ElementId,
        input::MouseButton,
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::AutomationValue,
        var::{State, StateCell},
    },
    label::{Label, LabelProps},
    style::Style,
    switch::{Switch, SwitchRenderProps},
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const OUTPUT: &str = "artifacts/label-checkable-fieldset";

#[component(hierarchy:root {control})]
struct WrappedCheckbox {
    #[child]
    root: Label,
    #[child]
    control: Checkbox,
}

#[component(hierarchy:root {caption control})]
struct CheckboxRow {
    #[child]
    root: Rect,
    #[child]
    caption: Label,
    #[child]
    control: Checkbox,
}

#[component(hierarchy:root {caption control})]
struct SwitchRow {
    #[child]
    root: Rect,
    #[child]
    caption: Label,
    #[child]
    control: Switch,
}

fn caption(
    ctx: &mut BuildContext,
    label: &mut Label,
    theme: &Theme,
    id: &str,
    text: &str,
    target: Option<ElementId>,
) -> gfx_ui::errors::Result<()> {
    label.configure(
        ctx,
        theme,
        LabelProps {
            text,
            target,
            ..Default::default()
        },
    )?;
    label.automation_id(format!("{id}-label"));
    Ok(())
}

fn observe(control: &mut impl Widget, id: &str) -> CheckableEvents {
    let changes = State::new("0".to_owned());
    control.automation_id(id).semantic_value(&changes);
    CheckableEvents::new(move |_, _| {
        let current: u32 = changes.get_ref().parse()?;
        changes.set((current + 1).to_string());
        Ok(ChangeDecision::Accept)
    })
}

fn append_checkbox(
    host: &DynChildren,
    theme: &Theme,
    id: &'static str,
    text: &'static str,
    native: bool,
) -> anyhow::Result<()> {
    let theme = theme.clone();
    if native {
        host.handle().push_with::<CheckboxRow, _>(move |row, ctx| {
            row.root
                .flex_direction(flex_row())
                .align_items(align_center())
                .gap(px(8.))
                .height(px(32.));
            let events = observe(row.control.as_mut(), id);
            row.control.configure_render(
                ctx,
                &theme,
                &CheckableState::default(),
                CheckboxRenderProps {
                    native_button: true,
                    ..Default::default()
                },
                events,
            )?;
            let target = row.control.id();
            caption(ctx, row.caption.as_mut(), &theme, id, text, Some(target))
        })?;
    } else {
        host.handle()
            .push_with::<WrappedCheckbox, _>(move |row, ctx| {
                let events = observe(row.control.as_mut(), id);
                row.control.configure_render(
                    ctx,
                    &theme,
                    &CheckableState::default(),
                    CheckboxRenderProps::default(),
                    events,
                )?;
                caption(ctx, row.root.as_mut(), &theme, id, text, None)?;
                row.root.height(px(32.)).align_self(Some(align_start()));
                Ok(())
            })?;
    }
    Ok(())
}

fn append_switch(
    host: &DynChildren,
    theme: &Theme,
    id: &'static str,
    text: &'static str,
    native: bool,
) -> anyhow::Result<()> {
    let theme = theme.clone();
    host.handle().push_with::<SwitchRow, _>(move |row, ctx| {
        row.root
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.))
            .height(px(32.));
        let events = observe(row.control.as_mut(), id);
        row.control.configure_render(
            ctx,
            &theme,
            &CheckableState::default(),
            SwitchRenderProps {
                native_button: native,
                ..Default::default()
            },
            events,
        )?;
        let target = row.control.id();
        caption(ctx, row.caption.as_mut(), &theme, id, text, Some(target))
    })?;
    Ok(())
}

#[component(hierarchy:root {toggle fieldset})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    toggle: Button,
    #[child]
    fieldset: FieldSet,
}

impl WidgetInit for Scene {
    type Args<'a> = Value;

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, profile: Value) -> anyhow::Result<()> {
        let theme = Theme::new(
            if profile["mode"] == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if profile["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        theme.motion.set(MotionPolicy::Instant);
        theme.provide_text_style(ctx, self.id())?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(12.))
            .color(theme.tokens.get_val().background);
        let disabled = StateCell::new(false);
        self.fieldset
            .configure(&theme, Some(&disabled), GroupKind::Default);
        self.fieldset.width(pct(100.));
        let legend: &mut FieldLegend = self.fieldset.legend.as_mut();
        legend.configure(
            &theme,
            FieldTextProps {
                text: "Legend controls",
                custom: true,
            },
            LegendVariant::Legend,
        );
        legend.root.flex_direction(flex_column());
        legend.content.flex_direction(flex_column());
        append_checkbox(
            &legend.content,
            &theme,
            "legend-checkbox",
            "Legend checkbox",
            false,
        )?;
        append_switch(
            &legend.content,
            &theme,
            "legend-switch",
            "Legend switch",
            false,
        )?;
        append_checkbox(
            &self.fieldset.content,
            &theme,
            "checkbox",
            "Checkbox",
            false,
        )?;
        append_switch(&self.fieldset.content, &theme, "switch", "Switch", false)?;
        append_checkbox(
            &self.fieldset.content,
            &theme,
            "native-checkbox",
            "Button checkbox",
            true,
        )?;
        append_switch(
            &self.fieldset.content,
            &theme,
            "native-switch",
            "Button switch",
            true,
        )?;
        self.toggle.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Toggle fieldset",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                disabled.set(!disabled.get_val());
                Ok(())
            }),
        )?;
        self.toggle.automation_id("toggle");
        Ok(())
    }
}

async fn replay(ui: UiAutomation, profile: Value) -> anyhow::Result<()> {
    let style = profile["style"].as_str().unwrap();
    let mode = profile["mode"].as_str().unwrap();
    ui.wait_for_id("native-switch").visible().await?;
    let mut ids = BTreeMap::new();
    let mut observations = 0;
    for state in profile["states"].as_array().unwrap() {
        let phase = state["phase"].as_str().unwrap();
        if phase == "disabled" || phase == "restored" {
            ui.find_by_id("toggle").await?.click().await?;
        }
        for expected in state["observations"].as_array().unwrap() {
            let id = expected["id"].as_str().unwrap();
            let label_id = format!("{id}-label");
            let target = if phase == "direct" { id } else { &label_id };
            let target = ui.find_by_id(target).await?.snapshot().await?.bounds;
            let (cx, cy) = target.center().unwrap();
            let x = if phase == "direct" {
                cx
            } else {
                target.x + 6.0
            };
            ui.click((x, cy), MouseButton::Left).await?;
            let snapshot = ui.semantics_snapshot().await?;
            let control = snapshot.unique_node_by_automation_id(id).unwrap();
            let label = snapshot.unique_node_by_automation_id(&label_id).unwrap();
            let focus = snapshot
                .nodes
                .iter()
                .find(|node| node.focused)
                .and_then(|node| node.automation_id.as_deref())
                .unwrap_or("");
            let count = expected["changes"].as_u64().unwrap().to_string();
            anyhow::ensure!(
                control.checked == expected["checked"].as_bool()
                    && focus == expected["focus"].as_str().unwrap()
                    && control.value.as_ref() == Some(&AutomationValue::Text(count)),
                "{style}/{mode} {phase} {id}: checked={:?}, focus={focus:?}, changes={:?}, Chromium {expected}",
                control.checked,
                control.value
            );
            anyhow::ensure!(
                control.labelled_by.contains(&label.id),
                "{phase} lost Label for {id}"
            );
            anyhow::ensure!(*ids.entry(id.to_owned()).or_insert(control.id) == control.id);
            observations += 1;
        }
        ui.screenshot_full()
            .await?
            .save(format!("{OUTPUT}/native-{style}-{mode}-{phase}.png"))?;
    }
    println!(
        "{style}/{mode}: {observations} Label and direct pointer observations matched Chromium"
    );
    Ok(())
}

#[app(hierarchy:window,args:Value)]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let index = std::env::var("SHADCN_PROFILE")
        .unwrap_or_else(|_| "0".into())
        .parse::<usize>()?;
    let oracle: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/label-checkable-fieldset-browser.json"
    ))?;
    for (file, digest) in oracle["sources"].as_object().unwrap() {
        let current = format!("{:x}", Sha256::digest(std::fs::read(file)?));
        anyhow::ensure!(digest == &current, "Browser capture source changed: {file}");
    }
    let profile = oracle["profiles"]
        .get(index)
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("Unknown profile"))?;
    let captured = profile.clone();
    std::fs::create_dir_all(OUTPUT)?;
    let window = Window::new(WindowConfig {
        title: "Native Label and disabled FieldSet".into(),
        width: 460,
        height: 500,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("label-checkable-fieldset")
            .step("Replay trusted caption clicks", move |ui| {
                replay(ui, captured.clone())
            }),
    );
    AppRunner::new(Demo { window }).run(profile)
}
