//! Compare the actual authored Trigger root, its callbacks and its state with Chromium.
use anyhow::Context;
use gfx_ui_shadcn::{
    data::{Attributes, SourceElement},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::{DynChildren, Rect},
        input::{ElementState, Key, KeyInput, ModifiersState, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationValue, SemanticPopup, SemanticRole},
        var::{State, StateCell},
    },
    select::{
        Select, SelectContentProps, SelectContext, SelectEvents, SelectItem, SelectItemLabel,
        SelectItemProps, SelectSelection, SelectState, SelectTriggerProps, SelectTriggerRootProps,
        SelectTriggerState, SelectTriggerSurface, SelectTriggerWithRoot, SelectValue, Side,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

type Projection = (String, Option<&'static str>);
type Choice = &'static str;
const OPTIONS: [(Choice, &str); 2] = [("a", "Alpha"), ("b", "Bravo")];

struct Profile {
    style: String,
    native: bool,
    aligned: bool,
}

impl Profile {
    fn read() -> Self {
        Self {
            style: std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
            native: std::env::var("SHADCN_TRIGGER_ROOT").as_deref() != Ok("custom"),
            aligned: std::env::var("SHADCN_SELECT_ALIGNED").as_deref() == Ok("1"),
        }
    }
}

fn side_data(side: Side) -> &'static str {
    match side {
        Side::Top => "top",
        Side::Right => "right",
        Side::Bottom => "bottom",
        Side::Left => "left",
        Side::InlineStart => "inline-start",
        Side::InlineEnd => "inline-end",
    }
}

fn projection(state: SelectTriggerState<'_, Choice>) -> Projection {
    let value = match state.value {
        SelectSelection::Single(value) => value.unwrap_or_default(),
        SelectSelection::Multiple(_) => unreachable!(),
    };
    let side = state.popup_side.map(side_data);
    (
        format!(
            "{value}/{}/{}/{}/{}/{}",
            state.open,
            state.disabled,
            state.read_only,
            state.placeholder,
            side.unwrap_or_default()
        ),
        side,
    )
}

#[component(hierarchy:root)]
struct AuthoredRoot {
    #[child]
    root: Rect,
}

impl SelectTriggerSurface for AuthoredRoot {
    fn select_trigger_surface_mut(&mut self) -> &mut Rect {
        &mut self.root
    }
}

#[component(hierarchy:root {charm value})]
struct TriggerContent {
    #[child]
    root: Rect,
    #[child]
    charm: Rect,
    #[child]
    value: SelectValue,
}

#[derive(Default)]
struct Trace {
    clicks: Cell<usize>,
    presses: Cell<usize>,
    keys: RefCell<Vec<&'static str>>,
    changes: RefCell<Vec<Value>>,
    projection: RefCell<Option<State<Projection>>>,
}

struct Configuration {
    theme: Theme,
    owner: SelectContext<Choice>,
    disabled: StateCell<bool>,
    compact: StateCell<bool>,
    attributes: State<Attributes>,
    trace: Rc<Trace>,
    native: bool,
    applied: Option<bool>,
}

#[component(hierarchy:root {select trigger}, prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    select: Select<Choice>,
    #[child]
    trigger: SelectTriggerWithRoot<AuthoredRoot, Choice, TriggerContent>,
    #[default(None)]
    configuration: Option<Configuration>,
}

