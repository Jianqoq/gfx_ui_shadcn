//! Pinned Chromium comparison for authored Select ScrollUpButton and ScrollDownButton roots.
use anyhow::Context;
use gfx_ui_shadcn::{
    data::Attributes,
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::{DynChildren, Rect},
        input::{Key, NamedKey},
        layout::StyleExt,
        lib::tokio::time::sleep,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationBounds, AutomationValue, SemanticRole},
        var::{State, StateCell},
    },
    select::{
        Select, SelectContentProps, SelectEvents, SelectItem, SelectItemProps,
        SelectScrollButtonRootProps, SelectScrollButtonState, SelectScrollButtonSurface,
        SelectScrollButtonWithRoot, SelectState, SelectTrigger, SelectTriggerProps, SelectValue,
        Side,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::{Duration, Instant},
};

#[component(hierarchy:root {mark})]
struct Arrow {
    #[child]
    root: Rect,
    #[child]
    mark: Rect,
}

impl SelectScrollButtonSurface for Arrow {
    fn select_scroll_button_surface_mut(&mut self) -> &mut Rect {
        &mut self.root
    }
}

#[derive(Default)]
struct Reading {
    moves: [Cell<u32>; 2],
    leaves: [Cell<u32>; 2],
    roots: RefCell<Vec<StateCell<SelectScrollButtonState>>>,
}

impl Reading {
    fn arrow<const UP: bool>(
        self: &Rc<Self>,
        arrow: &mut SelectScrollButtonWithRoot<Arrow, UP>,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        let id = arrow.id();
        let index = usize::from(!UP);
        let root = &mut arrow.arrow_root_mut().root;
        let reading = self.clone();
        root.on_mouse_move(ctx, move |event| {
            if event.event.movement_x != 0. || event.event.movement_y != 0. {
                let count = &reading.moves[index];
                count.set(count.get() + 1);
            }
            Ok(())
        });
        let reading = self.clone();
        root.on_hovered_out(ctx, move |_| {
            let count = &reading.leaves[index];
            count.set(count.get() + 1);
            Ok(())
        });
        let attributes = State::new(Attributes::default().with("author", "caller"));
        arrow.render_root(
            ctx,
            SelectScrollButtonRootProps {
                keep_mounted: UP,
                attributes: Some(&attributes),
                ..Default::default()
            },
            |arrow, state| {
                assert_eq!(arrow.root.id(), id);
                arrow
                    .root
                    .automation_id(if UP { "up" } else { "down" })
                    .height(px(if UP { 28. } else { 42. }));
                arrow
                    .mark
                    .width(px(6.))
                    .height(px(4.))
                    .color(theme.tokens.get_val().foreground);
                self.roots.borrow_mut().push(state.clone());
            },
        )
    }

    fn report(&self) -> Value {
        let states: Vec<_> = self
            .roots
            .borrow()
            .iter()
            .map(|state| {
                let state = state.get_val();
                let side = match state.side {
                    None => "none",
                    Some(Side::Top) => "top",
                    Some(Side::Bottom) => "bottom",
                    other => panic!("unexpected placement {other:?}"),
                };
                json!({ "visible": state.visible, "side": side, "up": state.up })
            })
            .collect();
        json!({
            "arrows": states,
            "counts": {
                "up": self.moves[0].get(), "down": self.moves[1].get(),
                "leaveUp": self.leaves[0].get(), "leaveDown": self.leaves[1].get(),
            },
        })
    }
}

#[component(hierarchy:root {select trigger})]
struct Scene {
    #[child]
    root: Rect,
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
        self.select
            .configure(ctx, &SelectState::new(Some(0)), SelectEvents::default())?;
        let context = self.select.context();
        self.trigger
            .configure(ctx, &theme, &context, SelectTriggerProps::default())?;
        self.trigger
            .position(absolute())
            .inset_top(px(92.))
            .inset_left(px(36.))
            .width(px(192.));
        self.trigger.automation_id("trigger");
        self.trigger.content_mut().configure(ctx, &context, "")?;

        let reading = Rc::new(Reading::default());
        let output = reading.clone();
        let palette = theme.clone();
        self.select
            .set_content_with_arrows::<DynChildren, Arrow, Arrow, _>(
                ctx,
                &theme,
                SelectContentProps {
                    align_item_with_trigger: aligned,
                    ..Default::default()
                },
                move |content, ctx, context| {
                    output.roots.borrow_mut().clear();
                    output.arrow(content.scroll_up_mut(), ctx, &palette)?;
                    output.arrow(content.scroll_down_mut(), ctx, &palette)?;
                    content.popup_mut().automation_id("popup");
                    let body = content.body_mut();
                    body.surface_mut()
                        .semantic_role(SemanticRole::Group)
                        .automation_id("rows");
                    for i in 0..48 {
                        let context = context.clone();
                        let palette = palette.clone();
                        body.handle()
                            .push_with::<SelectItem<usize>, _>(move |item, ctx| {
                                item.configure(
                                    ctx,
                                    &palette,
                                    &context,
                                    SelectItemProps::new(i, &format!("{i:02}")),
                                )
                            })
                            .map_err(anyhow::Error::from)?;
                    }
                    Ok(())
                },
            )?;
        ctx.register_command(
            self.id(),
            &Command::new("read", "Read scroll arrows", move |_| {
                metadata.set(reading.report().to_string());
                Ok(())
            }),
        )?;
        Ok(())
    }
}

