use super::Case;
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    drawer::*,
    gfx_ui::{
        Brush, Color,
        build::{BuildContext, Widget},
        command::Command,
        elements::Rect,
        ids::ElementId,
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::StateCell,
    },
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    rc::Rc,
    sync::Mutex,
};

pub(super) static READING: Mutex<Option<Value>> = Mutex::new(None);

#[derive(Clone, Default)]
struct Readings {
    parts: Rc<RefCell<BTreeMap<String, ElementId>>>,
    dialog: Option<DrawerContext>,
    outside: Rc<Cell<u32>>,
    veto: Rc<Cell<bool>>,
    reasons: Rc<RefCell<Vec<&'static str>>>,
    snap: StateCell<Option<DrawerSnapPoint>>,
    stack_motion: Option<super::stack_motion::Sampler>,
}
impl Readings {
    fn name(&self, part: &mut impl Widget, name: String) {
        self.parts.borrow_mut().insert(name.clone(), part.id());
        part.automation_id(name);
    }
    fn note(&self, name: String, id: ElementId) {
        self.parts.borrow_mut().insert(name, id);
    }
    fn install(&self, ctx: &mut BuildContext, owner: ElementId) -> anyhow::Result<()> {
        let read = self.clone();
        let dialog = self.dialog.clone().expect("outer Drawer context");
        if let Some(sampler) = &self.stack_motion {
            sampler.install(ctx, owner, &dialog)?;
        }
        ctx.register_command(owner, &Command::new("drawer.read", "Read Drawer geometry", move |event| {
            let ids: Vec<_> = {
                let ctx = event.build_context()?;
                read.parts.borrow().iter().filter_map(|(name, &id)| {
                    let node = ctx.tree.node(id).ok()?;
                    node.ancestors().all(|ancestor| ancestor.is_visible()).then(|| (name.clone(), id))
                }).collect()
            };
            let mut boxes = serde_json::Map::new();
            for (name, id) in ids {
                if let Some((x, y)) = event.global_pos(id) {
                    let (width, height) = event.size(id)?;
                    boxes.insert(name, json!({"x": x, "y": y, "width": width, "height": height}));
                }
            }
            let snap = match read.snap.get_val() {
                Some(DrawerSnapPoint::Fraction(value)) => Some(f64::from(value)),
                _ => None,
            };
            let mut reading = json!({
                "boxes": boxes,
                "expanded": dialog.is_open(),
                "status": format!("{:?}", dialog.status()),
                "values": { "snap": snap, "open": dialog.is_open(), "actions": read.outside.get(), "reasons": *read.reasons.borrow() }
            });
            if let Some(sampler) = &read.stack_motion {
                reading["paintedRear"] = sampler.painted_rear(event.build_context()?.tree)?;
            }
            READING.lock().unwrap().replace(reading);
            Ok(())
        }))?;
        let veto = self.veto.clone();
        ctx.register_command(
            owner,
            &Command::new("drawer.toggle-veto", "Toggle the swipe veto", move |_| {
                veto.set(!veto.get());
                Ok(())
            }),
        )?;
        Ok(())
    }
}