impl Scene {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let Some(config) = &mut self.configuration else {
            return Ok(());
        };
        let compact = config.compact.get_val();
        if config.applied == Some(compact) {
            return Ok(());
        }
        self.trigger.configure_rendered(
            ctx,
            &config.theme,
            &config.owner,
            SelectTriggerProps {
                accessible_name: Some("Choose desk"),
                native_button: config.native,
                disabled: Some(&config.disabled),
                ..Default::default()
            },
            SelectTriggerRootProps {
                source_element: if config.native {
                    SourceElement::Button
                } else {
                    SourceElement::Other
                },
                attributes: Some(&config.attributes),
            },
            |root, state| {
                root.width(px(if compact { 208. } else { 228. }));
                config
                    .trace
                    .projection
                    .replace(Some(state.bind_value(projection)));
            },
        )?;
        config.applied = Some(compact);
        Ok(())
    }
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let profile = Profile::read();
        let theme = Theme::new(
            Mode::Light,
            if profile.style == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        theme.motion.set(MotionPolicy::Instant);
        let metadata = State::new(String::new());
        self.root
            .automation_id("readout")
            .semantic_value(&metadata)
            .width(pct(100.))
            .height(pct(100.))
            .align_items(align_start())
            .pad_left(px(48.))
            .pad_top(px(100.))
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.id())?;

        let trace = Rc::new(Trace::default());
        let value = State::new(SelectSelection::Single(Some("a")));
        let state = SelectState::controlled(value.clone()).with_items(State::new(
            OPTIONS
                .map(|(value, label)| SelectItemLabel::new(value, label))
                .to_vec(),
        ));
        state.modal.set(false);
        state.required.set(true);
        let log = trace.clone();
        self.select.configure(
            ctx,
            &state,
            SelectEvents {
                on_open_change: Some(Rc::new(move |open, event| {
                    let reason = format!("{:?}", event.reason).to_ascii_lowercase();
                    log.changes
                        .borrow_mut()
                        .push(json!({ "open": open, "reason": reason }));
                    Ok(())
                })),
                ..Default::default()
            },
        )?;
        let owner = self.select.context();
        let disabled = StateCell::new(false);
        let compact = StateCell::new(false);
        let root = &mut self.trigger.rendered_root_mut().root;
        let interaction = root.interaction_handle();
        root.automation_id("trigger");
        let mouse = trace.clone();
        root.on_mouse_down(ctx, MouseButton::Left, move |_| {
            mouse.presses.set(mouse.presses.get() + 1);
            Ok(())
        });
        let activate = trace.clone();
        root.on_activated(ctx, move |_| {
            activate.clicks.set(activate.clicks.get() + 1);
            Ok(())
        });
        let keys = trace.clone();
        root.on_keyboard_input(ctx, move |event, modifiers| {
            if event.event.state != ElementState::Pressed {
                return Ok(());
            }
            match event.event.logical_key {
                Key::Named(NamedKey::Enter) => {
                    keys.keys.borrow_mut().push("Enter");
                    if modifiers.shift_key() {
                        event.prevent_keyboard_activation();
                    }
                }
                Key::Named(NamedKey::Space) => keys.keys.borrow_mut().push(" "),
                _ => {}
            }
            Ok(())
        });
        self.configuration = Some(Configuration {
            theme: theme.clone(),
            owner: owner.clone(),
            disabled: disabled.clone(),
            compact: compact.clone(),
            attributes: State::new(Attributes::default().with("author", "caller")),
            trace: trace.clone(),
            native: profile.native,
            applied: None,
        });
        self.prepare(ctx)?;
        assert_eq!(self.trigger.id(), self.trigger.rendered_root().root.id());

        let content = self.trigger.content_mut();
        content
            .root
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(6.));
        content
            .charm
            .automation_id("charm")
            .flex_shrink(0.)
            .width(px(12.))
            .height(px(12.))
            .color(theme.tokens.get_val().foreground);
        content.value.configure(ctx, &owner, "")?;

        let item_theme = theme.clone();
        self.select.set_content::<DynChildren, _>(
            ctx,
            &theme,
            SelectContentProps {
                align_item_with_trigger: profile.aligned,
                viewport: Some(StateCell::new((520., 410.))),
                ..Default::default()
            },
            move |popup, _, owner| {
                popup.popup_mut().automation_id("popup");
                for (value, label) in OPTIONS {
                    let owner = owner.clone();
                    let theme = item_theme.clone();
                    popup
                        .body_mut()
                        .handle()
                        .push_with::<SelectItem<Choice>, _>(move |item, ctx| {
                            item.automation_id(value);
                            item.configure(ctx, &theme, &owner, SelectItemProps::new(value, label))
                        })
                        .map_err(anyhow::Error::new)?;
                }
                Ok(())
            },
        )?;

        for (name, state, next) in [
            ("reconfigure", compact, true),
            ("disable", disabled.clone(), true),
            ("enable", disabled, false),
            ("read-only", state.read_only.clone(), true),
            ("editable", state.read_only.clone(), false),
        ] {
            ctx.register_command(
                self.id(),
                &Command::new(name, name, move |_| {
                    state.set_if_changed(next);
                    Ok(())
                }),
            )?;
        }
        let state_value = value.clone();
        ctx.register_command(
            self.id(),
            &Command::new("publish-b", "publish b", move |_| {
                state_value.set_if_changed(SelectSelection::Single(Some("b")));
                Ok(())
            }),
        )?;
        ctx.register_command(
            self.id(),
            &Command::new("read", "Read Trigger", move |_| {
                let projection = trace.projection.borrow();
                let projected = projection.as_ref().context("Trigger projection")?.get_ref();
                let selection = match &*value.get_ref() {
                    SelectSelection::Single(value) => *value,
                    SelectSelection::Multiple(_) => unreachable!(),
                };
                metadata.set(
                    json!({
                        "value": selection,
                        "clicks": trace.clicks.get(),
                        "presses": trace.presses.get(),
                        "keys": &*trace.keys.borrow(),
                        "changes": &*trace.changes.borrow(),
                        "projection": projected.0,
                        "side": projected.1,
                        "nativeDisabled": !interaction.is_enabled(),
                        "submitted": owner.form_snapshot(Some("choice"))?.entries.into_iter()
                            .map(|(_, entry)| entry).collect::<Vec<_>>(),
                    })
                    .to_string(),
                );
                Ok(())
            }),
        )?;
        Ok(())
    }
}

