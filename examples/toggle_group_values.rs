use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    checkable::ChangeDecision,
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationValue, SemanticRole},
        var::State,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
    toggle::{ToggleEvents, ToggleProps, ToggleState, ToggleVariant},
    toggle_group::{
        ToggleGroup, ToggleGroupEvents, ToggleGroupItem, ToggleGroupItemValue, ToggleGroupProps,
        ToggleGroupState,
    },
};
use std::{collections::HashMap, time::Duration};

fn item(
    theme: Theme,
    id: &'static str,
    label: &'static str,
) -> impl FnOnce(&mut Box<ToggleGroupItem>, &mut BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()>
{
    move |item, ctx| {
        item.configure(
            ctx,
            &theme,
            &ToggleState::default(),
            ToggleProps {
                label,
                ..Default::default()
            },
            ToggleEvents::default(),
        )?;
        item.automation_id(id);
        Ok(())
    }
}

#[component(hierarchy:root {group actions {reorder replace single} selection})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    group: ToggleGroup,
    #[child]
    actions: Rect,
    #[child]
    reorder: Button,
    #[child]
    replace: Button,
    #[child]
    single: Button,
    #[child]
    selection: Text,
    #[default(State::new("Selection values: 0".to_owned()))]
    caption: State<String>,
    #[default(State::new("[]".to_owned()))]
    raw_selection: State<String>,
}
impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let mode = if std::env::var_os("SHADCN_DARK").is_some() {
            Mode::Dark
        } else {
            Mode::Light
        };
        let theme = Theme::default();
        theme.set_mode(mode);
        theme.motion.set(MotionPolicy::Instant);
        if std::env::var_os("SHADCN_VEGA").is_some() {
            theme.style.set(Style::Vega);
        }
        let tokens = Tokens::neutral(mode);
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(16.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(tokens.background);
        self.actions.flex_direction(flex_row()).gap(px(8.0));

        let state = ToggleGroupState::default();
        state.multiple.set(true);
        let caption = self.caption.clone();
        let raw = self.raw_selection.clone();
        self.group.configure(
            &theme,
            &state,
            ToggleGroupProps {
                variant: Some(ToggleVariant::Outline),
                ..Default::default()
            },
            ToggleGroupEvents::new(move |value, _| {
                caption.set(format!("Selection values: {}", value.len()));
                raw.set(serde_json::to_string(value)?);
                Ok(ChangeDecision::Accept)
            }),
        )?;
        let handle = self.group.handle();
        handle.push_with(
            ToggleGroupItemValue::Automatic,
            item(theme.clone(), "implicit", "Auto"),
        )?;
        handle.push_with("", item(theme.clone(), "empty-a", "Empty A"))?;
        let second = handle
            .insert_with(2, "", item(theme.clone(), "empty-b", "Empty B"))?
            .0;
        handle.push_with("fixed", item(theme.clone(), "named", "Fixed"))?;

        let reorder = handle.clone();
        self.reorder.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Reorder",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                for id in reorder.child_ids() {
                    reorder.move_child(id, 0)?;
                }
                Ok(())
            }),
        )?;
        self.reorder.automation_id("reorder");
        let replacement_theme = theme.clone();
        self.replace.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Replace B",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                if handle.child_ids().contains(&second) {
                    handle.replace_with(
                        second,
                        "",
                        item(replacement_theme.clone(), "replacement", "Empty B"),
                    )?;
                }
                Ok(())
            }),
        )?;
        self.replace.automation_id("replace");
        self.single.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Single",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                state.multiple.set_if_changed(false);
                Ok(())
            }),
        )?;
        self.single.automation_id("single");
        self.selection
            .text(&self.caption)
            .semantic_value(&self.raw_selection)
            .automation_id("selection")
            .semantic_role(SemanticRole::Label)
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .color(tokens.foreground);
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct ToggleGroupValuesApp {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "shadcn/ui · ToggleGroup item values".into(),
        width: 450,
        height: 220,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("toggle-group-values").step(
            "Retained group item identities",
            |ui| async move {
                let style = if std::env::var_os("SHADCN_VEGA").is_some() {
                    "vega"
                } else {
                    "nova"
                };
                let mode = if std::env::var_os("SHADCN_DARK").is_some() {
                    "dark"
                } else {
                    "light"
                };
                let oracle: serde_json::Value = serde_json::from_str(include_str!(
                    "../tests/fixtures/toggle-group-values-browser.json"
                ))?;
                let report = oracle["reports"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|report| report["style"] == style && report["mode"] == mode)
                    .unwrap();
                let mut values = HashMap::<String, String>::new();
                let mut identities = HashMap::new();
                ui.wait_for_id("implicit").visible().await?;
                for expected in report["phases"].as_array().unwrap() {
                    let action = expected["action"].as_str();
                    if let Some(action) = action {
                        ui.find_by_id(action).await?.click().await?;
                    }
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let snapshot = ui.semantics_snapshot().await?;
                    let Some(AutomationValue::Text(raw)) = &snapshot
                        .unique_node_by_automation_id("selection")
                        .unwrap()
                        .value
                    else {
                        panic!("missing native group selection witness");
                    };
                    let actual: Vec<String> = serde_json::from_str(raw)?;
                    let selection = expected["selection"].as_array().unwrap();
                    assert_eq!(actual.len(), selection.len(), "{action:?}: group values");
                    for (value, key) in actual
                        .into_iter()
                        .zip(selection.iter().filter_map(serde_json::Value::as_str))
                    {
                        if let Some(known) = values.get(key) {
                            assert_eq!(known, &value, "{action:?}: {key} retained value");
                        } else {
                            assert!(
                                !value.is_empty() && !values.values().any(|known| known == &value),
                                "{action:?}: {key} unique value"
                            );
                            if key == "named" {
                                assert_eq!(value, "fixed");
                            }
                            values.insert(key.to_owned(), value);
                        }
                    }
                    let mut nodes = snapshot
                        .nodes
                        .iter()
                        .filter(|node| node.pressed.is_some())
                        .collect::<Vec<_>>();
                    nodes.sort_by(|a, b| a.bounds.x.total_cmp(&b.bounds.x));
                    let items = expected["items"].as_array().unwrap();
                    assert_eq!(nodes.len(), items.len(), "{action:?}: number of items");
                    for (node, item) in nodes.into_iter().zip(items) {
                        let key = item["id"].as_str().unwrap();
                        assert_eq!(
                            node.automation_id.as_deref(),
                            Some(key),
                            "{action:?}: item order"
                        );
                        assert_eq!(
                            node.pressed,
                            item["pressed"].as_bool(),
                            "{action:?}: {key} pressed"
                        );
                        let identity = item["identity"].as_u64().unwrap();
                        if let Some(id) = identities.get(&identity) {
                            assert_eq!(*id, node.id, "{action:?}: {key} retained node");
                        } else {
                            assert!(
                                !identities.values().any(|id| *id == node.id),
                                "{action:?}: replacement node"
                            );
                            identities.insert(identity, node.id);
                        }
                    }
                    if action == Some("replacement") {
                        ui.move_mouse((420.0, 190.0)).await?;
                        ui.wait_until_idle(Duration::from_secs(2)).await?;
                        ui.screenshot_full().await?.save(format!(
                            "artifacts/native-toggle-group-values-{style}-{mode}.png"
                        ))?;
                    }
                }
                Ok(())
            },
        ),
    );
    AppRunner::new(ToggleGroupValuesApp { window }).run(())
}
