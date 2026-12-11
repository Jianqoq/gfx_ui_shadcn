//! Real-window SelectTrigger input, focus and render-element acceptance.
#[path = "support/select_enter_modifiers.rs"]
mod enter_modifiers;
#[path = "select_trigger_availability/space.rs"]
mod space;
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::{DynChildren, Rect},
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::AutomationSnapshot,
        var::StateCell,
    },
    select::{
        Select, SelectContentProps, SelectEvents, SelectItem, SelectItemProps, SelectSelection,
        SelectState, SelectTrigger, SelectTriggerProps, SelectValue,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::time::Duration;

fn parameters() -> (String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
    )
}

fn native_button() -> bool {
    std::env::var("SHADCN_SELECT_NATIVE").as_deref() == Ok("1")
}

#[component(hierarchy:root {before select trigger after})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    before: Button,
    #[child]
    select: Select,
    #[child]
    trigger: SelectTrigger<String, SelectValue>,
    #[child]
    after: Button,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode) = parameters();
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
        theme.motion.set(MotionPolicy::Instant);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .gap(px(16.))
            .flex_direction(flex_row())
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.id())?;
        for (button, id, label) in [
            (&mut self.before, "before", "Before"),
            (&mut self.after, "after", "After"),
        ] {
            button.configure(
                ctx,
                &theme,
                ButtonProps {
                    label,
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            button.automation_id(id);
        }

        let state = SelectState::single_with(Some("b".to_owned()), |value| {
            if value == "g" {
                "Green Apple"
            } else {
                "Banana"
            }
            .into()
        });
        state.modal.set(false);
        self.select
            .configure(ctx, &state, SelectEvents::default())?;
        let owner = self.select.context();
        let disabled = StateCell::new(!native_button());
        self.trigger.configure_with_style(
            ctx,
            &theme,
            &owner,
            SelectTriggerProps {
                native_button: native_button(),
                disabled: Some(&disabled),
                accessible_name: Some("Fruit"),
                ..Default::default()
            },
            space::PressPaint,
        )?;
        self.trigger.width(px(140.)).automation_id("subject");
        self.trigger.content_mut().configure(ctx, &owner, "")?;
        let item_theme = theme.clone();
        self.select.set_content::<DynChildren, _>(
            ctx,
            &theme,
            SelectContentProps {
                align_item_with_trigger: false,
                viewport: Some(StateCell::new((500., 180.))),
                ..Default::default()
            },
            move |popup, _ctx, owner| {
                popup.automation_id("popup");
                for (value, label) in [("b", "Banana"), ("g", "Green Apple")] {
                    let owner = owner.clone();
                    let theme = item_theme.clone();
                    popup
                        .body_mut()
                        .handle()
                        .push_with::<SelectItem, _>(move |item, ctx| {
                            item.configure(
                                ctx,
                                &theme,
                                &owner,
                                SelectItemProps::new(value.to_owned(), label),
                            )
                        })
                        .map_err(anyhow::Error::new)?;
                }
                Ok(())
            },
        )?;
        for (id, disable) in [("enable", false), ("disable", true)] {
            let disabled = disabled.clone();
            ctx.register_command(
                self.id(),
                &Command::new(id, id, move |_| {
                    disabled.set(disable);
                    Ok(())
                }),
            )?;
        }
        let read_only = state.read_only.clone();
        ctx.register_command(
            self.id(),
            &Command::new("readonly", "Make Select read only", move |_| {
                read_only.set(true);
                Ok(())
            }),
        )?;
        ctx.register_command(
            self.id(),
            &Command::new("reset", "Reset the Select keyboard case", move |_| {
                state.open.set(false);
                state.read_only.set(false);
                state.value.set(SelectSelection::Single(Some("b".into())));
                disabled.set(false);
                Ok(())
            }),
        )?;
        Ok(())
    }
}

async fn snapshot(ui: &UiAutomation) -> anyhow::Result<AutomationSnapshot> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    Ok(ui.semantics_snapshot().await?)
}

fn focused(snapshot: &AutomationSnapshot) -> &str {
    snapshot
        .nodes
        .iter()
        .find(|node| node.focused)
        .and_then(|node| node.automation_id.as_deref())
        .unwrap_or_default()
}

