//! Native geometry, existing scroll routes and focus on the actual authored Popup.
use anyhow::Context;
use gfx_ui_shadcn::{
    data::Attributes,
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Opacitable, RenderCtx, Widget, WidgetInit},
        command::Command,
        elements::{DynChildren, Rect},
        errors::Result,
        input::{Key, NamedKey},
        interaction::PointerEvents,
        layout::StyleExt,
        lib::taffy::LengthPercentageAuto,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        props::BorderRadius,
        semantics::{AutomationBounds, AutomationNode, AutomationValue, SemanticRole},
        var::{State, StateCell},
    },
    select::{
        Align, Select, SelectContentProps, SelectEvents, SelectFinalFocus, SelectItem,
        SelectItemProps, SelectPopupRootProps, SelectPopupState, SelectPopupSurface, SelectState,
        SelectTrigger, SelectTriggerProps, SelectValue, Side,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{cell::Cell, rc::Rc, time::Duration};

#[component(hierarchy:root {mark})]
struct AuthoredPopup {
    #[child]
    root: Rect,
    #[child]
    mark: Rect,
}

impl Opacitable for AuthoredPopup {
    fn begin_opacity(&mut self, ctx: &mut RenderCtx<'_>) -> Result<bool> {
        self.root.begin_opacity(ctx)
    }

    fn end_opacity(&mut self, ctx: &mut RenderCtx<'_>) -> Result<()> {
        self.root.end_opacity(ctx)
    }
}

impl SelectPopupSurface for AuthoredPopup {
    fn select_popup_surface_mut(&mut self) -> &mut Rect {
        &mut self.root
    }
}

#[component(hierarchy:root {after select trigger})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    after: Rect,
    #[child]
    select: Select<usize>,
    #[child]
    trigger: SelectTrigger<usize, SelectValue>,
}

fn profile() -> (String, String, bool) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_SELECT_ALIGN").as_deref() != Ok("false"),
    )
}

fn state_value(state: SelectPopupState) -> Value {
    let side = match state.side {
        Some(Side::Bottom) => "bottom",
        Some(Side::Top) => "top",
        None => "none",
        side => panic!("unexpected placement {side:?}"),
    };
    let align = match state.align {
        Align::Start => "start",
        Align::Center => "center",
        Align::End => "end",
    };
    json!({ "open": state.open, "side": side, "align": align, "alignTrigger": state.align_item_with_trigger })
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, aligned) = profile();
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
        let metadata = State::new(String::new());
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background)
            .automation_id("metadata")
            .semantic_value(&metadata);
        theme.provide_text_style(ctx, self.id())?;
        self.after
            .position(absolute())
            .inset_top(px(36.))
            .inset_left(px(440.))
            .width(px(112.))
            .height(px(28.))
            .automation_id("after")
            .semantic_role(SemanticRole::Button)
            .accessible_name("Return focus");
        self.after.interaction_handle().set_focus_target(true);
        let after = self.after.id();

        let select = SelectState::new(Some(0));
        select.modal.set(false);
        self.select
            .configure(ctx, &select, SelectEvents::default())?;
        let context = self.select.context();
        self.trigger
            .configure(ctx, &theme, &context, SelectTriggerProps::default())?;
        let top = StateCell::new(LengthPercentageAuto::length(92.));
        self.trigger
            .position(absolute())
            .inset_top(&top)
            .inset_left(px(36.))
            .width(px(192.));
        self.trigger.automation_id("trigger");
        self.trigger.content_mut().configure(ctx, &context, "")?;
        ctx.register_command(
            self.id(),
            &Command::new("flip", "Flip", move |_| {
                top.set(LengthPercentageAuto::length(286.));
                Ok(())
            }),
        )?;

        let attributes = State::new(Attributes::default().with("author", "caller"));
        let label = State::new("caller".to_owned());
        let popup_wheels = Rc::new(Cell::new(0));
        let updates = attributes.clone();
        let mark = label.clone();
        ctx.register_command(
            self.id(),
            &Command::new("rename", "Rename", move |_| {
                updates.set(Attributes::default().with("author", "updated"));
                mark.set("updated".to_owned());
                Ok(())
            }),
        )?;
        let palette = theme.clone();
        self.select
            .set_content_with_popup::<DynChildren, AuthoredPopup, _>(
                ctx,
                &theme,
                SelectContentProps {
                    align_item_with_trigger: aligned,
                    ..Default::default()
                },
                move |content, ctx, context| {
                    let popup_id = content.popup_id();
                    let scroll = content.popup_scroll_transform();
                    content.set_final_focus(SelectFinalFocus::Target(after));
                    let mut popup_state = None;
                    content.render_popup_root(
                        ctx,
                        SelectPopupRootProps {
                            attributes: Some(&attributes),
                            ..Default::default()
                        },
                        |popup, state| {
                            assert_eq!(popup.root.id(), popup_id);
                            popup
                                .root
                                .automation_id("popup")
                                .border_radius(BorderRadius::all(12.));
                            popup
                                .mark
                                .position(absolute())
                                .inset_right(px(10.))
                                .inset_top(px(40.))
                                .width(px(6.))
                                .height(px(4.))
                                .translate(&scroll)
                                .color(palette.tokens.get_val().foreground)
                                .automation_id("mark")
                                .semantic_value(&label);
                            popup.mark.set_pointer_events(PointerEvents::None);
                            popup_state = Some(state.clone());
                        },
                    )?;
                    let state = popup_state.context("Popup factory did not expose state")?;
                    let count = popup_wheels.clone();
                    let output = metadata.clone();
                    let publish = Rc::new(move |state: SelectPopupState| {
                        output.set_if_changed(
                            json!({"state": state_value(state), "wheels": count.get()}).to_string(),
                        );
                    });
                    publish(state.get_val());
                    let notify = publish.clone();
                    let subscription = state.watch(move |state| notify(state));
                    ctx.on_unmount(popup_id, move |_| {
                        drop(subscription);
                        Ok(())
                    })?;
                    let count = popup_wheels.clone();
                    content.popup_root_mut().root.on_wheel(ctx, move |_| {
                        count.set(count.get() + 1);
                        publish(state.get_val());
                        Ok(())
                    });
                    let body = content.body_mut();
                    body.surface_mut()
                        .semantic_role(SemanticRole::Group)
                        .automation_id("rows");
                    for i in 0..36 {
                        let owner = context.clone();
                        let palette = palette.clone();
                        body.handle()
                            .push_with::<SelectItem<usize>, _>(move |item, ctx| {
                                item.configure(
                                    ctx,
                                    &palette,
                                    &owner,
                                    SelectItemProps::new(i, &format!("{i:02}")),
                                )?;
                                item.automation_id(format!("option-{i:02}"));
                                Ok(())
                            })
                            .map_err(anyhow::Error::from)?;
                    }
                    Ok(())
                },
            )?;
        Ok(())
    }
}

