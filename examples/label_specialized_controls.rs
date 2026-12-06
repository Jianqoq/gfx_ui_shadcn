//! Physical Label clicks and continuing keyboard input against the pinned browser capture.
use anyhow::Context;
use gfx_ui_shadcn::{
    checkable::ChangeDecision,
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect},
        errors::Result,
        ids::ElementId,
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationSnapshot, AutomationValue, SemanticRole},
        var::StateCell,
    },
    input_otp::{
        InputOTP, InputOTPEvents, InputOTPGroup, InputOTPProps, InputOTPSlot, InputOTPSlotProps,
        InputOTPState,
    },
    label::{Label, LabelProps},
    radio_group::{
        RadioGroup, RadioGroupEvents, RadioGroupItem, RadioGroupItemProps, RadioGroupItemState,
        RadioGroupProps, RadioGroupState,
    },
    slider::{Slider, SliderEvents, SliderProps, SliderState, SliderValue},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;

fn caption(
    ctx: &mut BuildContext,
    theme: &Theme,
    label: &mut Label,
    id: &str,
    target: Option<ElementId>,
) -> Result<()> {
    label.configure(
        ctx,
        theme,
        LabelProps {
            text: id,
            target,
            has_custom_content: target.is_none(),
            ..Default::default()
        },
    )?;
    label.automation_id(format!("label-{id}"));
    label.text.automation_id(format!("caption-{id}"));
    Ok(())
}

trait Control: Widget + StyleExt + 'static {
    fn configure_fixture(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        id: &str,
        readout: &mut Rect,
    ) -> Result<ElementId>;
}

#[component(hierarchy:group {first second})]
struct RadioBody {
    #[child]
    group: RadioGroup<String>,
    #[child]
    first: RadioGroupItem<String>,
    #[child]
    second: RadioGroupItem<String>,
}

impl Control for RadioBody {
    fn configure_fixture(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        id: &str,
        readout: &mut Rect,
    ) -> Result<ElementId> {
        let state = RadioGroupState::new(Some("second".to_owned()));
        let count = StateCell::new(0.);
        let changes = count.clone();
        self.group.configure(
            ctx,
            theme,
            &state,
            RadioGroupProps::default(),
            RadioGroupEvents::new(move |_, _| {
                changes.set(changes.get_val() + 1.);
                Ok(ChangeDecision::Accept)
            }),
        )?;
        // The automation readout is outside the Label's name computation.
        readout
            .width(px(1.))
            .height(px(1.))
            .automation_id(format!("count-{id}"))
            .semantic_value(&count);
        self.group
            .root
            .width(px(56.))
            .flex_shrink(0.)
            .flex_direction(flex_row())
            .gap(px(8.));
        let group = self.group.context();
        let flags = RadioGroupItemState::default();
        flags.disabled.set(id == "radio-disabled");
        flags.read_only.set(id == "radio-readonly");
        let mut first = RadioGroupItemProps::new("first".to_owned());
        first.group = Some(&group);
        first.native_button = id == "radio-native";
        self.first.configure(ctx, theme, &flags, first)?;
        self.first.automation_id(id);
        let mut second = RadioGroupItemProps::new("second".to_owned());
        second.group = Some(&group);
        second.accessible_name = Some("Second option");
        self.second
            .configure(ctx, theme, &RadioGroupItemState::default(), second)?;
        Ok(self.first.id())
    }
}

impl Control for Slider {
    fn configure_fixture(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        id: &str,
        _: &mut Rect,
    ) -> Result<ElementId> {
        self.configure(
            ctx,
            theme,
            &SliderState::new(SliderValue::Array(vec![25., 80.])),
            SliderProps::default(),
            SliderEvents::default(),
        )?;
        self.automation_id(id).width(px(176.)).flex_shrink(0.);
        Ok(self.id())
    }
}

#[component(hierarchy:otp {group {a b c d}})]
struct OtpBody {
    #[child]
    otp: InputOTP,
    #[child]
    group: InputOTPGroup,
    #[child]
    a: InputOTPSlot,
    #[child]
    b: InputOTPSlot,
    #[child]
    c: InputOTPSlot,
    #[child]
    d: InputOTPSlot,
}

impl Control for OtpBody {
    fn configure_fixture(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        id: &str,
        _: &mut Rect,
    ) -> Result<ElementId> {
        self.otp.configure(
            ctx,
            theme,
            &InputOTPState::default(),
            InputOTPProps {
                max_length: 4,
                ..Default::default()
            },
            InputOTPEvents::default(),
        )?;
        self.otp.automation_id(id);
        self.group.configure(ctx, theme)?;
        let editor = self.otp.context();
        for (index, slot) in [&mut self.a, &mut self.b, &mut self.c, &mut self.d]
            .into_iter()
            .enumerate()
        {
            slot.configure(
                ctx,
                theme,
                &editor,
                InputOTPSlotProps {
                    index,
                    ..Default::default()
                },
            )?;
        }
        Ok(self.otp.id())
    }
}

