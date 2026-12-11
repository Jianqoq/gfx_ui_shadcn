//! Real-window parity for Select Separator geometry, orientation and pointer targeting.
use anyhow::Context;
use gfx_ui_shadcn::{
    data::Attributes,
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::Rect,
        input::MouseButton,
        interaction::PointerEvents,
        layout::StyleExt,
        lib::taffy::Dimension,
        macros::{app, component},
        prelude::*,
        semantics::{
            AutomationBounds, AutomationNode, AutomationValue, SemanticOrientation, SemanticRole,
        },
        var::{State, StateCell},
    },
    select::{SelectSeparator, SelectSeparatorRootProps, SelectSeparatorWithRoot},
    separator::{Orientation, SeparatorProps, SeparatorSurface},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

#[component(hierarchy:root {mark})]
struct AuthoredRule {
    #[child]
    root: Rect,
    #[child]
    mark: Rect,
}

impl SeparatorSurface for AuthoredRule {
    fn separator_surface_mut(&mut self) -> &mut Rect {
        &mut self.root
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Overrides {
    aria: Option<Orientation>,
    size: bool,
    pointer: bool,
}

struct Configuration {
    theme: Theme,
    orientation: StateCell<Orientation>,
    attributes: State<Attributes>,
    overrides: StateCell<Overrides>,
    projected: Rc<RefCell<Option<StateCell<Orientation>>>>,
    applied: Option<Overrides>,
}

#[component(hierarchy:root {stage {top stock gap rule bottom}},prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    stage: Rect,
    #[child]
    top: Rect,
    #[child]
    stock: SelectSeparator,
    #[child]
    gap: Rect,
    #[child]
    rule: SelectSeparatorWithRoot<AuthoredRule>,
    #[child]
    bottom: Rect,
    #[default(None)]
    configuration: Option<Configuration>,
}

impl Scene {
    fn prepare(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        let Some(config) = &mut self.configuration else {
            return Ok(());
        };
        let overrides = config.overrides.get_val();
        if config.applied == Some(overrides) {
            return Ok(());
        };
        self.rule.configure_rendered(
            ctx,
            &config.theme,
            SeparatorProps {
                orientation_source: Some(&config.orientation),
                accessible_orientation: overrides.aria,
                ..Default::default()
            },
            SelectSeparatorRootProps {
                attributes: Some(&config.attributes),
                ..Default::default()
            },
            |root, orientation| {
                config.projected.replace(Some(orientation.clone()));
                root.root.width(if overrides.size {
                    Dimension::length(120.)
                } else {
                    Dimension::auto()
                });
                if overrides.size {
                    root.root.height(px(3.));
                }
                if overrides.pointer {
                    root.root.set_pointer_events(PointerEvents::Auto);
                }
            },
        )?;
        config.applied = Some(overrides);
        Ok(())
    }
}

fn profile() -> (String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
    )
}

fn pointer_name(policy: PointerEvents) -> &'static str {
    match policy {
        PointerEvents::None => "none",
        PointerEvents::Auto | PointerEvents::Inherit => "auto",
    }
}

fn axis(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Horizontal => "horizontal",
        Orientation::Vertical => "vertical",
    }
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
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(36.))
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        self.stage
            .automation_id("stage")
            .width(px(260.))
            .pad(px(4.))
            .flex_direction(flex_column())
            .align_items(align_stretch());
        self.top.height(px(12.));
        self.gap.height(px(10.));
        self.bottom.height(px(12.));
        self.stock.configure(ctx, &theme)?;
        self.stock.root.automation_id("stock");
        let stock = self.stock.interaction_handle();
        let rule = self.rule.interaction_handle();
        self.rule.root.root.automation_id("rule");
        self.rule
            .root
            .mark
            .automation_id("mark")
            .position(absolute())
            .inset_left(px(6.))
            .inset_top(px(0.))
            .width(px(2.))
            .height(px(2.))
            .color(theme.tokens.get_val().foreground);
        assert_eq!(self.rule.id(), self.rule.root.root.id());

        let root_clicks = Rc::new(Cell::new(0));
        let stage_clicks = Rc::new(Cell::new(0));
        let clicks = root_clicks.clone();
        self.rule
            .root
            .root
            .on_clicked(ctx, MouseButton::Left, move |event| {
                event.stop_propagation();
                clicks.set(clicks.get() + 1);
                Ok(())
            });
        let clicks = stage_clicks.clone();
        self.stage.on_clicked(ctx, MouseButton::Left, move |_| {
            clicks.set(clicks.get() + 1);
            Ok(())
        });

        let orientation = StateCell::new(Orientation::Vertical);
        let authored = || Attributes::default().with("author", "caller");
        let attributes = State::new(authored());
        let overrides = StateCell::new(Overrides::default());
        let projected = Rc::new(RefCell::new(None));
        self.configuration = Some(Configuration {
            theme,
            orientation: orientation.clone(),
            attributes: attributes.clone(),
            overrides: overrides.clone(),
            projected: projected.clone(),
            applied: None,
        });
        self.prepare(ctx)?;

        let signal = orientation.clone();
        ctx.register_command(
            self.id(),
            &Command::new("horizontal", "Horizontal", move |_| {
                signal.set(Orientation::Horizontal);
                Ok(())
            }),
        )?;
        for (name, extra) in [
            ("marker", authored().with("orientation", "diagonal")),
            ("reset-marker", authored()),
        ] {
            let attributes = attributes.clone();
            ctx.register_command(
                self.id(),
                &Command::new(name, name, move |_| {
                    attributes.set(extra.clone());
                    Ok(())
                }),
            )?;
        }
        let aria = Overrides {
            aria: Some(Orientation::Vertical),
            ..Default::default()
        };
        let size = Overrides { size: true, ..aria };
        for (name, next) in [
            ("aria", aria),
            ("resize", size),
            (
                "enable-pointer",
                Overrides {
                    pointer: true,
                    ..size
                },
            ),
            ("reset", Overrides::default()),
        ] {
            let overrides = overrides.clone();
            let orientation = orientation.clone();
            ctx.register_command(
                self.id(),
                &Command::new(name, name, move |_| {
                    if name == "reset" {
                        orientation.set(Orientation::Vertical);
                    }
                    overrides.set(next);
                    Ok(())
                }),
            )?;
        }
        let metadata = State::new(String::new());
        self.root
            .automation_id("metadata")
            .semantic_value(&metadata);
        ctx.register_command(
            self.id(),
            &Command::new("read", "Read Separator", move |_| {
                metadata.set(json!({
                "stockPointer": pointer_name(stock.pointer_events()),
                "rulePointer": pointer_name(rule.pointer_events()),
                "orientation": axis(projected.borrow().as_ref().context("missing orientation projection")?.get_val()),
                "events": {"rootClicks": root_clicks.get(), "stageClicks": stage_clicks.get()},
            }).to_string());
                Ok(())
            }),
        )?;
        Ok(())
    }
}

