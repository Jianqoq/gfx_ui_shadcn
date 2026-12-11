//! Real Windows comparison for authored Select groups, label contents and mount order.
use anyhow::Context;
use gfx_ui_shadcn::{
    data::Attributes,
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::{DynChildren, DynSlot, DynSlotHandle, Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationNode, AutomationSnapshot, SemanticRole},
        var::{State, StateCell},
    },
    select::{
        Select, SelectContentProps, SelectEvents, SelectGroupPartProps, SelectGroupWithRoot,
        SelectItem, SelectItemProps, SelectLabel, SelectLabelWithRoot, SelectState, SelectTrigger,
        SelectTriggerProps, SelectValue,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc, time::Duration};

type Choice = &'static str;
type GroupCommand = fn(&GroupControls) -> anyhow::Result<()>;

#[component(hierarchy:root {mark prefix suffix})]
struct RichLabel {
    #[child]
    root: Rect,
    #[child]
    mark: Rect,
    #[child]
    prefix: Text,
    #[child]
    suffix: Text,
}

#[component(hierarchy:root {label item})]
struct InnerGroup {
    #[child]
    root: Rect,
    #[child]
    label: SelectLabel,
    #[child]
    item: SelectItem<Choice>,
}

#[component(hierarchy:root {primary secondary item inner})]
struct OuterGroup {
    #[child]
    root: Rect,
    #[child]
    primary: DynSlot,
    #[child]
    secondary: DynSlot,
    #[child]
    item: SelectItem<Choice>,
    #[child]
    inner: SelectGroupWithRoot<InnerGroup>,
}

#[derive(Clone)]
struct GroupControls {
    theme: Theme,
    caption: State<String>,
    primary: DynSlotHandle,
    secondary: DynSlotHandle,
}

impl GroupControls {
    fn attach_primary(&self) -> anyhow::Result<()> {
        let theme = self.theme.clone();
        let caption = self.caption.clone();
        self.primary
            .set_with::<SelectLabelWithRoot<RichLabel>, _>(move |label, ctx| {
                let attributes = State::new(Attributes::default().with("author", "primary"));
                label.configure_rendered(
                    ctx,
                    &theme,
                    None,
                    SelectGroupPartProps {
                        attributes: Some(&attributes),
                        ..Default::default()
                    },
                    |root| {
                        root.root
                            .automation_id("primary")
                            .flex_direction(flex_row())
                            .align_items(align_center())
                            .gap(px(6.));
                        root.mark
                            .automation_id("mark")
                            .width(px(12.))
                            .height(px(12.))
                            .flex_shrink(0.)
                            .color(theme.tokens.get_val().muted_foreground);
                        root.prefix.text(&caption);
                        root.suffix.text("markets".to_owned());
                    },
                )?;
                assert_eq!(label.id(), label.root.root.id());
                Ok(())
            })?;
        Ok(())
    }

    fn attach_secondary(&self) -> anyhow::Result<()> {
        let theme = self.theme.clone();
        self.secondary
            .set_with::<SelectLabel, _>(move |label, ctx| {
                configure_text(label, ctx, &theme, "secondary", "Watchlist")
            })?;
        Ok(())
    }
}

fn configure_text(
    label: &mut SelectLabel,
    ctx: &mut BuildContext,
    theme: &Theme,
    id: &str,
    name: &str,
) -> gfx_ui::errors::Result<()> {
    label.configure_rendered(ctx, theme, None, SelectGroupPartProps::default(), |text| {
        text.automation_id(id)
            .text(name.to_owned())
            .accessible_name(name);
    })
}

#[component(hierarchy:root {select trigger})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    select: Select<Choice>,
    #[child]
    trigger: SelectTrigger<Choice, SelectValue>,
}

fn profile() -> (String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
    )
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
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad_top(px(60.))
            .pad_left(px(40.))
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.id())?;
        let state = SelectState::new(Some("a"));
        state.open.set(true);
        state.modal.set(false);
        self.select
            .configure(ctx, &state, SelectEvents::default())?;
        let owner = self.select.context();
        self.trigger
            .configure(ctx, &theme, &owner, SelectTriggerProps::default())?;
        self.trigger.width(px(320.));
        self.trigger.content_mut().configure(ctx, &owner, "")?;

        let controls = Rc::new(RefCell::new(None));
        let output = controls.clone();
        let palette = theme.clone();
        self.select.set_content::<DynChildren, _>(
            ctx,
            &theme,
            SelectContentProps {
                align_item_with_trigger: false,
                viewport: Some(StateCell::new((520., 410.))),
                ..Default::default()
            },
            move |popup, _, owner| {
                let palette = palette.clone();
                let owner = owner.clone();
                let output = output.clone();
                popup
                    .body_mut()
                    .handle()
                    .push_with::<SelectGroupWithRoot<OuterGroup>, _>(move |group, ctx| {
                        let attributes = State::new(Attributes::default().with("author", "outer"));
                        group.configure_rendered(
                            ctx,
                            SelectGroupPartProps {
                                attributes: Some(&attributes),
                                ..Default::default()
                            },
                            |root| {
                                root.root.automation_id("outer");
                            },
                        )?;
                        assert_eq!(group.id(), group.root.root.id());
                        let root = &mut group.root;
                        root.item.configure(
                            ctx,
                            &palette,
                            &owner,
                            SelectItemProps::new("a", "AAPL"),
                        )?;
                        root.inner.configure_rendered(
                            ctx,
                            SelectGroupPartProps::default(),
                            |root| {
                                root.root.automation_id("inner");
                            },
                        )?;
                        configure_text(
                            &mut root.inner.root.label,
                            ctx,
                            &palette,
                            "inner-label",
                            "Crypto",
                        )?;
                        root.inner.root.item.configure(
                            ctx,
                            &palette,
                            &owner,
                            SelectItemProps::new("b", "BTC"),
                        )?;
                        let commands = GroupControls {
                            theme: palette.clone(),
                            primary: root.primary.handle(),
                            secondary: root.secondary.handle(),
                            caption: State::new(String::from("US")),
                        };
                        commands.attach_primary()?;
                        output.replace(Some(commands));
                        Ok(())
                    })
                    .map_err(anyhow::Error::new)?;
                Ok(())
            },
        )?;
        let commands: [(&str, GroupCommand); 6] = [
            ("rename", |controls| {
                controls.caption.set("European".into());
                Ok(())
            }),
            ("add-secondary", GroupControls::attach_secondary),
            ("rename-inactive", |controls| {
                controls.caption.set("Pacific".into());
                Ok(())
            }),
            ("remove-primary", |controls| {
                controls.primary.clear()?;
                Ok(())
            }),
            ("attach-primary", GroupControls::attach_primary),
            ("replace", |controls| {
                controls.caption.set("Global".into());
                controls.attach_primary()
            }),
        ];
        for (name, run) in commands {
            let controls = controls.clone();
            ctx.register_command(
                self.id(),
                &Command::new(name, name, move |_| {
                    let controls = controls.borrow();
                    run(controls.as_ref().context("Select groups are mounted")?)
                }),
            )?;
        }
        Ok(())
    }
}