async fn click_charm(ui: &UiAutomation) -> anyhow::Result<()> {
    let snapshot = ui.semantics_snapshot().await?;
    let bounds = snapshot
        .unique_node_by_automation_id("charm")
        .context("charm bounds")?
        .bounds;
    ui.click(
        (bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.),
        MouseButton::Left,
    )
    .await?;
    Ok(())
}

async fn compare(ui: &UiAutomation, expected: &Value, phase: &str) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.invoke_command("read").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let trigger = snapshot
        .unique_node_by_automation_id("trigger")
        .context("missing Trigger")?;
    let readout = snapshot
        .unique_node_by_automation_id("readout")
        .context("missing state")?;
    let Some(AutomationValue::Text(metadata)) = &readout.value else {
        anyhow::bail!("missing state value");
    };
    let mut actual: Value = serde_json::from_str(metadata)?;
    let open = trigger.expanded.context("missing expansion state")?;
    assert_eq!(trigger.role, SemanticRole::ComboBox);
    assert_eq!(trigger.required, Some(true));
    let label = if actual["value"] == "a" {
        "Alpha"
    } else {
        "Bravo"
    };
    assert_eq!(trigger.value, Some(AutomationValue::Text(label.into())));
    actual["open"] = json!(open);
    actual["name"] = json!(trigger.name);
    assert_eq!(trigger.has_popup, Some(SemanticPopup::ListBox));
    actual["controls"] = json!(!trigger.controls.is_empty());
    actual["disabled"] = json!(trigger.disabled);
    actual["readOnly"] = json!(trigger.read_only.unwrap_or(false));
    actual["width"] = json!(trigger.bounds.width);
    actual["focused"] = json!(
        snapshot
            .nodes
            .iter()
            .find(|node| node.focused)
            .and_then(|node| {
                node.automation_id
                    .as_deref()
                    .or_else(|| (node.role == SemanticRole::ListBox).then_some("list"))
            })
    );
    actual["selected"] = json!(
        snapshot
            .nodes
            .iter()
            .filter(|node| {
                open && node.role == SemanticRole::ListBoxOption && node.selected == Some(true)
            })
            .filter_map(|node| node.automation_id.as_deref())
            .collect::<Vec<_>>()
    );
    if open {
        let popup = snapshot
            .unique_node_by_automation_id("popup")
            .context("missing Popup")?;
        actual["overlapping"] = json!(popup.bounds.y < trigger.bounds.y + trigger.bounds.height);
    }

    let native = Profile::read().native;
    let mut expected = expected.clone();
    for event in expected["changes"].as_array_mut().unwrap() {
        event["reason"] = event["reason"].as_str().unwrap().replace('-', "").into();
    }
    for key in actual.as_object().unwrap().keys() {
        if key == "width" {
            assert!((actual[key].as_f64().unwrap() - expected[key].as_f64().unwrap()).abs() < 0.1);
        } else {
            // On an ARIA-disabled div, Base prevents the compatibility mousedown.
            // gfx_ui's raw callback corresponds to the browser's physical pointerdown.
            let source_key = if key == "presses" && !native {
                "pointerPresses"
            } else {
                key
            };
            assert_eq!(actual[key], expected[source_key], "{phase}: {key}");
        }
    }
    Ok(())
}

