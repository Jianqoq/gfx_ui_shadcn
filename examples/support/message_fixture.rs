//! Caller-authored composition, shared by the semantic and real-window acceptance paths.
use gfx_ui_shadcn::{
    bubble::{Bubble, BubbleContent, BubbleProps, BubbleVariant},
    data::{Attributes, DataAttributes},
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{DynChildren, GeometryHandle, Rect, Text},
        layout::StyleExt,
        lib::taffy::{AlignSelf, Dimension, Display},
        macros::component,
        prelude::*,
        var::{State, StateCell},
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    message::*,
    theme::Theme,
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc};

pub fn cases() -> Vec<Value> {
    serde_json::from_str(include_str!("../../reference/message-cases.json")).unwrap()
}
type Boxes = Rc<RefCell<Vec<(String, GeometryHandle)>>>;
#[derive(Clone)]
pub struct Fixture {
    pub align: StateCell<MessageAlign>,
    pub variant: StateCell<BubbleVariant>,
    pub width: StateCell<Dimension>,
    pub avatar: StateCell<Display>,
    pub footer: StateCell<Display>,
    pub tag_align: StateCell<Option<AlignSelf>>,
    direction: StateCell<LayoutDirection>,
    metadata_markers: StateCell<Display>,
    pub text: State<String>,
    pub name: State<String>,
    message_attrs: State<Attributes>,
    footer_attrs: State<Attributes>,
    tag_attrs: State<Attributes>,
    boxes: Boxes,
}
impl Default for Fixture {
    fn default() -> Self {
        Self {
            align: StateCell::new(MessageAlign::Start),
            variant: StateCell::new(BubbleVariant::Default),
            width: StateCell::new(Dimension::length(360.)),
            avatar: StateCell::new(flex()),
            footer: StateCell::new(flex()),
            tag_align: StateCell::new(Some(align_start())),
            direction: StateCell::new(LayoutDirection::Ltr),
            metadata_markers: StateCell::new(Display::None),
            text: State::new(String::new()),
            name: State::new(String::new()),
            message_attrs: State::new(Attributes::default()),
            footer_attrs: State::new(Attributes::default()),
            tag_attrs: State::new(Attributes::default()),
            boxes: Default::default(),
        }
    }
}
impl Fixture {
    pub fn apply(&self, input: &Value) {
        self.name.set(input["name"].as_str().unwrap().to_owned());
        self.align.set(if input["align"] == "end" {
            MessageAlign::End
        } else {
            MessageAlign::Start
        });
        self.variant.set(if input["variant"] == "ghost" {
            BubbleVariant::Ghost
        } else {
            BubbleVariant::Default
        });
        self.width
            .set(Dimension::length(input["width"].as_f64().unwrap() as f32));
        self.avatar.set(if input["avatar"].as_bool().unwrap() {
            flex()
        } else {
            Display::None
        });
        self.footer.set(if input["footer"].as_bool().unwrap() {
            flex()
        } else {
            Display::None
        });
        self.tag_align.set(Some(if input["tag_align"] == "stretch" {
            align_stretch()
        } else {
            align_start()
        }));
        self.direction.set(if input["dir"] == "rtl" {
            LayoutDirection::Rtl
        } else {
            LayoutDirection::Ltr
        });
        self.metadata_markers.set(if input["dir"].is_string() {
            Display::Block
        } else {
            Display::None
        });
        self.text.set(input["text"].as_str().unwrap().to_owned());
        let attrs = input["align_override"]
            .as_str()
            .map_or_else(Attributes::default, |v| {
                Attributes::default().with("align", v)
            });
        self.message_attrs.set(attrs);
        self.footer_attrs
            .set(Attributes::default().with("slot", input["footer_slot"].as_str().unwrap()));
        self.tag_attrs.set(
            input["tag_slot"]
                .as_str()
                .map_or_else(Attributes::default, |v| {
                    Attributes::default().with("slot", v)
                }),
        );
    }
    fn record(
        &self,
        c: &mut BuildContext,
        name: &str,
        w: &mut impl StyleExt,
    ) -> anyhow::Result<()> {
        w.automation_id(name);
        self.boxes
            .borrow_mut()
            .push((name.to_owned(), w.geometry_handle(c)?));
        Ok(())
    }
    pub fn read(&self, c: &BuildContext) -> anyhow::Result<Value> {
        let mut boxes = Vec::new();
        for (name, handle) in self.boxes.borrow().iter() {
            if (matches!(name.as_str(), "avatar" | "face")
                && self.avatar.get_val() == Display::None)
                || (name == "footer" && self.footer.get_val() == Display::None)
                || (matches!(name.as_str(), "author-marker" | "time-marker")
                    && self.metadata_markers.get_val() == Display::None)
            {
                continue;
            }
            let g = handle
                .snapshot(c.tree)?
                .ok_or_else(|| anyhow::anyhow!("Missing Message box {name}"))?;
            let b = g.transform.transform_rect_bbox(g.border_box);
            boxes.push(json!({"name": name, "x": b.x0, "y": b.y0, "width": b.width(), "height": b.height()}));
        }
        Ok(json!({"state": self.name.get(), "boxes": boxes}))
    }
}

