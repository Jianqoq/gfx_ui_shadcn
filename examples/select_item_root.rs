//! Real Windows input and layout for a caller-owned Select option root.
use gfx_ui_shadcn::{
    data::{Attributes, SourceElement},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::{DynChildren, Rect, Text},
        input::{ElementState, Key, MouseButton, NamedKey},
        layout::StyleExt,
        lib::taffy::LengthPercentage,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationSnapshot, AutomationValue, SemanticRole},
        var::{State, StateCell},
    },
    select::{
        Select, SelectContentProps, SelectEvents, SelectItem, SelectItemProps, SelectItemRootProps,
        SelectItemSurface, SelectItemWithRoot, SelectState, SelectTrigger, SelectTriggerProps,
        SelectValue,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use std::time::Duration;

struct Profile {
    style: String,
    mode: String,
    native: bool,
    aligned: bool,
}

impl Profile {
    fn read() -> Self {
        Self {
            style: std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
            mode: std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
            native: std::env::var("SHADCN_SELECT_NATIVE").as_deref() == Ok("1"),
            aligned: std::env::var("SHADCN_SELECT_ALIGNED").as_deref() == Ok("1"),
        }
    }
}

#[derive(Clone)]
struct Sources {
    key_veto: StateCell<bool>,
    click_veto: StateCell<bool>,
    disabled: StateCell<bool>,
    counts: StateCell<u32>,
}

impl Default for Sources {
    fn default() -> Self {
        Self {
            key_veto: StateCell::new(true),
            click_veto: StateCell::new(true),
            disabled: StateCell::new(false),
            counts: StateCell::new(0),
        }
    }
}

#[component(hierarchy:surface)]
struct AuthoredRoot {
    #[child]
    surface: Rect,
}

impl SelectItemSurface for AuthoredRoot {
    fn select_item_surface_mut(&mut self) -> &mut Rect {
        &mut self.surface
    }
}

#[component(hierarchy:root {select trigger})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    select: Select,
    #[child]
    trigger: SelectTrigger<String, SelectValue>,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let profile = Profile::read();
        let theme = Theme::new(
            if profile.mode == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if profile.style == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        theme.motion.set(MotionPolicy::Instant);
        let sources = Sources::default();
        self.root
            .automation_id("scene")
            .semantic_value(&sources.counts)
            .width(pct(100.))
            .height(pct(100.))
            .pad_left(px(48.))
            .pad_top(px(132.))
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.id())?;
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
        self.trigger.configure(
            ctx,
            &theme,
            &owner,
            SelectTriggerProps {
                accessible_name: Some("Fruit"),
                ..Default::default()
            },
        )?;
        self.trigger.automation_id("trigger").width(px(180.));
        self.trigger.content_mut().configure(ctx, &owner, "")?;

        let items = sources.clone();
        let item_theme = theme.clone();
        let native = profile.native;
        self.select.set_content::<DynChildren, _>(
            ctx,
            &theme,
            SelectContentProps {
                align_item_with_trigger: profile.aligned,
                viewport: Some(StateCell::new((480., 410.))),
                ..Default::default()
            },
            move |popup, _, owner| {
                let host = popup.body_mut().handle();
                let banana_owner = owner.clone();
                let banana_theme = item_theme.clone();
                host.push_with::<SelectItem, _>(move |item, ctx| {
                    item.configure(
                        ctx,
                        &banana_theme,
                        &banana_owner,
                        SelectItemProps::new("b".into(), "Banana"),
                    )
                })
                .map_err(anyhow::Error::new)?;
                let sources = items.clone();
                let owner = owner.clone();
                let theme = item_theme.clone();
                host.push_with::<SelectItemWithRoot<AuthoredRoot>, _>(move |item, ctx| {
                    let click = sources.clone();
                    item.rendered_root_mut().surface.automation_id("option");
                    item.rendered_root_mut().on_activated(ctx, move |event| {
                        click.counts.set(click.counts.get_val() + 1);
                        if click.click_veto.get_val() {
                            event.prevent_component_action();
                        }
                        Ok(())
                    });
                    let authored = State::new(
                        Attributes::default()
                            .with("authored", if native { "button" } else { "section" }),
                    );
                    item.configure_rendered(
                        ctx,
                        &theme,
                        &owner,
                        SelectItemProps {
                            value: "g".into(),
                            label: "Green Apple",
                            disabled: Some(&sources.disabled),
                        },
                        SelectItemRootProps {
                            native_button: native,
                            source_element: if native {
                                SourceElement::Button
                            } else {
                                SourceElement::Other
                            },
                            attributes: Some(&authored),
                        },
                        |root, style| {
                            let inset = style.bind(move |state| {
                                LengthPercentage::length(if !native && state.highlighted {
                                    18.
                                } else {
                                    12.
                                })
                            });
                            root.pad_left(&inset);
                        },
                    )?;
                    item.rendered_root_mut()
                        .on_keyboard_input(ctx, move |event, _| {
                            if sources.key_veto.get_val()
                                && event.event.state == ElementState::Pressed
                                && event.event.logical_key == Key::Named(NamedKey::Space)
                            {
                                sources.counts.set(sources.counts.get_val() + 100);
                                event.prevent_keyboard_activation();
                            }
                            Ok(())
                        });
                    item.content_mut()
                        .handle()
                        .push_with::<Text, _>(|label, _| {
                            label.automation_id("label").text("Green Apple".to_owned());
                            Ok(())
                        })
                        .map_err(anyhow::Error::new)?;
                    Ok(())
                })
                .map_err(anyhow::Error::new)?;
                Ok(())
            },
        )?;
        for (id, cell) in [
            ("key-veto", sources.key_veto),
            ("click-veto", sources.click_veto),
            ("disable", sources.disabled),
        ] {
            ctx.register_command(
                self.id(),
                &Command::new(id, id, move |_| {
                    cell.set(!cell.get_val());
                    Ok(())
                }),
            )?;
        }
        Ok(())
    }
}