#[component(hierarchy:root {title description})]
struct Heading {
    #[child]
    root: Rect,
    #[child]
    title: DrawerTitle,
    #[child]
    description: DrawerDescription,
}
#[component(hierarchy:root {drawer trigger})]
struct Body {
    #[child]
    root: Rect,
    #[child]
    drawer: Drawer,
    #[child]
    trigger: DrawerTrigger<Button>,
}
#[component(hierarchy:root {close})]
struct Actions {
    #[child]
    root: Rect,
    #[child]
    close: DrawerClose<Button>,
}
#[component(hierarchy:root {header body footer})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    header: DrawerHeader<Heading>,
    #[child]
    body: Body,
    #[child]
    footer: DrawerFooter<Actions>,
}
fn configure_panel(
    content: &mut DrawerContent<Panel>,
    ctx: &mut BuildContext,
    drawer: &DrawerContext,
    read: &Readings,
    nested: bool,
    spawn_nested: bool,
) -> anyhow::Result<()> {
    let theme = drawer.theme()?;
    let prefix = if nested { "nested-" } else { "" };
    let name = |part: &str| format!("{prefix}{part}");
    read.name(content.popup_mut(), name("popup"));
    read.note(name("content"), content.content_surface().id());
    read.note(name("swipe-handle"), content.swipe_handle().id());
    if read.stack_motion.is_some() && super::stack_motion::capture_paint() {
        super::stack_motion::set_panel_color(content.popup_mut(), nested);
    }
    if !nested {
        read.note(name("overlay"), content.overlay().id());
        if let Some(sampler) = &read.stack_motion {
            sampler.observe(content.popup_mut(), ctx)?;
            if super::stack_motion::capture_paint() {
                sampler.observe_handle(&mut content.swipe_handle().pill, ctx)?;
            }
        }
    }
    read.install(ctx, content.popup_id())?;
    let panel = content.children_mut();
    panel
        .root
        .color(Color::TRANSPARENT)
        .flex_direction(flex_column());
    panel.header.configure(ctx, &theme, drawer)?;
    panel.header.root.title.configure(
        ctx,
        &theme,
        if nested {
            "Session details"
        } else {
            "Replay settings"
        },
        drawer,
    )?;
    panel.header.root.description.configure(
        ctx,
        &theme,
        if nested {
            "Review the selected session."
        } else {
            "Choose settings for this run."
        },
        drawer,
    )?;
    read.name(panel.header.as_mut(), name("header"));
    read.name(panel.header.root.title.as_mut(), name("title"));
    read.name(panel.header.root.description.as_mut(), name("description"));
    panel
        .body
        .root
        .color(Color::TRANSPARENT)
        .height(px(if nested { 182.0 } else { 104.0 }))
        .pad(px(16.0))
        .flex_shrink(0.0)
        .align_items(align_start())
        .flex_direction(flex_column());
    read.note(name("body"), panel.body.id());
    if spawn_nested {
        if let Some(sampler) = &read.stack_motion {
            sampler.observe_front(panel.body.drawer.id());
        }
        let reading = read.clone();
        panel.body.drawer.configure(
            ctx,
            &theme,
            &DrawerState::default(),
            DrawerProps {
                show_swipe_handle: true,
                ..Default::default()
            },
            DrawerEvents::default(),
            move |content: &mut Box<DrawerContent<Panel>>, ctx, drawer| {
                configure_panel(content, ctx, drawer, &reading, true, false).map_err(Into::into)
            },
        )?;
        panel.body.trigger.configure(
            ctx,
            &theme,
            &panel.body.drawer.context(),
            ButtonProps {
                label: "Session details",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            None,
            DrawerActionEvents::default(),
        )?;
        read.name(panel.body.trigger.as_mut(), "nested-trigger".into());
    } else {
        panel.body.trigger.visible(false);
    }
    panel.footer.root.close.configure(
        ctx,
        &theme,
        drawer,
        ButtonProps {
            label: "Done",
            variant: ButtonVariant::Outline,
            ..Default::default()
        },
        DrawerActionEvents::default(),
    )?;
    read.name(panel.footer.as_mut(), name("footer"));
    read.name(panel.footer.root.close.as_mut(), name("close"));
    Ok(())
}

#[component(hierarchy:root {drawer trigger outside})]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    drawer: Drawer,
    #[child]
    trigger: DrawerTrigger<Button>,
    #[child]
    outside: Button,
}
impl Scene {
    pub(super) fn configure(&mut self, ctx: &mut BuildContext, case: &Case) -> anyhow::Result<()> {
        let theme = case.theme();
        theme.provide_text_style(ctx, self.id())?;
        self.root
            .color(theme.tokens.map_state(|t| Brush::Solid(t.background)))
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(8.0))
            .flex_direction(flex_row())
            .align_items(align_start());
        let open = StateCell::new(case.scene == "initial-open");
        let state = DrawerState::controlled(open.clone());
        state.modal.set(match case.scene.as_str() {
            "right" => DrawerModal::NonModal,
            "trap" => DrawerModal::TrapFocus,
            _ => DrawerModal::Modal,
        });
        let context = self.drawer.context();
        let read = Readings {
            dialog: Some(context.clone()),
            stack_motion: super::stack_motion::enabled(case)
                .then(super::stack_motion::Sampler::default),
            ..Default::default()
        };
        let snap = case.scene == "snap";
        let points = [
            DrawerSnapPoint::Fraction(0.28),
            DrawerSnapPoint::Fraction(0.56),
            DrawerSnapPoint::Fraction(1.0),
        ];
        if snap {
            read.snap.set(Some(points[0]));
        }
        let changes = read.clone();
        let events = DrawerEvents {
            dialog: gfx_ui_shadcn::dialog::DialogEvents::new(move |next, event| {
                changes.reasons.borrow_mut().push(match event.reason {
                    DrawerChangeReason::TriggerPress => "trigger-press",
                    DrawerChangeReason::EscapeKey => "escape-key",
                    DrawerChangeReason::ClosePress => "close-press",
                    DrawerChangeReason::OutsidePress => "outside-press",
                    DrawerChangeReason::FocusOut => "focus-out",
                    DrawerChangeReason::Swipe => "swipe",
                    _ => "other",
                });
                if event.reason == DrawerChangeReason::Swipe && changes.veto.get() {
                    event.cancel();
                } else {
                    open.set_if_changed(next);
                }
                Ok(())
            }),
            on_snap_point_change: snap.then(|| {
                let selection = read.snap.clone();
                Rc::new(move |value, _: &mut DrawerSnapChangeEvent| {
                    selection.set_if_changed(value);
                    Ok(())
                }) as DrawerSnapChangeHandler
            }),
        };
        let scene_read = read.clone();
        let nested = case.scene == "nested";
        self.drawer.configure(
            ctx,
            &theme,
            &state,
            DrawerProps {
                direction: case.direction(),
                show_swipe_handle: case.scene != "trap",
                inset: if case.scene == "up" { 10.0 } else { 0.0 },
                snap_points: if snap { &points } else { &[] },
                snap_point: snap.then_some(&read.snap),
                snap_to_sequential_points: true,
                ..Default::default()
            },
            events,
            move |content: &mut Box<DrawerContent<Panel>>, ctx, drawer| {
                configure_panel(content, ctx, drawer, &scene_read, false, nested)
                    .map_err(Into::into)
            },
        )?;
        self.trigger.configure(
            ctx,
            &theme,
            &context,
            ButtonProps {
                label: "Replay settings",
                ..Default::default()
            },
            None,
            DrawerActionEvents::default(),
        )?;
        read.name(self.trigger.as_mut(), "trigger".into());
        let count = read.outside.clone();
        self.outside.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Outside action",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                count.set(count.get() + 1);
                Ok(())
            }),
        )?;
        read.name(self.outside.as_mut(), "outside".into());
        read.install(ctx, self.id())
    }
}