fn rectangle(bounds: AutomationBounds, stage: AutomationBounds) -> [f32; 4] {
    [
        bounds.x - stage.x,
        bounds.y - stage.y,
        bounds.width,
        bounds.height,
    ]
}

fn compare_rect(actual: [f32; 4], reference: &Value, phase: &str, id: &str) {
    for (index, value) in actual.into_iter().enumerate() {
        let expected = reference[index].as_f64().unwrap();
        assert!(
            (f64::from(value) - expected).abs() < 0.06,
            "{phase} {id}[{index}]: native {value}, Chromium {expected}"
        );
    }
}

fn compare_rule(
    native: &AutomationNode,
    stage: AutomationBounds,
    pointer: &Value,
    expected: &Value,
    phase: &str,
) {
    assert_eq!(native.role, SemanticRole::Separator);
    assert!(!native.focusable);
    let orientation = match native.orientation {
        Some(SemanticOrientation::Horizontal) => "horizontal",
        Some(SemanticOrientation::Vertical) => "vertical",
        _ => panic!("{phase}: missing orientation"),
    };
    assert_eq!(orientation, expected["orientation"], "{phase}");
    assert_eq!(pointer, &expected["pointer"], "{phase}");
    compare_rect(
        rectangle(native.bounds, stage),
        &expected["box"],
        phase,
        native.automation_id.as_deref().unwrap(),
    );
}

async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = profile();
    let browser: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/select-authored-separator-browser.json"
    ))?;
    let states = &browser["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["style"] == style && case["mode"] == mode)
        .context("missing browser profile")?["states"];
    let mut stable = None;
    for (phase, action) in [
        ("initial", None),
        ("horizontal", Some("horizontal")),
        ("marker-overridden", Some("marker")),
        ("aria-overridden", Some("aria")),
        ("marker-restored", Some("reset-marker")),
        ("resized", Some("resize")),
        ("inert-click", Some("click")),
        ("pointer-enabled", Some("enable-pointer")),
        ("author-click", Some("click")),
        ("reset", Some("reset")),
        ("inert-again", Some("click")),
    ] {
        if let Some("click") = action {
            let snapshot = ui.semantics_snapshot().await?;
            let bounds = snapshot
                .unique_node_by_automation_id("rule")
                .context("missing rule")?
                .bounds;
            ui.click(
                (bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.),
                MouseButton::Left,
            )
            .await?;
        } else if let Some(command) = action {
            ui.invoke_command(command).await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.invoke_command("read").await?;
        let snapshot = ui.semantics_snapshot().await?;
        let stage = snapshot
            .unique_node_by_automation_id("stage")
            .context("missing stage")?
            .bounds;
        let stock = snapshot
            .unique_node_by_automation_id("stock")
            .context("missing stock rule")?;
        let rule = snapshot
            .unique_node_by_automation_id("rule")
            .context("missing authored rule")?;
        let mark = snapshot
            .unique_node_by_automation_id("mark")
            .context("missing authored child")?;
        let metadata = snapshot
            .unique_node_by_automation_id("metadata")
            .context("missing readout")?;
        let Some(AutomationValue::Text(value)) = &metadata.value else {
            anyhow::bail!("missing separator metadata");
        };
        let actual: Value = serde_json::from_str(value)?;
        let expected = &states[phase];
        compare_rule(
            stock,
            stage,
            &actual["stockPointer"],
            &expected["stock"],
            phase,
        );
        compare_rule(
            rule,
            stage,
            &actual["rulePointer"],
            &expected["rule"],
            phase,
        );
        compare_rect(
            rectangle(mark.bounds, stage),
            &expected["mark"],
            phase,
            "mark",
        );
        assert_eq!(
            actual["orientation"], expected["rule"]["state"],
            "{phase}: orientation state"
        );
        assert_eq!(
            actual["events"], expected["events"],
            "{phase}: pointer routing"
        );
        match stable {
            Some(id) => assert_eq!(id, rule.id, "{phase}: retained authored root"),
            None => stable = Some(rule.id),
        }
    }
    println!("Authored Select Separator verified for {style}/{mode}");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Authored Select Separator".into(),
        width: 360,
        height: 200,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    let window = if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window.spawn_automation_test(
            1,
            AutomationScenario::new("select-authored-separator").step("Chromium comparison", run),
        )
    } else {
        window
    };
    AppRunner::new(Demo { window }).run(())
}