fn expanded(snapshot: &AutomationSnapshot) -> bool {
    snapshot
        .unique_node_by_automation_id("subject")
        .unwrap()
        .expanded
        .unwrap()
}

async fn verify(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = parameters();
    let native = native_button();
    let fixture: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/select-trigger-availability-browser.json"
    ))?;
    let matches_theme = |report: &&Value| report["style"] == style && report["mode"] == mode;
    if !native {
        let reference = fixture["reports"]
            .as_array()
            .unwrap()
            .iter()
            .find(matches_theme)
            .unwrap();
        verify_availability(&ui, reference).await?;
        println!("Custom SelectTrigger verified for {style}/{mode}");
    }
    let expected = fixture["spaceReports"]
        .as_array()
        .unwrap()
        .iter()
        .filter(matches_theme)
        .find(|report| report["native"] == native)
        .unwrap();
    space::verify_enter_modifiers(&ui, native).await?;
    space::verify(&ui, expected).await
}

async fn verify_availability(ui: &UiAutomation, reference: &Value) -> anyhow::Result<()> {
    ui.wait_for_id("subject").visible().await?;
    let initial = snapshot(ui).await?;
    let subject = initial.unique_node_by_automation_id("subject").unwrap();
    assert!(subject.disabled && subject.focusable && !subject.expandable);
    let bounds = subject.bounds;
    let x = (bounds.x + bounds.width / 2.).round();
    let center = (x, bounds.y + bounds.height / 2.);
    let ring = (x as u32 - 2, bounds.y.round() as u32 - 2, 4, 1);
    let fill = (
        (bounds.x + 5.).round() as u32,
        center.1.round() as u32,
        1,
        1,
    );
    let rest_ring = ui.screenshot_logical(ring).await?;

    ui.find_by_id("before").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    assert_eq!(focused(&snapshot(ui).await?), reference["disabledTab"]);

    ui.find_by_id("subject").await?.focus().await?;
    assert_eq!(focused(&snapshot(ui).await?), reference["programmatic"]);
    let focused_ring = ui.screenshot_logical(ring).await?;
    assert_eq!(
        focused_ring.rgba8() != rest_ring.rgba8(),
        reference["focusVisible"]
    );
    let mut disabled_keys = Vec::new();
    for key in [
        Key::Named(NamedKey::Enter),
        Key::Named(NamedKey::Space),
        Key::Named(NamedKey::ArrowDown),
        Key::Named(NamedKey::Home),
        Key::Character("b".into()),
    ] {
        ui.press_key(key).await?;
        disabled_keys.push(expanded(&snapshot(ui).await?));
    }
    assert_eq!(json!(disabled_keys), reference["disabledKeys"]);

    ui.find_by_id("before").await?.focus().await?;
    ui.move_mouse((470., 150.)).await?;
    snapshot(ui).await?;
    let rest_fill = ui.screenshot_logical(fill).await?;
    ui.move_mouse(center).await?;
    snapshot(ui).await?;
    let hovered_fill = ui.screenshot_logical(fill).await?;
    assert_eq!(
        hovered_fill.rgba8() != rest_fill.rgba8(),
        reference["hovered"]
    );
    ui.mouse_down_at(center, MouseButton::Left).await?;
    let pressed = snapshot(ui).await?;
    assert_eq!(expanded(&pressed), reference["disabledPointerOpen"]);
    assert_eq!(focused(&pressed), reference["disabledPointerFocus"]);
    ui.mouse_up_at(center, MouseButton::Left).await?;

    ui.invoke_command("enable").await?;
    snapshot(ui).await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    assert_eq!(focused(&snapshot(ui).await?), reference["enabledTab"]);
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    assert_eq!(expanded(&snapshot(ui).await?), reference["enabledKeyOpen"]);
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    assert!(!expanded(&snapshot(ui).await?));
    ui.mouse_down_at(center, MouseButton::Left).await?;
    assert_eq!(
        expanded(&snapshot(ui).await?),
        reference["enabledPointerOpen"]
    );
    ui.mouse_up_at(center, MouseButton::Left).await?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Select trigger availability".into(),
        width: 500,
        height: 180,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("select-trigger-availability").step(
            "Custom SelectTrigger follows source focus and input rules",
            verify,
        ),
    );
    AppRunner::new(Demo { window }).run(())
}
