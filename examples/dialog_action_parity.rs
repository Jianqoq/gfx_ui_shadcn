//! Exercise authored action ordering on the native dialog trigger and close control.
use anyhow::Context;
use gfx_ui_shadcn::{
    button::{
        Button, ButtonContent, ButtonLayout, ButtonProps, ButtonRender, ButtonRenderProps,
        ButtonSize, ButtonStyle, ButtonStyleHandle, ButtonVisualState, ControlColors,
    },
    checkable::ChangeDecision,
    dialog::{
        Dialog, DialogAction, DialogActionEvents, DialogButton, DialogButtonProps, DialogClose,
        DialogContext, DialogEvents, DialogModal, DialogProps, DialogState, DialogTitle,
        DialogTrigger,
    },
    gfx_ui::{
        Color,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit, WidgetTraceNode},
        elements::{DynChildren, Rect, Text},
        input::{Key, MouseButton, NamedKey},
        interaction::keyboard::input::KeyInput,
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationValue, SemanticRole},
        var::{State, StateCell},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use std::time::Duration;

#[component(hierarchy:root {dialog trigger})]
struct Case<W: FixtureAction> {
    #[child]
    root: Rect,
    #[child]
    dialog: Dialog,
    #[child]
    trigger: DialogTrigger<W>,
}

#[component(hierarchy:root {title close})]
struct Body<W: FixtureAction> {
    #[child]
    root: Rect,
    #[child]
    title: DialogTitle,
    #[child]
    close: DialogClose<W>,
}

struct ArchiveStyle;

impl ButtonStyle for ArchiveStyle {
    fn metrics(&self, _: ButtonSize, mut base: ButtonLayout) -> ButtonLayout {
        base.height = 42.;
        base.padding_left = 32.;
        base.padding_right = 32.;
        base
    }
    fn colors(&self, state: ButtonVisualState, mut base: ControlColors) -> ControlColors {
        base.foreground = Color::WHITE;
        base.background = if state.expanded {
            Color::rgba(106, 65, 167, 1.)
        } else {
            Color::rgba(19, 101, 142, 1.)
        };
        base
    }
}

trait FixtureAction: DialogAction + WidgetTraceNode {
    fn props<'a>(label: &'a str, style: Option<&'a ButtonStyleHandle>) -> Self::Props<'a>;
    fn content(&self) -> Option<&DynChildren> {
        None
    }
    const COMPOSED: bool = false;
}

impl FixtureAction for DialogButton {
    fn props<'a>(label: &'a str, _: Option<&'a ButtonStyleHandle>) -> Self::Props<'a> {
        DialogButtonProps {
            label,
            ..Default::default()
        }
    }
}

fn observe_render<W: FixtureAction>(
    root: &mut W,
    ctx: &mut BuildContext,
    log: &State<String>,
    id: &'static str,
) {
    if !W::COMPOSED {
        return;
    }
    let log = log.clone();
    let event_name = format!("render-{id}");
    root.on_activated(ctx, move |_| {
        record(&log, &event_name);
        Ok(())
    });
}

impl FixtureAction for Button {
    const COMPOSED: bool = true;

    fn props<'a>(label: &'a str, style: Option<&'a ButtonStyleHandle>) -> Self::Props<'a> {
        ButtonProps {
            label,
            style,
            ..Default::default()
        }
    }
}

impl FixtureAction for ButtonContent {
    const COMPOSED: bool = true;

    fn props<'a>(_: &'a str, style: Option<&'a ButtonStyleHandle>) -> Self::Props<'a> {
        ButtonProps {
            style,
            ..Default::default()
        }
    }

    fn content(&self) -> Option<&DynChildren> {
        Some(&self.content)
    }
}