#[component(hierarchy:root {label control readout})]
struct Explicit<C: Control> {
    #[child]
    root: Rect,
    #[child]
    label: Label,
    #[child]
    control: C,
    #[child]
    readout: Rect,
}
impl<C: Control> Explicit<C> {
    fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme, id: &str) -> Result<()> {
        self.root
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.));
        let target = self
            .control
            .configure_fixture(ctx, theme, id, self.readout.as_mut())?;
        caption(ctx, theme, self.label.as_mut(), id, Some(target))
    }
}

#[component(hierarchy:root {label {control} readout})]
struct Implicit<C: Control> {
    #[child]
    root: Rect,
    #[child]
    label: Label,
    #[child]
    control: C,
    #[child]
    readout: Rect,
}
impl<C: Control> Implicit<C> {
    fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme, id: &str) -> Result<()> {
        self.root
            .flex_direction(flex_row())
            .align_items(align_center());
        self.control
            .configure_fixture(ctx, theme, id, self.readout.as_mut())?;
        caption(ctx, theme, self.label.as_mut(), id, None)
    }
}

#[component(hierarchy:root {rows})]
struct Fixture {
    #[child]
    root: Rect,
    #[child]
    rows: DynChildren,
}

impl WidgetInit for Fixture {
    type Args<'a> = Theme;
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, theme: Theme) -> anyhow::Result<()> {
        if std::env::var_os("SHADCN_CAPTURE").is_some() {
            theme.motion.set(MotionPolicy::Instant);
        }
        let tokens = theme.tokens.get_val();
        self.root
            .color(tokens.background)
            .pad(px(24.))
            .width(pct(100.))
            .height(pct(100.));
        self.rows
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(12.));
        theme.provide_text_style(ctx, self.id())?;
        let rows = self.rows.handle();
        let skin = theme.clone();
        rows.push_with::<Explicit<RadioBody>, _>(move |row, ctx| {
            row.configure(ctx, &skin, "radio-explicit")
        })?;
        let skin = theme.clone();
        rows.push_with::<Implicit<RadioBody>, _>(move |row, ctx| {
            row.configure(ctx, &skin, "radio-implicit")
        })?;
        for id in ["radio-disabled", "radio-readonly", "radio-native"] {
            let skin = theme.clone();
            rows.push_with::<Explicit<RadioBody>, _>(move |row, ctx| {
                row.configure(ctx, &skin, id)
            })?;
        }
        let skin = theme.clone();
        rows.push_with::<Explicit<Slider>, _>(move |row, ctx| {
            row.configure(ctx, &skin, "range-explicit")
        })?;
        let skin = theme.clone();
        rows.push_with::<Implicit<Slider>, _>(move |row, ctx| {
            row.configure(ctx, &skin, "range-implicit")
        })?;
        let skin = theme.clone();
        rows.push_with::<Explicit<OtpBody>, _>(move |row, ctx| {
            row.configure(ctx, &skin, "otp-explicit")
        })?;
        rows.push_with::<Implicit<OtpBody>, _>(move |row, ctx| {
            row.configure(ctx, &theme, "otp-implicit")
        })?;
        Ok(())
    }
}

fn appearance() -> (String, String, Theme) {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let theme = Theme::new(
        if mode == "dark" {
            Mode::Dark
        } else {
            Mode::Light
        },
        if style == "vega" {
            Style::Vega
        } else {
            Style::Nova
        },
    );
    (style, mode, theme)
}