fn bounds(value: AutomationBounds) -> [f32; 4] {
    [value.x, value.y, value.width, value.height]
}

fn text_value(node: &AutomationNode) -> anyhow::Result<&str> {
    match &node.value {
        Some(AutomationValue::Text(value)) => Ok(value),
        _ => anyhow::bail!("missing text value for {:?}", node.automation_id),
    }
}

async fn read(ui: &UiAutomation) -> anyhow::Result<(AutomationNode, Value)> {
    let snapshot = ui.semantics_snapshot().await?;
    let node = |key| {
        snapshot
            .unique_node_by_automation_id(key)
            .with_context(|| format!("missing {key}"))
    };
    let popup = node("popup")?;
    let mark = node("mark")?;
    let list = snapshot
        .nodes
        .iter()
        .find(|n| n.role == SemanticRole::ListBox)
        .context("missing native ListBox")?;
    let mut result: Value = serde_json::from_str(text_value(node("metadata")?)?)?;
    let mut mark_box = bounds(mark.bounds);
    mark_box[0] -= popup.bounds.x;
    mark_box[1] -= popup.bounds.y;
    result["box"] = json!(bounds(popup.bounds));
    result["mark"] = json!(mark_box);
    result["controlsList"] = json!(node("trigger")?.controls.contains(&list.id));
    result["scroll"] = json!(popup.bounds.y - node("rows")?.bounds.y);
    result["author"] = json!(text_value(mark)?);
    let focus = snapshot.nodes.iter().find(|node| node.focused);
    result["focused"] = json!(
        focus
            .and_then(|n| n.automation_id.as_deref())
            .and_then(|id| id.strip_prefix("option-"))
    );
    result["focusWithin"] = json!(
        std::iter::successors(focus, |node| {
            node.parent
                .and_then(|id| snapshot.nodes.iter().find(|parent| parent.id == id))
        })
        .any(|node| node.id == popup.id)
    );
    Ok((popup.clone(), result))
}

fn compare_geometry(actual: &Value, source: &Value, phase: &str) {
    for key in ["box", "mark"] {
        for (i, (a, b)) in actual[key]
            .as_array()
            .unwrap()
            .iter()
            .zip(source[key].as_array().unwrap().iter())
            .enumerate()
        {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            assert!(
                (a - b).abs() < 0.06,
                "{phase} {key}[{i}]: native {a}, Chromium {b}"
            );
        }
    }
    assert!(
        (actual["scroll"].as_f64().unwrap() - source["scroll"].as_f64().unwrap()).abs() < 0.06,
        "{phase} scroll position: native {}, Chromium {}",
        actual["scroll"],
        source["scroll"]
    );
}