impl FixtureAction for ButtonRender {
    fn props<'a>(label: &'a str, style: Option<&'a ButtonStyleHandle>) -> Self::Props<'a> {
        ButtonRenderProps {
            button: ButtonProps {
                style,
                native_button: false,
                accessible_name: Some(label),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    fn content(&self) -> Option<&DynChildren> {
        assert_eq!(self.id(), self.root.id());
        Some(&self.root)
    }
}

fn author(
    root: &mut impl FixtureAction,
    ctx: &mut BuildContext,
    log: &State<String>,
    id: &'static str,
    label: &'static str,
    attempted: StateCell<bool>,
) -> anyhow::Result<()> {
    if let Some(content) = root.content() {
        content.handle().push_with::<Text, _>(move |text, _| {
            text.text(label.to_owned())
                .font_size(14.)
                .line_height(20.)
                .automation_id(format!("{id}-caption"));
            Ok(())
        })?;
    }
    root.automation_id(id);
    let log = log.clone();
    let event_name = format!("authored-{id}");
    root.on_activated(ctx, move |event| {
        record(&log, &event_name);
        if !attempted.get_val() {
            attempted.set(true);
            event.prevent_component_action();
        }
        Ok(())
    });
    Ok(())
}

fn record(log: &State<String>, item: &str) {
    let mut next = log.get_ref().clone();
    if !next.is_empty() {
        next.push(',');
    }
    next.push_str(item);
    log.set(next);
}

fn action(log: &State<String>, label: &'static str) -> DialogActionEvents {
    let log = log.clone();
    DialogActionEvents::new(move |_| {
        record(&log, label);
        Ok(ChangeDecision::Accept)
    })
}

impl<W: FixtureAction> Body<W> {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        dialog: &DialogContext,
        log: &State<String>,
        close_attempted: StateCell<bool>,
        style: Option<&ButtonStyleHandle>,
    ) -> anyhow::Result<()> {
        self.root.flex_direction(flex_column()).gap(px(12.));
        self.title
            .configure_in(ctx, theme, "Archive file", dialog)?;
        dialog
            .popup_semantics()
            .context("mounted dialog")?
            .set_automation_id("popup".to_owned());
        let label = "Close archive";
        observe_render(self.close.root.as_mut(), ctx, log, "close");
        self.close.configure(
            ctx,
            theme,
            dialog,
            W::props(label, None),
            action(log, "retired-close"),
        )?;
        self.close.configure(
            ctx,
            theme,
            dialog,
            W::props(label, style),
            DialogActionEvents::default(),
        )?;
        author(
            self.close.root.as_mut(),
            ctx,
            log,
            "close",
            label,
            close_attempted,
        )
    }
}

impl<W: FixtureAction> WidgetInit for Case<W> {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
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
        let theme = Theme::new(mode, style);
        theme.motion.set(MotionPolicy::Instant);
        let log = State::new(String::new());
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .align_items(align_start())
            .pad(px(24.))
            .color(theme.tokens.get_val().background)
            .automation_id("action-log")
            .semantic_value(&log);
        theme.provide_text_style(ctx, self.id())?;
        let open = StateCell::new(false);
        let state = DialogState::controlled(open.clone());
        state.modal.set(DialogModal::NonModal);
        let body_theme = theme.clone();
        let body_log = log.clone();
        let changes = log.clone();
        let close_attempted = StateCell::new(false);
        let custom = std::env::var_os("SHADCN_DIALOG_CUSTOM_STYLE")
            .map(|_| ButtonStyleHandle::new(ArchiveStyle));
        let close_style = custom.clone();
        self.dialog.configure::<Body<W>, _>(
            ctx,
            &theme,
            &state,
            DialogProps {
                show_close_button: false,
                ..Default::default()
            },
            DialogEvents::new(move |next, _| {
                record(&changes, if next { "trigger" } else { "close" });
                open.set(next);
                Ok(())
            }),
            move |body, ctx, dialog| {
                body.configure(
                    ctx,
                    &body_theme,
                    dialog,
                    &body_log,
                    close_attempted.clone(),
                    close_style.as_ref(),
                )?;
                Ok(())
            },
        )?;
        let dialog = self.dialog.context();
        let label = "Archive file";
        observe_render(self.trigger.root.as_mut(), ctx, &log, "trigger");
        self.trigger.configure(
            ctx,
            &theme,
            &dialog,
            W::props(label, None),
            None,
            action(&log, "retired-trigger"),
        )?;
        self.trigger.configure(
            ctx,
            &theme,
            &dialog,
            W::props(label, custom.as_ref()),
            None,
            DialogActionEvents::default(),
        )?;
        author(
            self.trigger.root.as_mut(),
            ctx,
            &log,
            "trigger",
            label,
            StateCell::new(false),
        )
    }
}

async fn expect(ui: &UiAutomation, phase: &Value, paint: &Value) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let tree = ui.semantics_snapshot().await?;
    let actions = tree
        .unique_node_by_automation_id("action-log")
        .context("action log")?;
    let action = phase["action"].as_str().context("browser action")?;
    let log = phase["log"].as_str().context("browser action log")?;
    anyhow::ensure!(
        actions.value == Some(AutomationValue::Text(log.to_owned())),
        "{}: expected {}, got {:?}",
        action,
        log,
        actions.value
    );
    let focus = tree
        .nodes
        .iter()
        .find(|node| node.focused)
        .and_then(|node| node.automation_id.as_deref());
    let expected_focus = phase["focused"].as_str();
    assert_eq!(focus, expected_focus, "{action}");
    let trigger = tree
        .unique_node_by_automation_id("trigger")
        .context("trigger")?;
    let popup = tree.unique_node_by_automation_id("popup");
    assert_eq!(trigger.expanded, phase["open"].as_bool(), "{action}");
    assert_eq!(trigger.role, SemanticRole::Button);
    assert_eq!(phase["trigger"]["role"], "button");
    if phase["trigger"]["controlsPopup"].as_bool() == Some(true) {
        let popup = popup.context("controlled popup")?;
        assert_eq!(popup.role, SemanticRole::Dialog);
        assert_eq!(trigger.controls, [popup.id]);
    } else {
        assert!(trigger.controls.is_empty());
    }
    let close = tree.unique_node_by_automation_id("close");
    assert_eq!(close.is_some(), phase["close"].is_object(), "{action}");
    if let Some(native) = close {
        assert_eq!(native.role, SemanticRole::Button);
        assert_eq!(phase["close"]["role"], "button");
    }
    if !paint.is_null() {
        let expected = &paint[if popup.is_some() { "open" } else { "closed" }];
        for (id, node) in [("trigger", Some(trigger)), ("close", close)] {
            let Some(node) = node else { continue };
            let b = node.bounds;
            assert_eq!(
                f64::from(b.height),
                expected[id]["height"].as_f64().unwrap(),
                "{action} {id}"
            );
            let pixel = ui
                .screenshot_logical((
                    (b.x + 16.).round() as u32,
                    (b.y + b.height * 0.5).round() as u32,
                    1,
                    1,
                ))
                .await?;
            for (channel, actual) in pixel.rgba8()[..3].iter().enumerate() {
                let target = expected[id]["pixel"][channel].as_u64().unwrap() as u8;
                anyhow::ensure!(
                    actual.abs_diff(target) <= 2,
                    "{action} {id} fill {:?} vs Chromium {}",
                    pixel.rgba8(),
                    expected[id]["pixel"]
                );
            }
        }
    }
    Ok(())
}

