use super::Case;
use gfx_ui_shadcn::{
    button::ButtonEvents,
    collapsible::{
        CollapsibleContentContext, CollapsibleContentProps, CollapsibleEvents, CollapsibleState,
        CollapsibleTriggerProps,
    },
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        Command,
        build::{BuildContext, Widget},
        elements::{DynChildrenHandle, Rect, Text},
        ids::ElementId,
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        var::StateCell,
    },
    theme::Theme,
    trace::*,
};
use serde_json::{Value, json};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc, sync::Mutex};

const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M5 7h14M5 12h14M5 17h9"/></svg>"#;
const DETAIL: &str = "Details retain their own content and wrap long words such as reproducibleWorkspaceOutputWithoutSpaces.";
pub static READING: Mutex<Option<Value>> = Mutex::new(None);

#[derive(Clone)]
struct SceneState {
    status: StateCell<TraceStatus>,
    expanded: [CollapsibleState; 2],
    panels: Rc<RefCell<[Option<CollapsibleContentContext>; 2]>>,
    allow: StateCell<bool>,
    visible: StateCell<bool>,
    actions: StateCell<u32>,
    links: StateCell<u32>,
    attempts: StateCell<u32>,
    geometry: Rc<RefCell<BTreeMap<String, ElementId>>>,
}
impl Default for SceneState {
    fn default() -> Self {
        Self {
            status: StateCell::new(TraceStatus::Running),
            expanded: [
                CollapsibleState::new(false),
                CollapsibleState::controlled(StateCell::new(true)),
            ],
            panels: Rc::default(),
            allow: StateCell::default(),
            visible: StateCell::new(true),
            actions: StateCell::default(),
            links: StateCell::default(),
            attempts: StateCell::default(),
            geometry: Rc::default(),
        }
    }
}

#[component(hierarchy:root {direction {trace}})]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    direction: DirectionProvider,
    #[child]
    trace: Trace,
}
impl Scene {
    pub fn configure(&mut self, ctx: &mut BuildContext, case: &Case) -> anyhow::Result<()> {
        let theme = case.theme();
        let state = SceneState::default();
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background);
        self.direction.configure(
            ctx,
            Some(&StateCell::new(if case.rtl() {
                Direction::Rtl
            } else {
                Direction::Ltr
            })),
        )?;
        let stage = self
            .direction
            .root
            .position(absolute())
            .inset_top(px(24.0))
            .width(px(if case.scene == "narrow" { 148.0 } else { 420.0 }));
        if case.rtl() {
            stage.inset_right(px(24.0));
        } else {
            stage.inset_left(px(24.0));
        }
        self.trace.configure(ctx, &theme)?;
        self.trace.root.visible(&state.visible);
        state.named(&mut self.trace, "trace");
        let host = self.trace.root.handle();
        for spec in [
            Line {
                id: "idle",
                title: "Read project files",
                description: Some("1.7s"),
                trailing: true,
                ..Default::default()
            },
            Line {
                id: "status",
                title: "Analyzing the execution trace",
                description: Some("0.4s"),
                source: Some(state.status.clone()),
                ..Default::default()
            },
            Line {
                id: "pending",
                title: "Waiting for the workspace",
                description: Some("2.1s"),
                status: TraceStatus::Pending,
                ..Default::default()
            },
        ] {
            line(&host, &theme, &state, spec)?;
        }
        for (id, kind, title, counter) in [
            (
                "action",
                TraceActionKind::Button,
                "Show full output",
                &state.actions,
            ),
            ("link", TraceActionKind::Link, "Open source", &state.links),
        ] {
            let theme = theme.clone();
            let state = state.clone();
            let counter = counter.clone();
            host.push_with::<TraceAction, _>(move |action, ctx| {
                action.configure(
                    ctx,
                    &theme,
                    TraceActionProps {
                        kind,
                        accessible_name: title,
                        href: (kind == TraceActionKind::Link).then_some("#details"),
                        ..Default::default()
                    },
                    ButtonEvents::new(move |_| {
                        counter.set(counter.get_val() + 1);
                        Ok(())
                    }),
                )?;
                state.named(action, id);
                line(
                    &action.root.handle(),
                    &theme,
                    &state,
                    Line {
                        id: if kind == TraceActionKind::Button {
                            "action-line"
                        } else {
                            "link-line"
                        },
                        title,
                        ..Default::default()
                    },
                )
            })
            .map_err(anyhow::Error::new)?;
        }
        collapsible(&host, &theme, &state, false)?;
        collapsible(&host, &theme, &state, true)?;
        state.commands(ctx, self.id(), &theme)?;
        Ok(())
    }
}

