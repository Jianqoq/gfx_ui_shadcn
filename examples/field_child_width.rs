//! Native fixture for the Field's ordinary, responsive and authored widths.
use gfx_ui_shadcn::{
    checkable::CheckableState,
    checkbox::{Checkbox, CheckboxProps},
    field::{
        ControlKind, Field, FieldContent, FieldGroup, FieldProps, FieldState, GroupKind,
        Orientation,
    },
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        layout::StyleExt,
        lib::taffy::Dimension,
        macros::{app, component},
        prelude::*,
        var::StateCell,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Duration};

const SIZE: (u32, u32) = (520, 234);
const STEPS: &str = include_str!("../tests/fixtures/field-child-width.json");
const IDS: &[&str] = &[
    "group",
    "responsive",
    "automatic",
    "explicit",
    "wrapper",
    "nested",
    "vertical",
    "vertical-default",
    "horizontal",
    "horizontal-default",
    "horizontal-content",
];
const FRAMES: &[&str] = &["vertical-447", "row-448", "row-checked", "return-to-column"];

#[component(hierarchy:root { group {
    responsive { automatic explicit wrapper { nested } }
    vertical { vertical_default }
    horizontal { horizontal_default horizontal_content }
} })]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    group: FieldGroup,
    #[child]
    responsive: Field,
    #[child]
    automatic: Checkbox,
    #[child]
    explicit: Checkbox,
    #[child]
    wrapper: Rect,
    #[child]
    nested: Checkbox,
    #[child]
    vertical: Field,
    #[child]
    vertical_default: Checkbox,
    #[child]
    horizontal: Field,
    #[child]
    horizontal_default: Checkbox,
    #[child]
    horizontal_content: FieldContent,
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
        let width = StateCell::new(Dimension::length(451.));
        let explicit_width = StateCell::new(Dimension::length(42.));
        self.group
            .configure(ctx, &theme, GroupKind::Default, false)?;
        self.group
            .position(absolute())
            .inset_left(px(16.))
            .inset_top(px(16.))
            .pad_left(px(4.))
            .width(&width)
            .automation_id("group");
        for (field, id, orientation) in [
            (
                self.responsive.as_mut(),
                "responsive",
                Orientation::Responsive,
            ),
            (self.vertical.as_mut(), "vertical", Orientation::Vertical),
            (
                self.horizontal.as_mut(),
                "horizontal",
                Orientation::Horizontal,
            ),
        ] {
            field.configure(
                &theme,
                &FieldState::default(),
                FieldProps {
                    orientation,
                    ..Default::default()
                },
            );
            field.automation_id(id);
        }
        self.wrapper
            .height(px(16.))
            .flex_direction(flex_row())
            .automation_id("wrapper");

        let automatic = CheckableState::default();
        let nested = CheckableState::new(true);
        self.explicit.width(&explicit_width);
        for (checkbox, id, name, state) in [
            (
                self.automatic.as_mut(),
                "automatic",
                "Automatic",
                &automatic,
            ),
            (
                self.explicit.as_mut(),
                "explicit",
                "Explicit",
                &CheckableState::default(),
            ),
            (self.nested.as_mut(), "nested", "Nested", &nested),
            (
                self.vertical_default.as_mut(),
                "vertical-default",
                "Vertical",
                &CheckableState::default(),
            ),
            (
                self.horizontal_default.as_mut(),
                "horizontal-default",
                "Horizontal",
                &CheckableState::default(),
            ),
        ] {
            checkbox.configure(
                ctx,
                &theme,
                state,
                CheckboxProps {
                    accessible_name: name,
                    ..Default::default()
                },
                Default::default(),
            )?;
            checkbox.automation_id(id);
        }
        self.horizontal_content.configure(&theme);
        self.horizontal_content
            .height(px(40.0))
            .automation_id("horizontal-content");
        self.horizontal
            .style_control(self.horizontal_default.as_mut(), ControlKind::Checkbox);

        for step in serde_json::from_str::<Vec<Value>>(STEPS)? {
            let phase = step["phase"].as_str().unwrap();
            let width = width.clone();
            let explicit_width = explicit_width.clone();
            let checked = automatic.checked.clone();
            ctx.register_command(
                self.id(),
                &Command::new(
                    format!("layout-{phase}"),
                    "Change Field width fixture",
                    move |_| {
                        width.set_if_changed(Dimension::length(
                            step["width"].as_f64().unwrap() as f32
                        ));
                        explicit_width.set_if_changed(Dimension::length(
                            step["explicit"].as_f64().unwrap() as f32,
                        ));
                        checked.set_if_changed(step["checked"].as_bool().unwrap());
                        Ok(())
                    },
                ),
            )?;
        }
        Ok(())
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let output = PathBuf::from(std::env::var_os("SHADCN_FIELD_CHILD_WIDTH_ARTIFACTS").unwrap());
    let mut states = Vec::new();
    for step in serde_json::from_str::<Vec<Value>>(STEPS)? {
        let phase = step["phase"].as_str().unwrap();
        ui.invoke_command(format!("layout-{phase}")).await?;
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let entries = IDS
            .iter()
            .map(|id| {
                let node = snapshot.unique_node_by_automation_id(id).unwrap();
                let b = node.bounds;
                json!({"id": id, "bounds": [b.x, b.y, b.width, b.height], "checked": node.checked})
            })
            .collect::<Vec<_>>();
        states.push(json!({"phase": phase, "entries": entries}));
        if FRAMES.contains(&phase) {
            ui.screenshot_logical((0, 0, SIZE.0, SIZE.1))
                .await?
                .save(output.join(format!("native-{phase}.png")))?;
        }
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
        title: "Field child width".into(),
        width: SIZE.0,
        height: SIZE.1,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("field-child-width")
            .step("Width and container transitions", capture),
    );
    AppRunner::new(App { window }).run(())
}
