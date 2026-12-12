//! Compare a custom option root, live render state and authored activation with Chromium.
use anyhow::Context;
use gfx_ui_shadcn::{
    combobox::{
        Combobox, ComboboxEvents, ComboboxInput, ComboboxInputProps, ComboboxItem,
        ComboboxItemProps, ComboboxItemRootProps, ComboboxItemState, ComboboxItemSurface,
        ComboboxItemWithRoot, ComboboxList, ComboboxState,
    },
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Opacitable, RenderCtx, Widget, WidgetInit},
        elements::{Rect, Text},
        errors::Result,
        input::{Key, NamedKey},
        interaction::{PointerEvents, component_event::ActivationSource},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationBounds, AutomationNode, AutomationValue, SemanticRole},
        var::State,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{cell::Cell, time::Duration};

#[component(hierarchy:root {mark})]
struct OptionRoot {
    #[child]
    root: Rect,
    #[child]
    mark: Rect,
}

impl Opacitable for OptionRoot {
    fn begin_opacity(&mut self, ctx: &mut RenderCtx<'_>) -> Result<bool> {
        self.root.begin_opacity(ctx)
    }

    fn end_opacity(&mut self, ctx: &mut RenderCtx<'_>) -> Result<()> {
        self.root.end_opacity(ctx)
    }
}

impl ComboboxItemSurface for OptionRoot {
    fn combobox_item_surface_mut(&mut self) -> &mut Rect {
        &mut self.root
    }
}

#[component(hierarchy:root {owner input})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    owner: Combobox,
    #[child]
    input: ComboboxInput,
}

fn profile() -> (String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
    )
}

fn keyboard_case() -> bool {
    std::env::var("SHADCN_COMBOBOX_ITEM_METHOD").is_ok_and(|method| method == "keyboard")
}