impl SceneState {
    fn named(&self, widget: &mut Box<impl Widget>, id: impl Into<String>) {
        let id = id.into();
        self.geometry.borrow_mut().insert(id.clone(), widget.id());
        widget.automation_id(id);
    }

    fn commands(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
        theme: &Theme,
    ) -> anyhow::Result<()> {
        let state = self.clone();
        ctx.register_command(owner, &Command::new("trace.read", "Read Trace state", move |event| {
            let ids = state.geometry.borrow();
            let visible = {
                let ctx = event.build_context()?;
                let mut active = BTreeMap::new();
                for (name, &id) in ids.iter() {
                    let Ok(node) = ctx.tree.node(id) else { continue; };
                    if !node.ancestors().all(|n| n.is_visible()) { continue; }
                    active.insert(name.clone(), id);
                    if matches!(name.as_str(), "detail" | "controlled-detail")
                        && let Some(parent) = node.parent()
                    {
                        active.insert(
                            if name == "detail" { "content-inner".into() } else { "controlled-content-inner".into() },
                            parent.id(),
                        );
                    }
                }
                active
            };
            let mut boxes = serde_json::Map::new();
            for (name, id) in visible {
                if let Some((x, y)) = event.global_pos(id) {
                    let (width, height) = event.size(id)?;
                    boxes.insert(name, json!({ "x":x, "y":y, "width":width, "height":height }));
                }
            }
            let mounted = state.panels.borrow().each_ref().map(|p| p.as_ref().is_some_and(|p| p.body_id().is_some()));
            READING.lock().unwrap().replace(json!({
                "boxes": boxes,
                "expanded": state.expanded.each_ref().map(|c| c.open.get_val()),
                "mounted": mounted,
                "body_ids": state.panels.borrow().each_ref().map(|p| p.as_ref().and_then(CollapsibleContentContext::body_id).map(|id| format!("{id:?}"))),
                "status": format!("{:?}", state.status.get_val()).to_lowercase(),
                "values": { "actions": state.actions.get_val(), "links": state.links.get_val(),
                    "attempts": state.attempts.get_val(), "open": state.expanded[1].open.get_val() },
            }));
            Ok(())
        }))?;
        for (id, label) in [
            ("trace.allow-error", "Allow controlled change"),
            ("trace.reset", "Reset Trace status"),
            ("trace.quiet", "Stop shimmer"),
            ("trace.run", "Start shimmer"),
            ("trace.reduce", "Reduce Motion"),
            ("trace.hide", "Hide Trace"),
            ("trace.show", "Show Trace"),
        ] {
            let state = self.clone();
            let theme = theme.clone();
            ctx.register_command(
                owner,
                &Command::new(id, label, move |_| {
                    match id {
                        "trace.allow-error" => {
                            state.allow.set(true);
                            state.status.set(TraceStatus::Error);
                        }
                        "trace.reset" => {
                            state.status.set(TraceStatus::Idle);
                            state.expanded[1].open.set(true);
                        }
                        "trace.quiet" => state.status.set(TraceStatus::Idle),
                        "trace.run" => state.status.set(TraceStatus::Running),
                        "trace.reduce" => theme.motion.set(MotionPolicy::Instant),
                        "trace.hide" => state.visible.set(false),
                        "trace.show" => state.visible.set(true),
                        _ => unreachable!(),
                    }
                    Ok(())
                }),
            )?;
        }
        Ok(())
    }
}