#[component(hierarchy:root {group {message {avatar {face} content {header {author_marker author} bubble {bubble_content {body}} plain tagged footer {time_marker time}}}}})]
pub struct Scene {
    #[child]
    pub root: DynChildren,
    #[child]
    group: LayoutDirectionProvider<MessageGroup>,
    #[child]
    message: DataAttributes<Message>,
    #[child]
    avatar: MessageAvatar,
    #[child]
    face: Rect,
    #[child]
    content: MessageContent,
    #[child]
    header: MessageHeader,
    #[child]
    author_marker: Rect,
    #[child]
    author: Text,
    #[child]
    bubble: Bubble,
    #[child]
    bubble_content: BubbleContent,
    #[child]
    body: Text,
    #[child]
    plain: Rect,
    #[child]
    tagged: DataAttributes<Rect>,
    #[child]
    footer: DataAttributes<MessageFooter>,
    #[child]
    time_marker: Rect,
    #[child]
    time: Text,
    #[default(Fixture::default())]
    pub fixture: Fixture,
    #[default(State::new(String::new()))]
    readout: State<String>,
}
impl Scene {
    pub fn configure(&mut self, c: &mut BuildContext, theme: &Theme) -> anyhow::Result<()> {
        self.root
            .width(px(900.))
            .height(px(560.))
            .pad(px(24.))
            .display(flex())
            .flex_direction(flex_column());
        self.root
            .surface_mut()
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(c, self.root.id())?;
        self.root
            .automation_id("message-scene")
            .semantic_value(&self.readout);
        self.group.root.configure(c, theme)?;
        self.group.configure(c, &self.fixture.direction)?;
        self.group.width(&self.fixture.width);
        self.message.root.configure(
            c,
            theme,
            MessageProps {
                align_source: Some(&self.fixture.align),
                ..Default::default()
            },
        )?;
        self.avatar.configure(c, theme)?;
        self.avatar.root.display(&self.fixture.avatar);
        self.face
            .width(px(32.))
            .height(px(32.))
            .color(gfx_ui::Color::rgb(37, 99, 235));
        self.content.configure(c, theme)?;
        self.header.configure(c, theme)?;
        self.author.text("Ada".to_owned());
        self.bubble.configure(
            c,
            BubbleProps {
                variant_source: Some(&self.fixture.variant),
                ..Default::default()
            },
        )?;
        self.bubble_content.configure(c, theme)?;
        self.body.text(&self.fixture.text);
        self.plain
            .width(px(40.))
            .height(px(18.))
            .color(gfx_ui::Color::rgb(37, 99, 235));
        self.tagged
            .root
            .width(px(40.))
            .height(px(18.))
            .color(gfx_ui::Color::rgb(37, 99, 235));
        self.tagged.align_self(&self.fixture.tag_align);
        self.footer.root.configure(c, theme)?;
        self.footer.root.root.display(&self.fixture.footer);
        self.time.text("12:30".to_owned());
        for marker in [&mut self.author_marker, &mut self.time_marker] {
            marker
                .display(&self.fixture.metadata_markers)
                .width(px(9.))
                .height(px(8.))
                .color(gfx_ui::Color::rgb(37, 99, 235));
        }
        let f = &self.fixture;
        f.record(c, "group", self.group.as_mut())?;
        f.record(c, "message", self.message.as_mut())?;
        f.record(c, "avatar", self.avatar.as_mut())?;
        f.record(c, "face", self.face.as_mut())?;
        f.record(c, "content", self.content.as_mut())?;
        f.record(c, "header", self.header.as_mut())?;
        f.record(c, "author-marker", self.author_marker.as_mut())?;
        f.record(c, "bubble", self.bubble.as_mut())?;
        f.record(c, "bubble-content", self.bubble_content.as_mut())?;
        f.record(c, "plain", self.plain.as_mut())?;
        f.record(c, "tagged", self.tagged.as_mut())?;
        f.record(c, "footer", self.footer.as_mut())?;
        f.record(c, "time-marker", self.time_marker.as_mut())?;
        let mut commands = Vec::new();
        for input in cases() {
            let fixture = self.fixture.clone();
            commands.push(gfx_ui::Command::new(
                format!("message.{}", input["name"].as_str().unwrap()),
                "Change Message case",
                move |_| {
                    fixture.apply(&input);
                    Ok(())
                },
            ));
        }
        let (fixture, readout) = (self.fixture.clone(), self.readout.clone());
        commands.push(gfx_ui::Command::new(
            "message.read",
            "Read Message",
            move |e| {
                readout.set_if_changed(fixture.read(&e.build_context()?)?.to_string());
                Ok(())
            },
        ));
        let id = self.id();
        self.root.on_mounted(c, move |e| {
            let mut c = e.build_context()?;
            for command in &commands {
                c.register_command(id, command)?;
            }
            Ok(())
        });
        self.message.configure(c, &self.fixture.message_attrs)?;
        self.footer.configure(c, &self.fixture.footer_attrs)?;
        self.tagged.configure(c, &self.fixture.tag_attrs)?;
        self.fixture.apply(&cases()[0]);
        Ok(())
    }
}
