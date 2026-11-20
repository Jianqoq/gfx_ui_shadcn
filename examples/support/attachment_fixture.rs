//! Actual Attachment parts; no source JSON drives native geometry or composition.
use gfx_ui_shadcn::{
    attachment::*,
    button::ButtonEvents,
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{DynChildren, GeometryHandle, Svg, Text},
        input::{ElementState, Key, NamedKey},
        layout::StyleExt,
        lib::taffy::{Dimension, LengthPercentageAuto},
        macros::component,
        prelude::*,
        utils::brush::ImageBrush,
        var::{State, StateCell},
    },
    input::{Input, InputEvents, InputProps, InputState},
    spinner::Spinner,
    theme::Theme,
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc};
const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M12 3v18M3 12h18"/></svg>"#;
pub fn captures_image_lifecycle() -> bool {
    std::env::var_os("SHADCN_CAPTURE_IMAGE_LIFECYCLE").is_some()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaComposition {
    Direct,
    Wrapped,
    Authored,
}

pub fn svg_composition() -> Option<MediaComposition> {
    media_composition("SHADCN_CAPTURE_ATTACHMENT_SVG")
}

pub fn spinner_composition() -> Option<MediaComposition> {
    media_composition("SHADCN_CAPTURE_ATTACHMENT_SPINNER")
}

fn media_composition(variable: &str) -> Option<MediaComposition> {
    match std::env::var(variable).as_deref() {
        Ok("direct") => Some(MediaComposition::Direct),
        Ok("wrapped") => Some(MediaComposition::Wrapped),
        Ok("authored") => Some(MediaComposition::Authored),
        _ => None,
    }
}

fn compose_svg(
    media: &AttachmentMedia,
    name: &str,
    composition: MediaComposition,
) -> anyhow::Result<()> {
    const MARKER: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="currentColor" d="M4 4h16v16H4z"/></svg>"#;
    let id = format!("{name}-svg");
    let install = move |svg: &mut Box<Svg>, _: &mut BuildContext| {
        svg.automation_id(id);
        svg.data(MARKER)?;
        if composition == MediaComposition::Authored {
            svg.width(px(29.)).height(px(21.));
        }
        Ok(())
    };
    let host = media.root.handle();
    if composition == MediaComposition::Wrapped {
        host.push_with::<DynChildren, _>(move |wrapper, _| {
            wrapper.align_items(align_center());
            wrapper
                .handle()
                .push_with::<Svg, _>(install)
                .map_err(anyhow::Error::from)?;
            Ok(())
        })?;
    } else {
        host.push_with::<Svg, _>(install)?;
    }
    Ok(())
}

fn compose_spinner(
    media: &AttachmentMedia,
    name: &str,
    theme: &Theme,
    composition: MediaComposition,
) -> anyhow::Result<()> {
    let id = format!("{name}-spinner");
    let theme = theme.clone();
    let install = move |spinner: &mut Box<Spinner>, ctx: &mut BuildContext| {
        spinner.configure(ctx, &theme, Default::default())?;
        spinner.root.automation_id(id);
        if composition == MediaComposition::Authored {
            spinner.root.width(px(18.)).height(px(20.));
        }
        Ok(())
    };
    let host = media.root.handle();
    if composition == MediaComposition::Wrapped {
        host.push_with::<DynChildren, _>(move |wrapper, _| {
            wrapper.align_items(align_center());
            wrapper
                .handle()
                .push_with::<Spinner, _>(install)
                .map_err(anyhow::Error::from)?;
            Ok(())
        })?;
    } else {
        host.push_with::<Spinner, _>(install)?;
    }
    Ok(())
}

type NamedGeometry = Rc<RefCell<Vec<(String, GeometryHandle)>>>;
#[derive(Clone)]
pub struct Fixture {
    pub state: StateCell<AttachmentState>,
    pub disabled: StateCell<bool>,
    pub width: StateCell<Dimension>,
    image: State<AttachmentImageSource>,
    pub events: Rc<RefCell<Vec<String>>>,
    boxes: NamedGeometry,
}
impl Default for Fixture {
    fn default() -> Self {
        Self {
            state: StateCell::new(AttachmentState::Done),
            disabled: StateCell::new(false),
            width: StateCell::new(Dimension::length(264.)),
            image: State::new(AttachmentImageSource::Loading),
            events: Default::default(),
            boxes: Default::default(),
        }
    }
}
impl Fixture {
    fn record(
        &self,
        c: &mut BuildContext,
        name: &str,
        w: &mut impl StyleExt,
    ) -> anyhow::Result<()> {
        w.automation_id(name);
        self.boxes
            .borrow_mut()
            .push((name.into(), w.geometry_handle(c)?));
        Ok(())
    }
    pub fn apply(&self, command: &str) {
        match command {
            "done" => self.state.set(AttachmentState::Done),
            "idle" => self.state.set(AttachmentState::Idle),
            "uploading" => self.state.set(AttachmentState::Uploading),
            "processing" => self.state.set(AttachmentState::Processing),
            "error" => self.state.set(AttachmentState::Error),
            "disabled" => self.disabled.set(true),
            "resize" => self.width.set(Dimension::length(180.)),
            "reset" => {
                self.state.set(AttachmentState::Done);
                self.disabled.set(false);
                self.width.set(Dimension::length(264.));
                self.events.borrow_mut().clear();
            }
            _ => panic!("unknown fixture command"),
        }
    }
    pub fn read(&self, c: &BuildContext) -> anyhow::Result<Value> {
        let boxes = self
            .boxes
            .borrow()
            .iter()
            .map(|(name, h)| {
                let g = h
                    .snapshot(c.tree)?
                    .ok_or_else(|| anyhow::anyhow!("Missing attachment box {name}"))?;
                let b = g.transform.transform_rect_bbox(g.border_box);
                Ok(json!({"name":name,"x":b.x0,"y":b.y0,"width":b.width(),"height":b.height()}))
            })
            .collect::<anyhow::Result<Vec<Value>>>()?;
        Ok(
            json!({"boxes":boxes,"state":{"state":self.state.get_val().as_str(),"disabled":self.disabled.get_val(),"width":if self.width.get_val()==Dimension::length(264.){264}else{180},"events":*self.events.borrow()}}),
        )
    }
}
#[derive(Clone, Copy)]
struct Spec {
    size: AttachmentSize,
    orientation: AttachmentOrientation,
    content: bool,
    media: bool,
    image: bool,
    interactive: bool,
}
impl Default for Spec {
    fn default() -> Self {
        Self {
            size: AttachmentSize::Default,
            orientation: AttachmentOrientation::Horizontal,
            content: true,
            media: true,
            image: false,
            interactive: true,
        }
    }
}
fn striped_image(portrait: bool, center: [u8; 4]) -> anyhow::Result<ImageBrush> {
    let (width, height) = if portrait { (40, 120) } else { (120, 40) };
    let rgba = (0..height)
        .flat_map(|y| {
            (0..width).flat_map(move |x| {
                let position = if portrait { y } else { x };
                if (40..80).contains(&position) {
                    center
                } else {
                    [224, 32, 37, 255]
                }
            })
        })
        .collect();
    ImageBrush::from_rgba8(width, height, rgba)
}

fn item(host: &DynChildren, t: &Theme, f: &Fixture, name: &str, spec: Spec) -> anyhow::Result<()> {
    let (t, f, name) = (t.clone(), f.clone(), name.to_owned());
    host.handle()
        .push_with::<Attachment, _>(move |a, c| {
            a.configure(
                c,
                &t,
                AttachmentProps {
                    state_source: Some(&f.state),
                    size: spec.size,
                    orientation: spec.orientation,
                    ..Default::default()
                },
            )
            .map_err(anyhow::Error::from)?;
            if spec.orientation == AttachmentOrientation::Horizontal && spec.content {
                a.width(&f.width);
            }
            f.record(c, &name, a.as_mut())?;
            if spec.media {
                let (t, f, n) = (t.clone(), f.clone(), name.clone());
                a.root
                    .handle()
                    .push_with::<AttachmentMedia, _>(move |m, c| {
                        let svg = (!spec.image).then(svg_composition).flatten();
                        let spinner = (!spec.image).then(spinner_composition).flatten();
                        m.configure(
                            c,
                            &t,
                            AttachmentMediaProps {
                                variant: if spec.image {
                                    AttachmentMediaVariant::Image
                                } else {
                                    AttachmentMediaVariant::Icon
                                },
                                icon: (!spec.image && svg.is_none() && spinner.is_none())
                                    .then_some(ICON),
                                ..Default::default()
                            },
                        )
                        .map_err(anyhow::Error::from)?;
                        f.record(c, &format!("{n}-media"), m.as_mut())?;
                        if let Some(composition) = spinner {
                            compose_spinner(m, &n, &t, composition)?;
                        } else if let Some(composition) = svg {
                            compose_svg(m, &n, composition)?;
                        }
                        if spec.image {
                            m.root
                                .handle()
                                .push_with::<AttachmentImage, _>({
                                    let source = f.image.clone();
                                    move |image, ctx| {
                                        if captures_image_lifecycle() {
                                            image.root.automation_id("attachment-decoded-image");
                                            image.bind_source(ctx, &source, Some("Blue attachment"))
                                        } else {
                                            let portrait =
                                                std::env::var_os("SHADCN_IMAGE_PORTRAIT").is_some();
                                            let brush =
                                                striped_image(portrait, [37, 99, 235, 255])?;
                                            image.configure(ctx, &brush, Some("Blue attachment"))
                                        }
                                    }
                                })
                                .map_err(anyhow::Error::from)?;
                        }
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
            }
            if spec.content {
                let (t, f, n) = (t.clone(), f.clone(), name.clone());
                a.root
                    .handle()
                    .push_with::<AttachmentContent, _>(move |content, c| {
                        content.configure(c, &t)?;
                        f.record(c, &format!("{n}-content"), content.as_mut())?;
                        {
                            let (t, f, n2) = (t.clone(), f.clone(), n.clone());
                            content
                                .root
                                .handle()
                                .push_with::<AttachmentTitle, _>(move |title, c| {
                                    title.configure(c, &t)?;
                                    f.record(c, &format!("{n2}-title"), title.as_mut())?;
                                    title
                                        .root
                                        .handle()
                                        .push_with::<Text, _>(|v, _| {
                                            v.text("Report.pdf".to_owned());
                                            Ok(())
                                        })
                                        .map_err(anyhow::Error::from)?;
                                    Ok(())
                                })
                                .map_err(anyhow::Error::from)?;
                        }
                        let (t, f, n2) = (t.clone(), f.clone(), n.clone());
                        content
                            .root
                            .handle()
                            .push_with::<AttachmentDescription, _>(move |desc, c| {
                                desc.configure(c, &t)?;
                                f.record(c, &format!("{n2}-description"), desc.as_mut())?;
                                desc.root
                                    .handle()
                                    .push_with::<Text, _>(|v, _| {
                                        v.text("2.4 MB".to_owned());
                                        Ok(())
                                    })
                                    .map_err(anyhow::Error::from)?;
                                Ok(())
                            })
                            .map_err(anyhow::Error::from)?;
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
            }
            if spec.interactive {
                {
                    let (t, f, n) = (t.clone(), f.clone(), name.clone());
                    a.root
                        .handle()
                        .push_with::<AttachmentActions, _>(move |actions, c| {
                            actions.configure(c, &t)?;
                            f.record(c, &format!("{n}-actions"), actions.as_mut())?;
                            let (t, f, n) = (t.clone(), f.clone(), n.clone());
                            actions
                                .root
                                .handle()
                                .push_with::<AttachmentAction, _>(move |action, c| {
                                    let (events, label) = (f.events.clone(), format!("remove:{n}"));
                                    action.configure(
                                        c,
                                        &t,
                                        AttachmentActionProps {
                                            accessible_name: Some(&format!("Remove {n}")),
                                            leading_icon: Some(ICON),
                                            disabled: Some(&f.disabled),
                                            ..Default::default()
                                        },
                                        ButtonEvents::new(move |_| {
                                            events.borrow_mut().push(label.clone());
                                            Ok(())
                                        }),
                                    )?;
                                    f.record(c, &format!("{n}-action"), action.as_mut())?;
                                    Ok(())
                                })
                                .map_err(anyhow::Error::from)?;
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                }
                let (f, n) = (f.clone(), name.clone());
                a.root
                    .handle()
                    .push_with::<AttachmentTrigger, _>(move |trigger, c| {
                        let (events, label) = (f.events.clone(), format!("open:{n}"));
                        trigger.configure(
                            c,
                            AttachmentTriggerProps {
                                accessible_name: &format!("Open {n}"),
                                disabled: Some(&f.disabled),
                            },
                            ButtonEvents::new(move |_| {
                                events.borrow_mut().push(label.clone());
                                Ok(())
                            }),
                        )?;
                        f.record(c, &format!("{n}-trigger"), trigger.as_mut())?;
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
            }
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    Ok(())
}
#[component(hierarchy:root)]
pub struct Case {
    #[child]
    pub root: DynChildren,
    #[default(Fixture::default())]
    pub fixture: Fixture,
    #[default(State::new(String::new()))]
    readout: State<String>,
}
impl Case {
    pub fn configure(&mut self, c: &mut BuildContext, t: &Theme) -> anyhow::Result<()> {
        self.root
            .width(px(900.))
            .height(px(900.))
            .pad(px(24.))
            .display(flex())
            .flex_direction(flex_column())
            .gap(px(20.))
            .align_items(align_start());
        self.root.surface_mut().color(t.tokens.get_val().background);
        t.provide_text_style(c, self.root.id())?;
        self.root
            .automation_id("attachment-case")
            .semantic_value(&self.readout);
        if let Some(direction) = super::group_focus_capture::direction() {
            return super::group_focus_capture::configure(&self.root, t, direction);
        }
        for row in ["horizontal", "vertical", "extras"] {
            let (t, f) = (t.clone(), self.fixture.clone());
            self.root
                .handle()
                .push_with::<DynChildren, _>(move |host, c| {
                    host.display(flex()).gap(px(16.)).align_items(align_start());
                    host.surface_mut().color(gfx_ui::Color::TRANSPARENT);
                    f.record(c, row, host.as_mut())?;
                    if row == "extras" {
                        item(
                            host.as_ref(),
                            &t,
                            &f,
                            "media-only",
                            Spec {
                                content: false,
                                interactive: false,
                                ..Default::default()
                            },
                        )?;
                        item(
                            host.as_ref(),
                            &t,
                            &f,
                            "content-only",
                            Spec {
                                media: false,
                                interactive: false,
                                ..Default::default()
                            },
                        )?;
                        item(
                            host.as_ref(),
                            &t,
                            &f,
                            "no-media",
                            Spec {
                                media: false,
                                ..Default::default()
                            },
                        )?;
                    } else {
                        for size in [
                            AttachmentSize::Default,
                            AttachmentSize::Sm,
                            AttachmentSize::Xs,
                        ] {
                            let vertical = row == "vertical";
                            item(
                                host.as_ref(),
                                &t,
                                &f,
                                &format!("{}-{}", if vertical { "v" } else { "h" }, size.as_str()),
                                Spec {
                                    size,
                                    orientation: if vertical {
                                        AttachmentOrientation::Vertical
                                    } else {
                                        AttachmentOrientation::Horizontal
                                    },
                                    ..Default::default()
                                },
                            )?;
                        }
                        if row == "vertical" {
                            item(
                                host.as_ref(),
                                &t,
                                &f,
                                "image",
                                Spec {
                                    orientation: AttachmentOrientation::Vertical,
                                    image: true,
                                    ..Default::default()
                                },
                            )?;
                        }
                    }
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
        }
        let (t, f) = (t.clone(), self.fixture.clone());
        self.root
            .handle()
            .push_with::<AttachmentGroup, _>(move |group, c| {
                group.configure_with_theme(c, &t)?;
                group.width(px(340.));
                f.record(c, "group", group.as_mut())?;
                let content = group.inner.content.handle();
                let keyboard_theme = t.clone();
                let keyboard_events = f.events.clone();
                let command = gfx_ui::Command::new(
                    "attachment.keyboard-add-controls",
                    "Add focusable descendants to the existing group",
                    move |_| {
                        for (name, left) in [
                            ("group-native-control-first", 276.),
                            ("group-native-control-second", 552.),
                        ] {
                            content.push_with::<AttachmentTrigger, _>(move |control, ctx| {
                                control.configure(
                                    ctx,
                                    AttachmentTriggerProps {
                                        accessible_name: "Open attachment",
                                        ..Default::default()
                                    },
                                    ButtonEvents::default(),
                                )?;
                                control.automation_id(name);
                                control
                                    .inset_left(px(left))
                                    .inset_top(px(6.))
                                    .inset_right(LengthPercentageAuto::auto())
                                    .inset_bottom(LengthPercentageAuto::auto())
                                    .width(px(264.))
                                    .height(px(18.));
                                Ok(())
                            })?;
                        }
                        let theme = keyboard_theme.clone();
                        content.push_with::<Input, _>(move |editor, ctx| {
                            let text = InputState::new("Filename");
                            editor.configure(
                                ctx,
                                &theme,
                                &text,
                                InputProps::default(),
                                InputEvents::default(),
                            )?;
                            editor.automation_id("group-native-editor");
                            editor
                                .position(absolute())
                                .inset_left(px(300.))
                                .inset_top(px(6.))
                                .width(px(120.));
                            Ok(())
                        })?;
                        let events = keyboard_events.clone();
                        content.push_with::<AttachmentTrigger, _>(move |control, ctx| {
                            control.configure(
                                ctx,
                                AttachmentTriggerProps {
                                    accessible_name: "Own arrow keys",
                                    ..Default::default()
                                },
                                ButtonEvents::default(),
                            )?;
                            control.automation_id("group-native-claimed-arrow");
                            control
                                .inset_left(px(350.))
                                .inset_top(px(6.))
                                .inset_right(LengthPercentageAuto::auto())
                                .inset_bottom(LengthPercentageAuto::auto())
                                .width(px(65.))
                                .height(px(18.));
                            control.root.on_keyboard_input(ctx, move |e, _| {
                                if e.event.state == ElementState::Pressed
                                    && e.event.logical_key == Key::Named(NamedKey::ArrowRight)
                                {
                                    events.borrow_mut().push("claimed-arrow".into());
                                }
                                Ok(())
                            });
                            Ok(())
                        })?;
                        Ok(())
                    },
                );
                let id = group.id();
                group.inner.root.on_mounted(c, move |e| {
                    e.build_context()?.register_command(id, &command)?;
                    Ok(())
                });
                for name in ["one", "two", "three"] {
                    item(
                        &group.inner.content,
                        &t,
                        &f,
                        &format!("group-{name}"),
                        Spec {
                            size: AttachmentSize::Sm,
                            interactive: false,
                            ..Default::default()
                        },
                    )?;
                }
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
        let mut commands = Vec::new();
        for command in [
            "done",
            "idle",
            "uploading",
            "processing",
            "error",
            "disabled",
            "resize",
            "reset",
        ] {
            let f = self.fixture.clone();
            commands.push(gfx_ui::Command::new(
                format!("attachment.{command}"),
                "Change Attachment scene",
                move |_| {
                    f.apply(command);
                    Ok(())
                },
            ));
        }
        if captures_image_lifecycle() {
            for (name, state) in [
                (
                    "landscape",
                    AttachmentImageSource::Ready(striped_image(false, [37, 99, 235, 255])?),
                ),
                (
                    "portrait",
                    AttachmentImageSource::Ready(striped_image(true, [23, 134, 71, 255])?),
                ),
                ("loading", AttachmentImageSource::Loading),
                ("failed", AttachmentImageSource::Failed),
            ] {
                let image = self.fixture.image.clone();
                commands.push(gfx_ui::Command::new(
                    format!("attachment.image-{name}"),
                    "Change Attachment image source",
                    move |_| {
                        image.set(state.clone());
                        Ok(())
                    },
                ));
            }
        }
        let (f, readout) = (self.fixture.clone(), self.readout.clone());
        commands.push(gfx_ui::Command::new(
            "attachment.read",
            "Read Attachment",
            move |e| {
                readout.set_if_changed(f.read(&e.build_context()?)?.to_string());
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
        Ok(())
    }
}
