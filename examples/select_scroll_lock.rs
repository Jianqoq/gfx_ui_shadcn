//! Compare Select wheel routing and document scroll locking against the browser fixture.
#[path = "support/select_fixture.rs"]
#[allow(dead_code)] // This scene uses the shared Case without the multi-case gallery.
mod fixture;
use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, ModifiersState, NamedKey},
        layout::StyleExt,
        lib::{peniko::kurbo::Affine, taffy::Overflow},
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        var::{State, StateCell},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use std::{cell::Cell, rc::Rc, time::Duration};

const ROOT: &str = "select-scroll-document";
const TRIGGER: &str = "light-scroll-trigger";
const POPUP: &str = "light-scroll-content";
const START_OFFSET: [f32; 2] = [0., 48.];
const WHEEL_PX: f32 = 40.;

fn readout(position: [f32; 2], logical: u32) -> String {
    serde_json::to_string(&(position, logical)).unwrap()
}

fn settings() -> anyhow::Result<Value> {
    let name = std::env::var("SHADCN_SELECT_SCROLL_LOCK")?;
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../tests/fixtures/select-scroll-lock-browser.json"
    ))?;
    cases
        .into_iter()
        .find(|case| case["style"] == style && case["name"] == name && case["touch"] != true)
        .ok_or_else(|| anyhow::anyhow!("unknown keyboard Select scroll-lock case {style}/{name}"))
}

#[component(hierarchy:root {document {case}})]
struct Scene {
    #[child]
    #[clip]
    root: Rect,
    #[child]
    #[view_transform]
    document: Rect,
    #[child]
    case: fixture::Case,
}

impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let spec = settings()?;
        let theme = Theme::new(
            if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
                Mode::Dark
            } else {
                Mode::Light
            },
            if spec["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        self.case.configure(
            ctx,
            &theme,
            &serde_json::json!({
                "id": "scroll", "value": "option-0", "longList": true,
                "modal": spec["modal"], "alignItemWithTrigger": spec["align"],
            }),
            "light",
        )?;
        let top = spec["top"].as_f64().unwrap_or(140.) as f32;
        self.case
            .trigger
            .position(absolute())
            .inset_left(px(100.))
            .inset_top(px(top + START_OFFSET[1]));
        let offset = Rc::new(Cell::new(START_OFFSET));
        let logical_wheels = Rc::new(Cell::new(0u32));
        let output = State::new(readout(START_OFFSET, 0));
        let translate = StateCell::new(Affine::translate((0., -f64::from(START_OFFSET[1]))));
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background)
            .overflow_x(Overflow::Clip)
            .overflow_y(Overflow::Clip)
            .automation_id(ROOT)
            .semantic_value(&output);
        self.document
            .width(px(1040.))
            .height(px(1400.))
            .translate(&translate);
        let document_offset = offset.clone();
        let logical = logical_wheels.clone();
        let document_output = output.clone();
        self.root.on_wheel(ctx, move |event| {
            let (x, y) = event.remaining_delta();
            let (dx, dy) = if x == 0. && event.event.modifiers.shift_key() {
                (y, 0.)
            } else {
                (x, y)
            };
            let [left, top] = document_offset.get();
            let next = [
                (left - dx * WHEEL_PX).clamp(0., 280.),
                (top - dy * WHEEL_PX).clamp(0., 860.),
            ];
            document_offset.set(next);
            translate.set_if_changed(Affine::translate((
                -f64::from(next[0]),
                -f64::from(next[1]),
            )));
            document_output.set_if_changed(readout(next, logical.get()));
            event.consume_delta(x, y);
            Ok(())
        });
        self.case.root.on_wheel(ctx, move |_| {
            logical_wheels.set(logical_wheels.get() + 1);
            output.set_if_changed(readout(offset.get(), logical_wheels.get()));
            Ok(())
        });
        Ok(())
    }
}

async fn readings(ui: &UiAutomation) -> anyhow::Result<([f32; 2], u32)> {
    let snapshot = ui.semantics_snapshot().await?;
    let Some(AutomationValue::Text(value)) = snapshot
        .unique_node_by_automation_id(ROOT)
        .and_then(|n| n.value.as_ref())
    else {
        anyhow::bail!("missing document scroll reading");
    };
    Ok(serde_json::from_str(value)?)
}

async fn wheel(ui: &UiAutomation, point: (f32, f32), delta: f32) -> anyhow::Result<()> {
    ui.move_mouse(point).await?;
    ui.scroll(0., delta).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    Ok(())
}

async fn compare(ui: UiAutomation, spec: Value) -> anyhow::Result<()> {
    let locked = spec["locked"] == true;
    let outside = (720., 500.);
    ui.wait_for_id(TRIGGER).visible().await?;
    ui.find_by_id(TRIGGER).await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    ui.wait_for_id(POPUP).visible().await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    // Scrolling inside the portaled list never visits the trigger's logical scrolling ancestor.
    let snapshot = ui.semantics_snapshot().await?;
    let popup = snapshot.unique_node_by_automation_id(POPUP).unwrap().bounds;
    let top = popup.y
        - snapshot
            .unique_node_by_automation_id("light-scroll-group")
            .unwrap()
            .bounds
            .y;
    let inside = (popup.x + popup.width / 2., popup.y + popup.height / 2.);
    ui.move_mouse(inside).await?;
    assert_eq!(readings(&ui).await?, (START_OFFSET, 0));
    let steps: Vec<Value> =
        serde_json::from_str(include_str!("../tests/fixtures/select-wheel.json"))?;
    let mut after_remainder = START_OFFSET;
    for step in steps {
        let [x, y]: [f32; 2] = serde_json::from_value(step["delta"].clone())?;
        let modifiers = if step["shift"] == true {
            ModifiersState::SHIFT
        } else {
            ModifiersState::empty()
        };
        ui.set_modifiers(modifiers).await?;
        ui.scroll(-x / WHEEL_PX, -y / WHEEL_PX).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let after = ui.semantics_snapshot().await?;
        let surface = after.unique_node_by_automation_id(POPUP).unwrap().bounds;
        let group = after
            .unique_node_by_automation_id("light-scroll-group")
            .unwrap()
            .bounds;
        let expected = step["list"].as_f64().unwrap() as f32;
        assert_eq!(surface.height, popup.height, "{}", step["name"]);
        assert_eq!(surface.y - group.y - top, expected, "{} list", step["name"]);
        if !locked {
            after_remainder = serde_json::from_value(step["page"].clone())?;
        }
        assert_eq!(
            readings(&ui).await?,
            (after_remainder, 0),
            "{} page and logical parent",
            step["name"]
        );
    }
    wheel(&ui, outside, -1.).await?;
    let (open_offset, _) = readings(&ui).await?;
    assert_eq!(
        open_offset == after_remainder,
        locked,
        "{} {} open document wheel",
        spec["style"],
        spec["name"]
    );

    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    ui.wait_for_id(TRIGGER).expanded(false).await?;
    wheel(&ui, outside, -1.).await?;
    assert!(
        readings(&ui).await?.0[1] > open_offset[1],
        "logical close must release the document"
    );
    println!(
        "{} {} matches Chromium document scroll lock",
        spec["style"], spec["name"]
    );
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let spec = settings()?;
    let scenario = AutomationScenario::new("native-select-scroll-lock")
        .step("Select document wheel", move |ui| compare(ui, spec.clone()));
    let window = Window::new(WindowConfig {
        title: "shadcn/ui - Select document scrolling".into(),
        width: 760,
        height: 540,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(1, scenario);
    AppRunner::new(Demo { window }).run(())
}