fn read(snapshot: &AutomationSnapshot, id: &str, kind: &str) -> anyhow::Result<(bool, Value)> {
    let owner = snapshot
        .unique_node_by_automation_id(id)
        .with_context(|| format!("missing control {id}"))?;
    let label_id = format!("label-{id}");
    let label = snapshot
        .unique_node_by_automation_id(&label_id)
        .with_context(|| format!("missing {label_id}"))?;
    let control = if kind == "range" {
        snapshot
            .nodes
            .iter()
            .find(|node| node.role == SemanticRole::Slider && node.parent == Some(owner.id))
            .ok_or_else(|| anyhow::anyhow!("missing first range for {id}"))?
    } else {
        owner
    };
    let (value, changes) = match kind {
        "radio" => {
            let group_id = format!("count-{id}");
            let group = snapshot
                .unique_node_by_automation_id(&group_id)
                .with_context(|| format!("missing {group_id}"))?;
            let Some(AutomationValue::Number(count)) = group.value else {
                anyhow::bail!("missing {id} change count");
            };
            (json!(control.checked), count as u64)
        }
        "range" => {
            let Some(AutomationValue::Number(value)) = control.value else {
                anyhow::bail!("missing range value for {id}");
            };
            (json!(value.to_string()), 0)
        }
        "otp" => {
            let Some(AutomationValue::Text(value)) = &control.value else {
                anyhow::bail!("missing OTP value for {id}");
            };
            (json!(value), 0)
        }
        _ => anyhow::bail!("Unknown fixture control {kind}"),
    };
    Ok((
        control.labelled_by.contains(&label.id),
        json!({"focused": control.focused, "value": value, "changes": changes}),
    ))
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = appearance();
    let bytes = std::fs::read("tests/fixtures/label-specialized-controls-browser.json")?;
    let oracle: Value = serde_json::from_slice(&bytes)?;
    let profile = oracle["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|profile| profile["style"] == style && profile["mode"] == mode)
        .ok_or_else(|| anyhow::anyhow!("Missing Chromium profile"))?;
    let timeout = Duration::from_secs(5);
    ui.wait_until_idle(timeout).await?;
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-label-specialized-controls-{style}-{mode}.png"
    ))?;
    let mut otp_layout = Vec::new();
    let snapshot = ui.semantics_snapshot().await?;
    for expected in profile["otp_layout"]
        .as_array()
        .context("missing OTP geometry")?
    {
        let id = expected["id"].as_str().context("missing OTP geometry ID")?;
        let caption_id = format!("caption-{id}");
        let caption = snapshot
            .unique_node_by_automation_id(&caption_id)
            .with_context(|| format!("missing {caption_id}"))?
            .bounds;
        let input = snapshot
            .unique_node_by_automation_id(id)
            .with_context(|| format!("missing {id}"))?
            .bounds;
        let gap = input.x - (caption.x + caption.width);
        for (key, actual) in [
            ("gap", gap),
            ("width", input.width),
            ("height", input.height),
        ] {
            let reference = expected[key].as_f64().context("invalid OTP geometry")?;
            anyhow::ensure!(
                (f64::from(actual) - reference).abs() < 0.05,
                "{id} {key}: {actual} vs {reference}"
            );
        }
        otp_layout.push(json!({"id":id, "gap":gap, "width":input.width, "height":input.height}));
    }
    let mut phases = Vec::new();
    for phase in profile["phases"].as_array().unwrap() {
        let id = phase["id"].as_str().unwrap();
        let kind = phase["kind"].as_str().unwrap();
        let (labelable, before) = read(&ui.semantics_snapshot().await?, id, kind)?;
        let area = ui
            .find_by_id(format!("caption-{id}"))
            .await?
            .snapshot()
            .await?
            .bounds;
        let point = area
            .center()
            .ok_or_else(|| anyhow::anyhow!("missing {id} caption bounds"))?;
        ui.click(point, MouseButton::Left).await?;
        ui.wait_until_idle(timeout).await?;
        let (_, click) = read(&ui.semantics_snapshot().await?, id, kind)?;
        if kind == "radio" {
            ui.click(point, MouseButton::Left).await?;
        } else if click["focused"] == true {
            if kind == "range" {
                ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
            } else {
                ui.type_text("7").await?;
            }
        }
        ui.wait_until_idle(timeout).await?;
        let (_, after) = read(&ui.semantics_snapshot().await?, id, kind)?;
        phases.push(json!({"id":id, "kind":kind, "labelable":labelable, "before":before, "click":click, "after":after}));
    }
    std::fs::write(
        format!("artifacts/native-label-specialized-controls-{style}-{mode}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style, "mode":mode, "phases":phases, "otp_layout":otp_layout,
            "reference_sha256":format!("{:x}",Sha256::digest(&bytes))}),
        )?,
    )?;
    for (actual, expected) in phases.iter().zip(profile["phases"].as_array().unwrap()) {
        anyhow::ensure!(actual == expected, "actual {actual} expected {expected}");
    }
    Ok(())
}

#[app(hierarchy:window,args:Theme)]
struct Demo {
    window: Window<Fixture>,
}

fn main() -> anyhow::Result<()> {
    let (_, _, theme) = appearance();
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui — Label and specialized controls".into(),
        width: 560,
        height: 470,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-label-specialized-controls")
                .step("Caption click and keyboard continuation", capture),
        );
    }
    AppRunner::new(Demo { window }).run(theme)
}