async fn scroll(ui: &UiAutomation) -> anyhow::Result<(AutomationBounds, f64)> {
    let snapshot = ui.semantics_snapshot().await?;
    assert!(snapshot.unique_node_by_automation_id("up").is_none());
    assert!(snapshot.unique_node_by_automation_id("down").is_none());
    let bounds = |key| {
        snapshot
            .unique_node_by_automation_id(key)
            .map(|n| n.bounds)
            .with_context(|| format!("missing {key}"))
    };
    let popup = bounds("popup")?;
    Ok((popup, f64::from(popup.y - bounds("rows")?.y)))
}

async fn read_state(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.invoke_command("read").await?;
    let snapshot = ui.semantics_snapshot().await?;
    let node = snapshot
        .unique_node_by_automation_id("metadata")
        .context("missing readout")?;
    let Some(AutomationValue::Text(text)) = &node.value else {
        anyhow::bail!("missing authored arrow metadata");
    };
    Ok(serde_json::from_str(text)?)
}

async fn hover(
    ui: &UiAutomation,
    popup: AutomationBounds,
    values: &Value,
    up: bool,
) -> anyhow::Result<()> {
    let expected = values
        .as_array()
        .context("missing source scroll trajectory")?;
    let initial = scroll(ui).await?.1;
    let y = if up { 14. } else { popup.height - 21. };
    ui.move_mouse((popup.x + popup.width / 2., popup.y + y))
        .await?;
    let start = Instant::now();
    loop {
        let sample = scroll(ui).await?.1;
        let matches = |reference: &Value| (sample - reference.as_f64().unwrap()).abs() < 0.06;
        if (sample - initial).abs() > 0.06 {
            anyhow::ensure!(
                expected.iter().any(matches),
                "off-source scroll step {sample} (up={up}, from {initial}, expected {values})"
            );
        }
        if matches(expected.last().unwrap()) {
            break;
        }
        anyhow::ensure!(
            start.elapsed() < Duration::from_secs(2),
            "arrow hover did not reach {values}, stopped at {sample}"
        );
        sleep(Duration::from_millis(2)).await;
    }
    ui.move_mouse((594., 344.)).await?;
    let stopped = scroll(ui).await?.1;
    sleep(Duration::from_millis(160)).await;
    assert!(
        (scroll(ui).await?.1 - stopped).abs() < 0.06,
        "leaving must cancel the hover timer"
    );
    Ok(())
}

async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, aligned) = profile();
    let browser: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/select-authored-scroll-arrow-browser.json"
    ))?;
    let expected = &browser["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["style"] == style && case["mode"] == mode && case["aligned"] == aligned)
        .context("missing official scroll-arrow profile")?["states"];
    ui.resize_logical(620, 360).await?;
    ui.move_mouse((594., 344.)).await?;
    ui.find_by_id("trigger").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    ui.wait_for_id("popup").visible().await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let initial = read_state(&ui).await?;
    let (popup, position) = scroll(&ui).await?;
    assert!((position - expected["initial"]["scroll"].as_f64().unwrap()).abs() < 0.06);
    assert_eq!(
        initial["arrows"][0]["visible"],
        expected["initial"]["up"]["visible"]
    );
    assert_eq!(
        initial["arrows"][0]["side"],
        expected["initial"]["up"]["side"]
    );
    assert_eq!(initial["arrows"][1]["visible"], aligned);
    if aligned {
        hover(&ui, popup, &expected["trajectory"]["down"], false).await?;
        let after_down = read_state(&ui).await?;
        assert!(after_down["counts"]["down"].as_u64().unwrap() > 0);
        assert!(after_down["counts"]["leaveDown"].as_u64().unwrap() > 0);
        assert_eq!(
            after_down["arrows"][0]["visible"],
            expected["left"]["up"]["visible"]
        );
        hover(
            &ui,
            scroll(&ui).await?.0,
            &expected["trajectory"]["up"],
            true,
        )
        .await?;
        let after_up = read_state(&ui).await?;
        assert!(after_up["counts"]["up"].as_u64().unwrap() > 0);
        assert!(after_up["counts"]["leaveUp"].as_u64().unwrap() > 0);
    }
    println!("Authored Select scroll arrows verified for {style}/{mode} aligned={aligned}");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Authored Select scroll arrows".into(),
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
            AutomationScenario::new("select-authored-scroll-arrow")
                .step("Chromium comparison", run),
        )
    } else {
        window
    };
    AppRunner::new(Demo { window }).run(())
}