async fn click(ui: &UiAutomation, id: &str, authored: bool) -> anyhow::Result<()> {
    if authored {
        let caption = format!("{id}-caption");
        ui.wait_for_id(&caption).visible().await?;
        let caption = ui.find_by_id(caption).await?.snapshot().await?;
        let center = caption.bounds.center().context("authored caption bounds")?;
        ui.click(center, MouseButton::Left).await?;
    } else {
        ui.find_by_id(id).await?.click().await?;
    }
    Ok(())
}

async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let kind = std::env::var("SHADCN_DIALOG_ACTION_KIND").unwrap_or_else(|_| "stock".into());
    let oracle: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/dialog-action-parity-browser.json"
    ))?;
    let report = &oracle["reports"][&kind];
    let custom = std::env::var_os("SHADCN_DIALOG_CUSTOM_STYLE").is_some();
    let variant = if custom { &report["custom"] } else { report };
    let paint = &variant["paint"];
    anyhow::ensure!(
        !custom || paint.is_object(),
        "missing authored paint for {kind}"
    );
    let profile = format!("{style}/{mode}");
    anyhow::ensure!(
        variant["profiles"]
            .as_array()
            .context("browser profiles")?
            .iter()
            .any(|name| name == &profile),
        "missing browser profile for {profile}/{kind}"
    );
    let phases = report["phases"].as_array().context("browser phases")?;
    let [
        veto_open,
        open,
        close_pressed,
        veto_close,
        close,
        trigger_pressed,
        reopen,
        keyboard_close,
    ] = phases.as_slice()
    else {
        anyhow::bail!("expected eight browser action phases");
    };
    let captions = matches!(kind.as_str(), "rendered" | "content");
    ui.wait_for_id("trigger").visible().await?;
    click(&ui, "trigger", captions).await?;
    expect(&ui, veto_open, paint).await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.wait_for_id("close").visible().await?;
    expect(&ui, open, paint).await?;
    ui.key(KeyInput::pressed(Key::Named(NamedKey::Space)))
        .await?;
    expect(&ui, close_pressed, paint).await?;
    ui.key(KeyInput::released(Key::Named(NamedKey::Space)))
        .await?;
    expect(&ui, veto_close, paint).await?;
    click(&ui, "close", captions).await?;
    ui.wait_for_id_absent("close").await?;
    expect(&ui, close, paint).await?;
    ui.key(KeyInput::pressed(Key::Named(NamedKey::Space)))
        .await?;
    expect(&ui, trigger_pressed, paint).await?;
    ui.key(KeyInput::released(Key::Named(NamedKey::Space)))
        .await?;
    ui.wait_for_id("close").visible().await?;
    expect(&ui, reopen, paint).await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.wait_for_id_absent("close").await?;
    expect(&ui, keyboard_close, paint).await?;
    println!("{style} {mode} {kind}: eight Dialog action phases match Chromium");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct StockDemo {
    window: Window<Case<DialogButton>>,
}

