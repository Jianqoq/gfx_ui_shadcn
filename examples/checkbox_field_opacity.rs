//! Capture source-dependent Checkbox group opacity in a native DX12 window.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    checkable::CheckableState,
    checkbox::{Checkbox, CheckboxProps},
    field::{
        Field, FieldProps, FieldSet, FieldState, FieldTextProps, GroupKind, LegendVariant,
        Orientation,
    },
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        var::StateCell,
    },
    input::{Input, InputState},
    style::Style,
    switch::{Switch, SwitchProps},
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::json;
use std::{path::PathBuf, time::Duration};

const IDS: [&str; 5] = ["standalone", "field-a", "field-b", "legend", "body"];
const PHASES: [&str; 7] = [
    "initial", "checkbox", "switch", "button", "input", "fieldset", "restored",
];

#[component(hierarchy:root {standalone field {a b switch button input} set next})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    standalone: Checkbox,
    #[child]
    field: Field,
    #[child]
    a: Checkbox,
    #[child]
    b: Checkbox,
    #[child]
    switch: Switch,
    #[child]
    button: Button,
    #[child]
    input: Input,
    #[child]
    set: FieldSet,
    #[child]
    next: Button,
}

#[component(hierarchy:field {check})]
struct ScopedCheck {
    #[child]
    field: Field,
    #[child]
    check: Checkbox,
}

fn theme() -> Theme {
    let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        Style::Vega
    } else {
        Style::Nova
    };
    let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
        Mode::Dark
    } else {
        Mode::Light
    };
    Theme::new(mode, style)
}

fn at(widget: &mut impl StyleExt, x: f32, y: f32) {
    widget
        .position(absolute())
        .inset_left(px(x))
        .inset_top(px(y));
}

fn checkbox(
    widget: &mut Box<Checkbox>,
    ctx: &mut BuildContext,
    theme: &Theme,
    id: &str,
    disabled: &StateCell<bool>,
) -> anyhow::Result<()> {
    let mut state = CheckableState::new(true);
    state.disabled = disabled.clone();
    widget.configure(
        ctx,
        theme,
        &state,
        CheckboxProps {
            accessible_name: id,
            ..Default::default()
        },
        Default::default(),
    )?;
    widget.automation_id(id);
    Ok(())
}

fn field(widget: &mut Field, theme: &Theme, aria_disabled: bool) {
    let state = FieldState {
        disabled: StateCell::new(aria_disabled),
        ..Default::default()
    };
    widget.configure(
        theme,
        &state,
        FieldProps {
            orientation: Orientation::Horizontal,
            ..Default::default()
        },
    );
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let theme = theme();
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;
        let gates: [StateCell<bool>; 5] = std::array::from_fn(|_| StateCell::default());
        checkbox(
            &mut self.standalone,
            ctx,
            &theme,
            "standalone",
            &StateCell::new(true),
        )?;
        at(self.standalone.as_mut(), 20., 15.);
        field(self.field.as_mut(), &theme, true);
        at(self.field.as_mut(), 16., 48.);
        self.field.width(px(288.)).height(px(36.));
        checkbox(&mut self.a, ctx, &theme, "field-a", &StateCell::default())?;
        checkbox(&mut self.b, ctx, &theme, "field-b", &gates[0])?;
        at(self.a.as_mut(), 4., 7.);
        at(self.b.as_mut(), 44., 7.);
        let mut switch = CheckableState::new(true);
        switch.disabled = gates[1].clone();
        self.switch.configure(
            ctx,
            &theme,
            &switch,
            SwitchProps {
                accessible_name: "Field switch",
                ..Default::default()
            },
            Default::default(),
        )?;
        at(self.switch.as_mut(), 85., 7.);
        self.button.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Action",
                disabled: Some(&gates[2]),
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        at(self.button.as_mut(), 131., 0.);
        let input = InputState {
            disabled: gates[3].clone(),
            ..InputState::default()
        };
        self.input
            .configure(ctx, &theme, &input, Default::default(), Default::default())?;
        at(self.input.as_mut(), 213., 0.);
        self.input.width(px(69.));

        self.set
            .configure(&theme, Some(&gates[4]), GroupKind::Default);
        at(self.set.as_mut(), 20., 101.);
        self.set.width(px(200.)).height(px(53.));
        self.set.legend.configure(
            &theme,
            FieldTextProps {
                custom: true,
                ..Default::default()
            },
            LegendVariant::Legend,
        );
        for (id, children) in [
            ("legend", self.set.legend.content.handle()),
            ("body", self.set.content.handle()),
        ] {
            let theme = theme.clone();
            children.push_with::<ScopedCheck, _>(move |part, ctx| {
                field(part.field.as_mut(), &theme, false);
                part.field.width(px(64.)).height(px(16.));
                checkbox(&mut part.check, ctx, &theme, id, &StateCell::default())?;
                Ok(())
            })?;
        }
        let phase = StateCell::new(0);
        self.next.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Next",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                let step = phase.get_val() + 1;
                phase.set(step);
                for (index, gate) in gates.iter().enumerate() {
                    gate.set(step == index + 1);
                }
                Ok(())
            }),
        )?;
        self.next.automation_id("next");
        at(self.next.as_mut(), 234., 142.);
        Ok(())
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let directory = PathBuf::from(std::env::var_os("SHADCN_CHECKBOX_FIELD_ARTIFACTS").unwrap());
    ui.wait_for_id("body").visible().await?;
    let mut states = Vec::new();
    for (index, phase) in PHASES.into_iter().enumerate() {
        if index > 0 {
            ui.find_by_id("next").await?.click().await?;
        }
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let bounds = IDS.map(|id| {
            let b = snapshot.unique_node_by_automation_id(id).unwrap().bounds;
            [b.x, b.y, b.width, b.height]
        });
        states.push(json!({ "phase": phase, "bounds": bounds }));
        ui.screenshot_logical((0, 0, 320, 192))
            .await?
            .save(directory.join(format!("native-{phase}.png")))?;
    }
    std::fs::write(
        directory.join("native.json"),
        serde_json::to_vec_pretty(&states)?,
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Checkbox Field opacity".into(),
        width: 320,
        height: 192,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("checkbox-field-opacity").step("disabled source groups", capture),
    );
    AppRunner::new(Demo { window }).run(())
}