#[derive(Clone, Default)]
struct Line {
    id: &'static str,
    title: &'static str,
    description: Option<&'static str>,
    trailing: bool,
    status: TraceStatus,
    source: Option<StateCell<TraceStatus>>,
}
fn line(
    host: &DynChildrenHandle,
    theme: &Theme,
    state: &SceneState,
    spec: Line,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    let theme = theme.clone();
    let state = state.clone();
    host.push_with::<TraceLine, _>(move |line, ctx| {
        line.configure(
            ctx,
            &theme,
            TraceLineProps {
                status: spec.status,
                status_source: spec.source.as_ref(),
            },
        )?;
        state.named(line, spec.id);
        let host = line.root.handle();
        let icon = state.clone();
        host.push_with::<TraceIcon, _>(move |glyph, ctx| {
            glyph.configure(ctx, Some(ICON))?;
            icon.geometry
                .borrow_mut()
                .insert(format!("{}-icon", spec.id), glyph.id());
            glyph.glyph.accessible_name("Decorative activity icon");
            Ok(())
        })
        .map_err(anyhow::Error::new)?;
        let text = state.clone();
        let title_theme = theme.clone();
        host.push_with::<TraceTitle, _>(move |title, ctx| {
            title.configure(ctx, &title_theme, spec.title.to_owned())?;
            text.named(title, format!("{}-title", spec.id));
            Ok(())
        })
        .map_err(anyhow::Error::new)?;
        if spec.trailing {
            let icon = state.clone();
            host.push_with::<TraceIcon, _>(move |glyph, ctx| {
                glyph.configure(ctx, Some(ICON))?;
                icon.geometry
                    .borrow_mut()
                    .insert(format!("{}-trailing", spec.id), glyph.id());
                Ok(())
            })
            .map_err(anyhow::Error::new)?;
        }
        if let Some(description) = spec.description {
            let theme = theme.clone();
            let text = state.clone();
            host.push_with::<TraceDescription, _>(move |desc, _| {
                desc.configure(&theme, description.to_owned());
                text.named(desc, format!("{}-desc", spec.id));
                Ok(())
            })
            .map_err(anyhow::Error::new)?;
        }
        Ok(())
    })
    .map_err(anyhow::Error::new)?;
    Ok(())
}

fn collapsible(
    host: &DynChildrenHandle,
    theme: &Theme,
    state: &SceneState,
    controlled: bool,
) -> anyhow::Result<()> {
    let theme = theme.clone();
    let state = state.clone();
    host.push_with::<TraceCollapsible, _>(move |disclosure, ctx| {
        let i = usize::from(controlled);
        let control = state.clone();
        let events = if controlled {
            CollapsibleEvents::new(move |next, event| {
                control.attempts.set(control.attempts.get_val() + 1);
                if control.allow.get_val() {
                    control.expanded[1].open.set(next);
                } else {
                    event.cancel();
                }
                Ok(())
            })
        } else {
            CollapsibleEvents::default()
        };
        disclosure.configure(ctx, &state.expanded[i], events)?;
        state.named(
            disclosure,
            if controlled {
                "controlled"
            } else {
                "collapsible"
            },
        );
        let root = disclosure.context();
        let host = disclosure.root.root.handle();
        let view = state.clone();
        let trigger_context = root.clone();
        let trigger_theme = theme.clone();
        host.push_with::<TraceCollapsibleTrigger, _>(move |trigger, ctx| {
            let id = if controlled {
                "controlled-trigger"
            } else {
                "trigger"
            };
            trigger.configure(
                ctx,
                &trigger_theme,
                &trigger_context,
                CollapsibleTriggerProps {
                    accessible_name: Some(if controlled {
                        "Build failed"
                    } else {
                        "Ran build checks 5.0s"
                    }),
                    ..Default::default()
                },
            )?;
            view.named(trigger, id);
            view.geometry
                .borrow_mut()
                .insert(format!("{id}-arrow"), trigger.arrow.id());
            line(
                &trigger.content_mut().handle(),
                &trigger_theme,
                &view,
                if controlled {
                    Line {
                        id: "controlled-line",
                        title: "Build failed",
                        status: TraceStatus::Error,
                        ..Default::default()
                    }
                } else {
                    Line {
                        id: "trigger-line",
                        title: "Ran build checks",
                        description: Some("5.0s"),
                        ..Default::default()
                    }
                },
            )
        })
        .map_err(anyhow::Error::new)?;
        let body_theme = theme.clone();
        host.push_with::<TraceCollapsibleContent, _>(move |panel, ctx| {
            state.named(
                panel,
                if controlled {
                    "controlled-content"
                } else {
                    "content"
                },
            );
            state.panels.borrow_mut()[i] = Some(panel.context());
            let text = state.clone();
            panel.configure::<Text, _>(
                ctx,
                &body_theme,
                &root,
                CollapsibleContentProps {
                    keep_mounted: controlled,
                    ..Default::default()
                },
                move |body, _| {
                    let (id, value) = if controlled {
                        ("controlled-detail", "Review the task output.")
                    } else {
                        ("detail", DETAIL)
                    };
                    body.text(value.to_owned());
                    text.named(body, id);
                    Ok(())
                },
            )
        })
        .map_err(anyhow::Error::new)?;
        Ok(())
    })
    .map_err(anyhow::Error::new)?;
    Ok(())
}