fn compare_state(actual: &Value, source: &Value, phase: &str) {
    for key in ["side", "align", "open"] {
        assert_eq!(actual["state"][key], source["state"][key], "{phase}: {key}");
    }
    assert_eq!(
        actual["state"]["alignTrigger"]
            .as_bool()
            .unwrap()
            .to_string(),
        source["alignTrigger"]
    );
    for key in ["controlsList", "author", "wheels", "focusWithin"] {
        assert_eq!(actual[key], source[key], "{phase}: {key}");
    }
    if phase == "initial" {
        assert_eq!(
            actual["focused"], source["focused"],
            "initial keyboard option"
        );
    }
}

async fn compare_focus(ui: &UiAutomation, expected: &Value, phase: &str) -> anyhow::Result<()> {
    ui.render_frame().await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let active = snapshot
        .nodes
        .iter()
        .find(|node| node.focused)
        .and_then(|node| node.automation_id.as_deref())
        .unwrap_or("outside");
    assert_eq!(
        active.strip_prefix("option-").unwrap_or(active),
        expected["focused"]
            .as_str()
            .context("missing Chromium focus")?,
        "{phase} focus"
    );
    Ok(())
}

async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, aligned) = profile();
    let browser: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/select-authored-popup-browser.json"
    ))?;
    let expected = &browser["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["style"] == style && case["mode"] == mode && case["aligned"] == aligned)
        .context("missing Chromium Popup profile")?["states"];
    ui.resize_logical(620, 360).await?;
    ui.move_mouse((594., 344.)).await?;
    ui.find_by_id("trigger").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    ui.wait_for_id("popup").visible().await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let (popup, initial) = read(&ui).await?;
    compare_geometry(&initial, &expected["initial"], "initial");
    compare_state(&initial, &expected["initial"], "initial");
    let frame = popup.bounds;
    ui.move_mouse((frame.x + frame.width / 2., frame.y + frame.height / 2.))
        .await?;
    let focus = &expected["focus"];
    compare_focus(&ui, &focus["hover"], "hover").await?;
    ui.scroll(0., -1.).await?;
    compare_focus(&ui, &focus["stationaryWheel"], "stationary wheel").await?;
    ui.move_mouse((594., 344.)).await?;
    compare_focus(&ui, &focus["leave"], "leave").await?;
    for (phase, action) in [
        ("wheel", None),
        ("rename", Some("rename")),
        ("flipped", Some("flip")),
    ] {
        if phase == "flipped" && aligned {
            break;
        }
        if let Some(command) = action {
            ui.invoke_command(command).await?;
            // Command delivery can precede the frame that publishes the change.
            if command == "flip" {
                ui.wait_for_id("metadata")
                    .value_contains(r#""side":"top""#)
                    .await?;
            } else {
                ui.wait_for_id("mark").value("updated").await?;
            }
            ui.wait_until_idle(Duration::from_secs(3)).await?;
        }
        let (node, actual) = read(&ui).await?;
        assert_eq!(node.id, popup.id);
        compare_geometry(&actual, &expected[phase], phase);
        compare_state(&actual, &expected[phase], phase);
    }
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    compare_focus(&ui, &focus["keyboard"], "keyboard").await?;
    let (returned, _) = read(&ui).await?;
    let rect = returned.bounds;
    let center = (rect.x + rect.width / 2., rect.y + rect.height / 2.);
    ui.move_mouse(center).await?;
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    compare_focus(&ui, &focus["keyboardBeforeWheel"], "keyboard before wheel").await?;
    ui.scroll(0., -1.).await?;
    compare_focus(&ui, &focus["keyboardWheel"], "keyboard after wheel").await?;
    ui.move_mouse((center.0 + 1., center.1)).await?;
    compare_focus(&ui, &focus["pointerAgain"], "pointer movement after wheel").await?;
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let focus = snapshot
        .nodes
        .iter()
        .find(|n| n.focused)
        .and_then(|n| n.automation_id.as_deref());
    assert_eq!(focus, expected["finalFocus"].as_str());
    println!("Authored Select Popup verified for {style}/{mode} aligned={aligned}");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Authored Select Popup".into(),
        width: 620,
        height: 360,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    let window = if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window.spawn_automation_test(
            1,
            AutomationScenario::new("select-authored-popup").step("Chromium comparison", run),
        )
    } else {
        window
    };
    AppRunner::new(Demo { window }).run(())
}