async fn settled(ui: &UiAutomation) -> anyhow::Result<AutomationSnapshot> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    Ok(ui.semantics_snapshot().await?)
}

async fn reopen(ui: &UiAutomation) -> anyhow::Result<AutomationSnapshot> {
    ui.find_by_id("trigger").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    settled(ui).await
}

async fn click_label(ui: &UiAutomation) -> anyhow::Result<()> {
    let snapshot = settled(ui).await?;
    let label = snapshot
        .unique_node_by_automation_id("label")
        .unwrap()
        .bounds;
    ui.click(
        (label.x + label.width / 2., label.y + label.height / 2.),
        MouseButton::Left,
    )
    .await?;
    Ok(())
}

fn compare_option(snapshot: &AutomationSnapshot, expected: &Value) {
    let option = snapshot.unique_node_by_automation_id("option").unwrap();
    let label = snapshot.unique_node_by_automation_id("label").unwrap();
    assert_eq!(option.role, SemanticRole::ListBoxOption);
    assert_eq!(option.name.as_deref(), Some("Green Apple"));
    assert_eq!(option.focused, expected["focused"].as_bool().unwrap());
    assert_eq!(option.disabled, expected["disabled"].as_bool().unwrap());
    assert_eq!(option.selected, expected["selected"].as_bool());
    let actual = f64::from(label.bounds.x - option.bounds.x);
    assert!(
        (actual - expected["padding"].as_f64().unwrap()).abs() < 0.21,
        "native padding {actual}, browser {}",
        expected["padding"]
    );
}

fn compare_state(snapshot: &AutomationSnapshot, expected: &Value) {
    let trigger = snapshot.unique_node_by_automation_id("trigger").unwrap();
    assert_eq!(trigger.expanded, expected["open"].as_bool());
    assert_eq!(
        trigger.value,
        Some(AutomationValue::Text(
            expected["value"].as_str().unwrap().into()
        ))
    );
    let scene = snapshot.unique_node_by_automation_id("scene").unwrap();
    let counts = &expected["counts"];
    assert_eq!(
        scene.value,
        Some(AutomationValue::Number(
            100. * counts[0].as_f64().unwrap() + counts[1].as_f64().unwrap()
        ))
    );
}

async fn verify(ui: UiAutomation) -> anyhow::Result<()> {
    let profile = Profile::read();
    let evidence: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/select-item-root-browser.json"
    ))?;
    let expected = evidence["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|report| {
            report["style"] == profile.style
                && report["mode"] == profile.mode
                && report["native"] == profile.native
                && report["aligned"] == profile.aligned
        })
        .expect("missing authored Select root profile");
    let initial = reopen(&ui).await?;
    compare_option(&initial, &expected["initial"]);
    ui.press_key(Key::Named(NamedKey::End)).await?;
    let focused = settled(&ui).await?;
    compare_option(&focused, &expected["focus"]);
    assert_eq!(
        initial.unique_node_by_automation_id("option").unwrap().id,
        focused.unique_node_by_automation_id("option").unwrap().id,
    );
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    compare_state(&settled(&ui).await?, &expected["keyVeto"]);
    ui.invoke_command("key-veto").await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    compare_state(&settled(&ui).await?, &expected["keyClickVeto"]);
    click_label(&ui).await?;
    compare_state(&settled(&ui).await?, &expected["pointerVeto"]);
    ui.invoke_command("click-veto").await?;
    click_label(&ui).await?;
    compare_state(&settled(&ui).await?, &expected["picked"]);
    compare_option(&reopen(&ui).await?, &expected["selected"]);
    ui.invoke_command("disable").await?;
    ui.press_key(Key::Named(NamedKey::End)).await?;
    compare_option(&settled(&ui).await?, &expected["disabled"]);
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    let mut unchanged = expected["picked"].clone();
    unchanged["open"] = Value::Bool(true);
    compare_state(&settled(&ui).await?, &unchanged);
    println!(
        "Authored Select root verified for {}-{}-{}-{}",
        profile.style, profile.mode, profile.native, profile.aligned
    );
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Select authored root".into(),
        width: 480,
        height: 410,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("select-item-root").step("Chromium comparison", verify),
    );
    AppRunner::new(Demo { window }).run(())
}