async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    use NamedKey::{Enter, Escape, Space};
    let profile = Profile::read();
    let browser: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/select-authored-trigger-browser.json"
    ))?;
    let expected = &browser["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| {
            case["style"] == profile.style
                && case["native"] == profile.native
                && case["aligned"] == profile.aligned
        })
        .context("missing browser scenario")?["phases"];
    ui.find_by_id("trigger").await?.focus().await?;
    compare(&ui, &expected["initial"], "initial").await?;
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    ui.press_key(Key::Named(Enter)).await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    compare(&ui, &expected["blocked"], "blocked").await?;
    for (phase, key) in [("keyboard-open", Enter), ("keyboard-close", Escape)] {
        ui.press_key(Key::Named(key)).await?;
        compare(&ui, &expected[phase], phase).await?;
    }
    for phase in ["reconfigure", "publish-b"] {
        ui.invoke_command(phase).await?;
        compare(&ui, &expected[phase], phase).await?;
    }
    click_charm(&ui).await?;
    compare(&ui, &expected["mouse-open"], "mouse-open").await?;
    ui.press_key(Key::Named(Escape)).await?;
    compare(&ui, &expected["mouse-close"], "mouse-close").await?;
    ui.invoke_command("disable").await?;
    compare(&ui, &expected["disable"], "disable").await?;
    click_charm(&ui).await?;
    compare(&ui, &expected["disabled-click"], "disabled-click").await?;
    ui.invoke_command("enable").await?;
    compare(&ui, &expected["enable"], "enable").await?;
    ui.find_by_id("trigger").await?.focus().await?;
    ui.invoke_command("read-only").await?;
    compare(&ui, &expected["read-only"], "read-only").await?;
    ui.press_key(Key::Named(Enter)).await?;
    compare(&ui, &expected["readonly-enter"], "readonly-enter").await?;
    ui.invoke_command("editable").await?;
    compare(&ui, &expected["editable"], "editable").await?;
    ui.key(KeyInput::pressed(Key::Named(Space))).await?;
    compare(&ui, &expected["space-down"], "space-down").await?;
    ui.key(KeyInput::released(Key::Named(Space))).await?;
    compare(&ui, &expected["space-up"], "space-up").await?;
    ui.press_key(Key::Named(Escape)).await?;
    compare(&ui, &expected["space-close"], "space-close").await?;
    println!(
        "Authored Select Trigger verified for style={} native={} aligned={}",
        profile.style, profile.native, profile.aligned
    );
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Authored Select Trigger".into(),
        width: 520,
        height: 410,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("select-authored-trigger").step("Chromium comparison", run),
    );
    AppRunner::new(Demo { window }).run(())
}
