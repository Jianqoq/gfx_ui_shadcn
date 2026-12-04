//! Development-only authored properties and events for the independent Slider alignment matrix.
use gfx_ui_shadcn::{
    checkable::ChangeDecision,
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        build::{BuildContext, Widget},
        layout::StyleExt,
        prelude::*,
        var::{State, StateCell},
    },
    slider::*,
    theme::Theme,
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc};
#[derive(Clone)]
pub struct Authored {
    pub state: SliderState,
    pub context: StateCell<Direction>,
    pub width: StateCell<gfx_ui_shadcn::gfx_ui::lib::taffy::Dimension>,
    pub height: StateCell<gfx_ui_shadcn::gfx_ui::lib::taffy::Dimension>,
    props: Rc<RefCell<Value>>,
}
pub fn value(v: &Value) -> SliderValue {
    if let Some(values) = v.as_array() {
        SliderValue::Array(values.iter().map(|n| n.as_f64().unwrap()).collect())
    } else {
        SliderValue::Scalar(v.as_f64().unwrap())
    }
}
fn json_value(v: &SliderValue) -> Value {
    match v {
        SliderValue::Scalar(n) => json!(n),
        SliderValue::Array(values) => json!(values),
    }
}
fn reason(r: SliderChangeReason) -> &'static str {
    match r {
        SliderChangeReason::Keyboard => "keyboard",
        SliderChangeReason::InputChange => "input-change",
        SliderChangeReason::TrackPress => "track-press",
        SliderChangeReason::Drag => "drag",
    }
}
impl Authored {
    pub fn new(initial: &Value) -> Self {
        let mut props = json!({"min":0,"max":100,"step":1,"orientation":"horizontal","alignment":"edge","css":"ltr","context":"ltr","width":320,"height":240,"disabled":false});
        props
            .as_object_mut()
            .unwrap()
            .extend(initial.as_object().unwrap().clone());
        let state = SliderState::controlled(State::new(value(&props["value"])));
        state.locale.set("en-US".into());
        let result = Self {
            state,
            context: StateCell::default(),
            width: StateCell::new(gfx_ui_shadcn::gfx_ui::lib::taffy::Dimension::auto()),
            height: StateCell::new(gfx_ui_shadcn::gfx_ui::lib::taffy::Dimension::auto()),
            props: Rc::new(RefCell::new(props)),
        };
        result.apply(&json!({}));
        result
    }
    pub fn apply(&self, patch: &Value) {
        let mut props = self.props.borrow_mut();
        props
            .as_object_mut()
            .unwrap()
            .extend(patch.as_object().unwrap().clone());
        if let Some(v) = patch.get("value") {
            self.state.set_value(value(v));
        }
        self.state.scale.set_if_changed(SliderScale {
            min: props["min"].as_f64().unwrap(),
            max: props["max"].as_f64().unwrap(),
            step: props["step"].as_f64().unwrap(),
            ..Default::default()
        });
        let vertical = props["orientation"] == "vertical";
        self.state.orientation.set_if_changed(if vertical {
            SliderOrientation::Vertical
        } else {
            SliderOrientation::Horizontal
        });
        self.state
            .thumb_alignment
            .set_if_changed(match props["alignment"].as_str().unwrap() {
                "center" => SliderThumbAlignment::Center,
                "edge" => SliderThumbAlignment::Edge,
                "edge-client-only" => SliderThumbAlignment::EdgeClientOnly,
                _ => panic!("Unknown authored alignment"),
            });
        self.state
            .disabled
            .set_if_changed(props["disabled"] == true);
        self.state
            .css_direction
            .set_if_changed(Some(if props["css"] == "rtl" {
                Direction::Rtl
            } else {
                Direction::Ltr
            }));
        self.context.set_if_changed(if props["context"] == "rtl" {
            Direction::Rtl
        } else {
            Direction::Ltr
        });
        self.width
            .set_if_changed(gfx_ui_shadcn::gfx_ui::lib::taffy::Dimension::length(
                props["width"].as_f64().unwrap() as f32,
            ));
        self.height.set_if_changed(if vertical {
            gfx_ui_shadcn::gfx_ui::lib::taffy::Dimension::length(
                props["height"].as_f64().unwrap() as f32
            )
        } else {
            gfx_ui_shadcn::gfx_ui::lib::taffy::Dimension::auto()
        });
    }
    pub fn configure(
        &self,
        ctx: &mut BuildContext,
        scope: &mut DirectionProvider<Slider>,
        theme: &Theme,
        events: Rc<RefCell<Vec<Value>>>,
    ) -> anyhow::Result<()> {
        scope.configure(ctx, Some(&self.context))?;
        let state = self.state.clone();
        let output = events.clone();
        let callbacks = SliderEvents {
            on_value_change: Some(Rc::new(move |c| {
                output.borrow_mut().push(json!({"kind":"change","value":json_value(&c.value),"reason":reason(c.reason),"index":c.active_thumb_index}));
                state.set_value(c.value.clone());
                Ok(ChangeDecision::Accept)
            })),
            on_value_committed: Some(Rc::new(move |c| {
                events.borrow_mut().push(
                    json!({"kind":"commit","value":json_value(&c.value),"reason":reason(c.reason)}),
                );
                Ok(())
            })),
        };
        scope
            .root
            .configure(ctx, theme, &self.state, SliderProps::default(), callbacks)?;
        scope
            .root
            .position(absolute())
            .inset_left(px(32.))
            .inset_top(px(48.))
            .width(&self.width)
            .height(&self.height)
            .automation_id("slider");
        scope.root.control_mut().automation_id("control");
        scope.root.track_mut().automation_id("track");
        scope.root.indicator_mut().automation_id("range");
        Ok(())
    }
    pub fn read(
        &self,
        context: &SliderContext,
        events: &Rc<RefCell<Vec<Value>>>,
    ) -> anyhow::Result<Value> {
        Ok(
            json!({"value":json_value(&self.state.value().unwrap()),"alignment":self.props.borrow()["alignment"],
            "entries":context.form_snapshot(Some("allocation"))?.entries,"events":events.borrow().clone()}),
        )
    }
}