#[app(hierarchy:window,args:())]
struct RenderedDemo {
    window: Window<Case<ButtonRender>>,
}

#[app(hierarchy:window,args:())]
struct ButtonDemo {
    window: Window<Case<Button>>,
}

#[app(hierarchy:window,args:())]
struct ContentDemo {
    window: Window<Case<ButtonContent>>,
}

fn window<W: FixtureAction>() -> Window<Case<W>> {
    let mut window = Window::new(WindowConfig {
        title: "Dialog action parity".into(),
        width: 540,
        height: 360,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        default_font: Some(FONT_FAMILY),
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("dialog-action-parity")
                .step("Authored activation and fresh callbacks", run),
        );
    }
    window
}

fn main() -> anyhow::Result<()> {
    match std::env::var("SHADCN_DIALOG_ACTION_KIND").as_deref() {
        Ok("button") => AppRunner::new(ButtonDemo { window: window() }).run(()),
        Ok("content") => AppRunner::new(ContentDemo { window: window() }).run(()),
        Ok("rendered") => AppRunner::new(RenderedDemo { window: window() }).run(()),
        Ok("stock") | Err(_) => AppRunner::new(StockDemo { window: window() }).run(()),
        Ok(other) => anyhow::bail!("unknown Dialog action kind {other}"),
    }
}
