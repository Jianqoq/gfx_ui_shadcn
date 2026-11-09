//! Authored development scene: real native widgets and metadata, never source-filled output.
use gfx_ui_shadcn::{
    checkable::ChangeDecision,
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        ids::ElementId,
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::{
            AutomationBounds, AutomationNode, AutomationSnapshot, AutomationValue, SemanticRole,
        },
        var::State,
    },
    slider::{Slider, SliderEvents, SliderOrientation, SliderProps, SliderState, SliderValue},
    theme::{FONT_FAMILY, Theme},
};
use serde_json::{Value, json};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};
#[derive(Clone)]
pub struct Authored {
    pub state: SliderState,
    label: State<String>,
    labels: State<Vec<ElementId>>,
    descriptions: State<Vec<ElementId>>,
    label_text: State<String>,
    description_text: State<String>,
    targets: BTreeMap<&'static str, ElementId>,
    events: Rc<RefCell<Vec<Value>>>,
}
fn slider_value(v: &Value) -> SliderValue {
    match v.as_array() {
        Some(v) => SliderValue::Array(v.iter().map(|n| n.as_f64().unwrap()).collect()),
        None => SliderValue::Scalar(v.as_f64().unwrap()),
    }
}
impl Authored {
    fn new(initial: &Value, targets: BTreeMap<&'static str, ElementId>) -> Self {
        let state = SliderState::controlled(State::new(slider_value(&initial["value"])));
        state.locale.set("en-US".into());
        state.disabled.set(initial["disabled"] == true);
        state
            .orientation
            .set(if initial["orientation"] == "vertical" {
                SliderOrientation::Vertical
            } else {
                SliderOrientation::Horizontal
            });
        let result = Self {
            state,
            label: State::default(),
            labels: State::default(),
            descriptions: State::default(),
            label_text: State::new("Trade risk".into()),
            description_text: State::new("Choose allocation.".into()),
            targets,
            events: Rc::default(),
        };
        result.apply(initial);
        result
    }
    pub fn apply(&self, patch: &Value) {
        if let Some(value) = patch.get("value") {
            self.state.set_value(slider_value(value));
        }
        if let Some(value) = patch.get("label") {
            self.label.set(value.as_str().unwrap_or("").into());
        }
        for (key, target) in [
            ("labelText", &self.label_text),
            ("descriptionText", &self.description_text),
        ] {
            if let Some(value) = patch.get(key) {
                target.set(value.as_str().unwrap().into());
            }
        }
        for (key, target) in [
            ("labels", &self.labels),
            ("descriptions", &self.descriptions),
        ] {
            if let Some(value) = patch.get(key) {
                target.set(
                    value
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|name| self.targets.get(name.as_str().unwrap()).copied())
                        .collect(),
                );
            }
        }
    }
    fn events(&self) -> SliderEvents {
        let changes = self.events.clone();
        let commits = self.events.clone();
        SliderEvents {
            on_value_change: Some(Rc::new(move |c| {
                changes.borrow_mut().push(json!({"kind":"change","value":format!("{:?}",c.value),"reason":format!("{:?}",c.reason)}));
                Ok(ChangeDecision::Accept)
            })),
            on_value_committed: Some(Rc::new(move |c| {
                commits.borrow_mut().push(json!({"kind":"commit","value":format!("{:?}",c.value),"reason":format!("{:?}",c.reason)}));
                Ok(())
            })),
        }
    }
    pub fn state_json(&self, slider: &Slider) -> anyhow::Result<Value> {
        let value = match self.state.value().unwrap() {
            SliderValue::Scalar(n) => json!(n),
            SliderValue::Array(v) => json!(v),
        };
        Ok(
            json!({"value":value,"entries":slider.context().form_snapshot(Some("allocation"))?.entries,"events":self.events.borrow().clone()}),
        )
    }
}
#[component(hierarchy:root {label_a label_b desc_a desc_b slider})]
pub struct Case {
    #[child]
    pub root: Rect,
    #[child]
    pub label_a: Text,
    #[child]
    pub label_b: Text,
    #[child]
    pub desc_a: Text,
    #[child]
    pub desc_b: Text,
    #[child]
    pub slider: Slider,
    #[default(None)]
    pub authored: Option<Authored>,
}
impl Case {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        initial: &Value,
    ) -> anyhow::Result<()> {
        let authored = Authored::new(
            initial,
            BTreeMap::from([
                ("label-a", self.label_a.id()),
                ("label-b", self.label_b.id()),
                ("desc-a", self.desc_a.id()),
                ("desc-b", self.desc_b.id()),
            ]),
        );
        self.root
            .display(gfx_ui::lib::taffy::Display::Block)
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        self.label_a
            .text(&authored.label_text)
            .accessible_name(&authored.label_text);
        self.label_b
            .text("Allocation".to_owned())
            .accessible_name("Allocation");
        self.desc_a
            .text(&authored.description_text)
            .accessible_name(&authored.description_text);
        self.desc_b
            .text("Percent of account.".to_owned())
            .accessible_name("Percent of account.");
        for (text, name, x, y) in [
            (&mut self.label_a, "label-a", 32., 12.),
            (&mut self.label_b, "label-b", 200., 12.),
            (&mut self.desc_a, "desc-a", 32., 300.),
            (&mut self.desc_b, "desc-b", 32., 330.),
        ] {
            text.position(absolute())
                .inset_left(px(x))
                .inset_top(px(y))
                .family(FONT_FAMILY)
                .font_size(14.)
                .line_height(20.)
                .color(theme.tokens.get_val().foreground)
                .automation_id(name);
        }
        self.slider.configure(
            ctx,
            theme,
            &authored.state,
            SliderProps {
                labelled_by: Some((&authored.labels).into()),
                described_by: Some((&authored.descriptions).into()),
                ..Default::default()
            },
            authored.events(),
        )?;
        let vertical = authored.state.orientation.get_val() == SliderOrientation::Vertical;
        self.slider
            .position(absolute())
            .inset_left(px(32.))
            .inset_top(px(64.))
            .width(px(if vertical { 32. } else { 320. }))
            .accessible_name(&authored.label)
            .automation_id("slider");
        if vertical {
            self.slider.height(px(200.));
        }
        self.authored = Some(authored);
        Ok(())
    }
}
fn bounds(b: AutomationBounds) -> Value {
    json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height})
}
pub fn project(snapshot: &AutomationSnapshot, mut state: Value) -> anyhow::Result<Value> {
    let relation = |ids: &[gfx_ui::semantics::AutomationNodeId]| -> Vec<String> {
        ids.iter()
            .map(|id| {
                snapshot
                    .nodes
                    .iter()
                    .find(|n| n.id == *id)
                    .unwrap()
                    .automation_id
                    .clone()
                    .expect("unnamed relation target")
            })
            .collect()
    };
    let metadata = |node: &AutomationNode| {
        json!({"label":node.name.as_deref().unwrap_or(""),
  "labels":relation(&node.labelled_by),"descriptions":relation(&node.described_by),"box":bounds(node.bounds)})
    };
    let root = snapshot
        .unique_node_by_automation_id("slider")
        .ok_or_else(|| anyhow::anyhow!("Missing native Slider Root"))?;
    state["root"] = metadata(root);
    state["root"]["role"] = json!(if root.role == SemanticRole::Group {
        "group"
    } else {
        "unexpected"
    });
    state["labels"] = json!(
        ["label-a", "label-b", "desc-a", "desc-b"]
            .map(|id| {
                let node = snapshot.unique_node_by_automation_id(id).unwrap();
                (id, node.name.clone().unwrap_or_default())
            })
            .into_iter()
            .collect::<BTreeMap<_, _>>()
    );
    state["thumbs"] = Value::Array(
        snapshot
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::Slider)
            .map(|n| {
                let mut data = metadata(n);
                data["id"] = json!(format!("{:?}", n.id));
                data["now"] = json!(match n.value {
                    Some(AutomationValue::Number(n)) => Some(n),
                    _ => None,
                });
                data["text"] = json!(n.value_text);
                data["disabled"] = json!(!n.value_settable);
                data["focused"] = json!(n.focused);
                data
            })
            .collect(),
    );
    Ok(state)
}