fn rendered_state(value: ComboboxItemState) -> String {
    json!({
        "disabled": value.disabled,
        "selected": value.selected,
        "highlighted": value.highlighted,
    })
    .to_string()
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode) = profile();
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
        let calls = State::new("0".to_owned());
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(theme.tokens.get_val().background)
            .automation_id("case")
            .semantic_value(&calls);
        theme.provide_text_style(ctx, self.id())?;
        self.owner.configure(
            ctx,
            &ComboboxState::new(None::<String>),
            ComboboxEvents::default(),
            Some(&State::new(vec!["Apple".to_owned(), "Pear".to_owned()])),
            None,
        )?;
        let context = self.owner.context();
        self.input.configure(
            ctx,
            &theme,
            &context,
            ComboboxInputProps {
                accessible_name: "Fruit",
                show_trigger: false,
                ..Default::default()
            },
        )?;
        self.input.width(px(240.));
        self.input.editor_mut().automation_id("input");
        let palette = theme.clone();
        self.owner.set_content::<ComboboxList, _>(
            ctx,
            &theme,
            Default::default(),
            move |content, ctx, context| {
                content.popup_mut().automation_id("popup");
                let list = content.body_mut();
                list.configure(ctx, &palette, context)?;
                let apple_theme = palette.clone();
                let apple_context = context.clone();
                let calls = calls.clone();
                let handle = list.body_mut().handle();
                handle
                    .push_with::<ComboboxItemWithRoot<OptionRoot>, _>(move |item, ctx| {
                        let clicks = Cell::new(0);
                        let capture = std::env::var_os("SHADCN_CAPTURE").is_some();
                        let keyboard = keyboard_case();
                        item.root
                            .root
                            .on_activated_preserving_focus(ctx, move |event| {
                                if capture {
                                    assert!(if keyboard {
                                        event.event.source == ActivationSource::Keyboard
                                    } else {
                                        matches!(
                                            event.event.source,
                                            ActivationSource::Pointer { .. }
                                        )
                                    });
                                }
                                let count = clicks.get() + 1;
                                clicks.set(count);
                                calls.set(count.to_string());
                                if count == 1 {
                                    event.prevent_component_action();
                                }
                                Ok(())
                            });
                        item.configure_rendered(
                            ctx,
                            &apple_theme,
                            &apple_context,
                            ComboboxItemProps::new("Apple".to_owned(), "Apple"),
                            ComboboxItemRootProps::default(),
                            |root, _, style| {
                                root.root.height(px(36.)).automation_id("apple");
                                root.mark
                                    .position(absolute())
                                    .inset_top(px(8.))
                                    .inset_right(px(40.))
                                    .width(px(6.))
                                    .height(px(4.))
                                    .color(apple_theme.tokens.get_val().foreground)
                                    .automation_id("mark")
                                    .semantic_value(&style.bind_value(rendered_state));
                                root.mark.set_pointer_events(PointerEvents::None);
                            },
                        )?;
                        item.label
                            .handle()
                            .push_with::<Text, _>(|label, _| {
                                label.text("Apple".to_owned());
                                Ok(())
                            })
                            .map_err(anyhow::Error::from)?;
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                let pear_theme = palette.clone();
                let pear_context = context.clone();
                handle
                    .push_with::<ComboboxItem, _>(move |item, ctx| {
                        item.configure(
                            ctx,
                            &pear_theme,
                            &pear_context,
                            ComboboxItemProps::new("Pear".to_owned(), "Pear"),
                        )
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            },
        )?;
        Ok(())
    }
}

fn bounds(value: AutomationBounds) -> [f32; 4] {
    [value.x, value.y, value.width, value.height]
}

fn text(node: &AutomationNode) -> anyhow::Result<&str> {
    match &node.value {
        Some(AutomationValue::Text(value)) => Ok(value),
        _ => anyhow::bail!("missing text value for {:?}", node.automation_id),
    }
}

async fn read(ui: &UiAutomation) -> anyhow::Result<(Value, Option<AutomationNode>)> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let node = |name| snapshot.unique_node_by_automation_id(name);
    let input = node("input").context("missing editor")?;
    let item = node("apple");
    let mut result = json!({
        "open": input.expanded,
        "focused": input.focused,
        "value": text(input)?,
        "calls": text(node("case").context("missing authored click count")?)?.parse::<u32>()?,
        "active": item.is_some_and(|item| input.active_descendant == Some(item.id)),
        "role": null,
        "state": null,
        "geometry": null,
    });
    if let Some(item) = item {
        let mark = node("mark").context("missing caller-owned decoration")?;
        assert_eq!(item.role, SemanticRole::ListBoxOption);
        assert_eq!(item.name.as_deref(), Some("Apple"));
        let row = item.bounds;
        let mut mark_box = bounds(mark.bounds);
        mark_box[0] -= row.x;
        mark_box[1] -= row.y;
        result["role"] = json!("option");
        result["state"] = serde_json::from_str(text(mark)?)?;
        result["geometry"] = json!({"row": bounds(row), "mark": mark_box});
    }
    Ok((result, item.cloned()))
}

fn compare(actual: &Value, expected: &Value, phase: &str) {
    for key in [
        "open", "focused", "value", "calls", "active", "role", "state",
    ] {
        assert_eq!(actual[key], expected[key], "{phase} {key}");
    }
    if expected["geometry"].is_null() {
        assert!(actual["geometry"].is_null(), "{phase} removed root");
    } else {
        for key in ["row", "mark"] {
            for (i, (a, b)) in actual["geometry"][key]
                .as_array()
                .unwrap()
                .iter()
                .zip(expected["geometry"][key].as_array().unwrap())
                .enumerate()
            {
                let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
                assert!((a - b).abs() < 0.06, "{phase} {key}[{i}] {a} != {b}");
            }
        }
    }
}

async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = profile();
    let keyboard = keyboard_case();
    let method = if keyboard { "keyboard" } else { "pointer" };
    let browser: Value =
        serde_json::from_str(include_str!("../tests/fixtures/combobox-item-browser.json"))?;
    let expected = browser["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["style"] == style && case["mode"] == mode && case["method"] == method)
        .context("missing authored option profile")?;
    ui.resize_logical(620, 360).await?;
    ui.move_mouse((594., 344.)).await?;
    ui.find_by_id("input").await?.click().await?;
    ui.wait_for_id("apple").visible().await?;
    let (opened, item) = read(&ui).await?;
    compare(&opened, &expected["opened"], "opened");
    let item = item.context("missing opened authored option")?;
    if keyboard {
        ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    } else {
        let bounds = item.bounds;
        ui.move_mouse((bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.))
            .await?;
    }
    ui.wait_for_id("mark")
        .value_contains(r#""highlighted":true"#)
        .await?;
    let (highlighted, same) = read(&ui).await?;
    compare(&highlighted, &expected["highlighted"], "highlighted");
    assert_eq!(same.unwrap().id, item.id);
    activate(&ui, keyboard).await?;
    ui.wait_for_id("case").value("1").await?;
    let (vetoed, same) = read(&ui).await?;
    compare(&vetoed, &expected["vetoed"], "vetoed");
    assert_eq!(same.unwrap().id, item.id);
    activate(&ui, keyboard).await?;
    ui.wait_for_id("input").value("Apple").await?;
    ui.wait_for_id_absent("apple").await?;
    let (committed, _) = read(&ui).await?;
    compare(&committed, &expected["committed"], "committed");
    println!("Authored Combobox option verified for {style}/{mode}/{method}");
    Ok(())
}

async fn activate(ui: &UiAutomation, keyboard: bool) -> anyhow::Result<()> {
    if keyboard {
        ui.press_key(Key::Named(NamedKey::Enter)).await?;
    } else {
        ui.find_by_id("apple").await?.click().await?;
    }
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Authored Combobox option".into(),
        width: 620,
        height: 360,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        default_font: Some(FONT_FAMILY),
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    let window = if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window.spawn_automation_test(
            1,
            AutomationScenario::new("combobox-item").step("Chromium comparison", run),
        )
    } else {
        window
    };
    AppRunner::new(Demo { window }).run(())
}