fn referenced_name(snapshot: &AutomationSnapshot, label: &AutomationNode) -> String {
    if let Some(name) = &label.name {
        return name.clone();
    }
    label
        .children
        .iter()
        .filter_map(|child| {
            snapshot
                .nodes
                .iter()
                .find(|node| node.id == *child)?
                .name
                .as_deref()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn group_state(snapshot: &AutomationSnapshot, id: &str) -> anyhow::Result<Value> {
    let group = snapshot
        .unique_node_by_automation_id(id)
        .context("missing Group")?;
    assert_eq!(group.role, SemanticRole::Group);
    assert!(
        group.labelled_by.len() <= 1,
        "one GroupLabel owns the relation"
    );
    let label = group
        .labelled_by
        .first()
        .and_then(|id| snapshot.nodes.iter().find(|node| node.id == *id));
    if let Some(label) = label {
        assert_eq!(label.role, SemanticRole::Label);
    }
    Ok(json!({
        "label": label.and_then(|label| label.automation_id.as_deref()),
        "name": label.map(|label| referenced_name(snapshot, label)),
    }))
}

async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = profile();
    let browser: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/select-authored-group-browser.json"
    ))?;
    let expected = &browser["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["style"] == style && case["mode"] == mode)
        .context("browser profile")?["states"];
    let mut previous_primary = None;
    for (phase, command) in [
        ("initial", None),
        ("renamed", Some("rename")),
        ("secondary-added", Some("add-secondary")),
        ("inactive-renamed", Some("rename-inactive")),
        ("inactive-removed", Some("remove-primary")),
        ("primary-reattached", Some("attach-primary")),
        ("active-removed", Some("remove-primary")),
        ("primary-restored", Some("attach-primary")),
        ("primary-replaced", Some("replace")),
    ] {
        if let Some(command) = command {
            ui.invoke_command(command).await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        for group in ["outer", "inner"] {
            let actual = group_state(&snapshot, group)?;
            for key in ["label", "name"] {
                assert_eq!(
                    actual[key], expected[phase][group][key],
                    "{phase}: {group}: {key}"
                );
            }
        }
        let primary = snapshot.unique_node_by_automation_id("primary");
        assert_eq!(
            primary.is_none(),
            expected[phase]["primary"].is_null(),
            "{phase}: primary"
        );
        if let Some(primary) = primary {
            let group = snapshot
                .unique_node_by_automation_id("outer")
                .unwrap()
                .bounds;
            let glyph = snapshot
                .unique_node_by_automation_id("mark")
                .unwrap()
                .bounds;
            let box_ = primary.bounds;
            for (key, actual) in [
                ("labelX", box_.x - group.x),
                ("labelY", box_.y - group.y),
                ("height", box_.height),
                ("glyphX", glyph.x - box_.x),
                ("glyphY", glyph.y - box_.y),
                ("glyphWidth", glyph.width),
            ] {
                let browser = expected[phase]["primary"][key].as_f64().unwrap();
                assert!(
                    (f64::from(actual) - browser).abs() < 0.06,
                    "{phase}: {key}: native {actual}, browser {browser}"
                );
            }
            match phase {
                "renamed" | "secondary-added" | "inactive-renamed" => {
                    assert_eq!(Some(primary.id), previous_primary)
                }
                "primary-replaced" | "primary-reattached" | "primary-restored" => {
                    assert_ne!(Some(primary.id), previous_primary)
                }
                _ => {}
            }
            previous_primary = Some(primary.id);
        }
    }
    println!("Authored Select Group verified for {style}/{mode}");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Authored Select Group".into(),
        width: 520,
        height: 410,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    let window = if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window.spawn_automation_test(
            1,
            AutomationScenario::new("select-authored-group").step("Chromium comparison", run),
        )
    } else {
        window
    };
    AppRunner::new(Demo { window }).run(())
}
