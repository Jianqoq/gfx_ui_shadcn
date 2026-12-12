use super::Case;
use gfx_ui_shadcn::{
    gfx_ui::{
        Command,
        build::{BuildContext, Widget},
        elements::{DynChildId, DynChildrenHandle, Rect, Text},
        errors::Result,
        input::{Key, NamedKey},
        layout::StyleExt,
        lib::taffy::Dimension,
        macros::component,
        prelude::*,
        var::StateCell,
    },
    resizable::*,
    theme::Theme,
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc, sync::Mutex};

pub static READING: Mutex<Option<Value>> = Mutex::new(None);
static EVENTS: Mutex<Vec<Value>> = Mutex::new(Vec::new());

#[component(hierarchy:root {group})]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    group: ResizablePanelGroup,
}
impl Scene {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        case: &Case,
    ) -> anyhow::Result<()> {
        let colors = theme.tokens.get_val();
        let width = StateCell::new(Dimension::length(500.));
        let height = StateCell::new(Dimension::length(252.));
        let disabled = StateCell::new(false);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(colors.background);
        let scroll_keys = Rc::new(RefCell::new(Vec::new()));
        if std::env::var_os("SHADCN_CAPTURE").is_some() {
            let received = scroll_keys.clone();
            ctx.on_scroll_key(self.root.id(), move |event| {
                received
                    .borrow_mut()
                    .push(format!("{:?}", event.event.navigation));
                Ok(true)
            })?;
        }
        self.group
            .position(absolute())
            .inset_left(px(32.))
            .inset_top(px(28.))
            .width(&width)
            .height(&height)
            .automation_id("group");
        self.group.configure(
            ctx,
            ResizablePanelGroupProps {
                id: Some("group"),
                direction: case.direction,
                orientation: case.orientation,
                disabled_source: Some(&disabled),
                ..Default::default()
            },
            ResizableGroupEvents {
                on_layout_change: Some(Rc::new(|layout| {
                    journal("change", layout);
                    Ok(())
                })),
                on_layout_changed: Some(Rc::new(|layout| {
                    journal("commit", layout);
                    Ok(())
                })),
            },
        )?;
        let group = self.group.group_ref();
        let children = self.group.children();
        let primary = Rc::new(RefCell::new(None));
        let output = primary.clone();
        let theme_for_panel = theme.clone();
        children.push_with::<ResizablePanel, _>(move |panel, ctx| {
            panel_setup(
                panel,
                ctx,
                &theme_for_panel,
                "primary",
                "Primary",
                ResizablePanelProps {
                    default_size: Some(PanelLength::Percent(35.)),
                    min_size: PanelLength::Percent(20.),
                    max_size: PanelLength::Percent(60.),
                    collapsed_size: PanelLength::Percent(5.),
                    collapsible: true,
                    ..Default::default()
                },
            )?;
            output.replace(Some(panel.panel_ref()));
            Ok(())
        })?;
        if !case.edges {
            let theme = theme.clone();
            children.push_with::<ResizableHandle, _>(move |handle, ctx| {
                if std::env::var_os("SHADCN_CAPTURE").is_some() {
                    // The application registers this veto after the handle was initialized.
                    handle
                        .root
                        .on_passive_keyboard_input(ctx, |event, modifiers| {
                            if modifiers.shift_key()
                                && matches!(
                                    event.event.logical_key,
                                    Key::Named(NamedKey::End | NamedKey::Enter | NamedKey::F6)
                                )
                            {
                                event.prevent_keyboard_activation();
                            }
                            Ok(())
                        });
                }
                setup_handle(handle, ctx, &theme, "first", "Primary splitter", true)
            })?;
        }
        let middle = Rc::new(RefCell::new(Some(insert_middle(
            &children, theme, case.edges,
        )?)));
        if case.edges {
            let vertical = case.orientation == ResizableOrientation::Vertical;
            children.push_with::<Rect, _>(move |rect, _| {
                rect.flex_grow(0.)
                    .flex_shrink(0.)
                    .flex_basis(px(24.))
                    .color(colors.secondary)
                    .automation_id("static");
                if vertical {
                    rect.width(pct(100.));
                } else {
                    rect.height(pct(100.));
                }
                Ok(())
            })?;
        }
        let theme_for_panel = theme.clone();
        children.push_with::<ResizablePanel, _>(move |panel, ctx| {
            panel_setup(
                panel,
                ctx,
                &theme_for_panel,
                "last",
                "Last",
                ResizablePanelProps {
                    min_size: PanelLength::Px(50.),
                    max_size: PanelLength::Percent(85.),
                    ..Default::default()
                },
            )
        })?;
        let group_read = group.clone();
        let primary_read = primary.clone();
        let theme_for_restore = theme.clone();
        let group_write = group.clone();
        let disabled_off = disabled.clone();
        let children_remove = children.clone();
        let middle_remove = middle.clone();
        let edges = case.edges;
        let commands = [
            Command::new("resizable.read", "Read Resizable", move |event| {
                let primary = primary_read.borrow();
                let primary = primary
                    .as_ref()
                    .ok_or_else(|| anyhow::anyhow!("primary missing"))?;
                let size = primary.get_size()?;
                let events = EVENTS.lock().unwrap();
                READING.lock().unwrap().replace(json!({
                    "layout":group_read.get_layout(), "events": &*events,
                    "scrollKeys": std::mem::take(&mut *scroll_keys.borrow_mut()),
                    "primary":{"asPercentage":size.as_percentage, "inPixels":size.in_pixels},
                    "collapsed":primary.is_collapsed()?,
                    "cursor":format!("{:?}", event.scene.get_current_cursor()),
                }));
                Ok(())
            }),
            Command::new("resizable.wide", "Resize group", move |_| {
                width.set(Dimension::length(560.));
                height.set(Dimension::length(292.));
                Ok(())
            }),
            Command::new("resizable.pixels", "Set panel size", move |_| {
                let primary = primary.borrow();
                primary
                    .as_ref()
                    .ok_or_else(|| anyhow::anyhow!("primary missing"))?
                    .resize(PanelLength::Px(120.))
            }),
            Command::new("resizable.layout", "Set group layout", move |_| {
                group_write.set_layout(
                    &[
                        ("primary".into(), 50.),
                        ("middle".into(), 20.),
                        ("last".into(), 30.),
                    ]
                    .into(),
                )?;
                Ok(())
            }),
            Command::new("resizable.disable", "Disable splitter", move |_| {
                disabled.set(true);
                Ok(())
            }),
            Command::new("resizable.enable", "Enable splitter", move |_| {
                disabled_off.set(false);
                Ok(())
            }),
            Command::new("resizable.remove", "Remove middle panel", move |_| {
                if let Some((pane, handle)) = middle_remove.borrow_mut().take() {
                    let mut batch = children_remove.batch();
                    batch.remove(pane)?;
                    if let Some(handle) = handle {
                        batch.remove(handle)?;
                    }
                    children_remove.submit(batch)?;
                }
                Ok(())
            }),
            Command::new("resizable.restore", "Restore middle panel", move |_| {
                if middle.borrow().is_none() {
                    middle.replace(Some(insert_middle(&children, &theme_for_restore, edges)?));
                }
                Ok(())
            }),
        ];
        let id = self.root.id();
        for command in commands {
            ctx.register_command(id, &command)?;
        }
        Ok(())
    }
}

fn journal(phase: &str, layout: &ResizableLayout) {
    EVENTS.lock().unwrap().push(json!([phase, layout]));
}

fn insert_middle(
    children: &DynChildrenHandle,
    theme: &Theme,
    edges: bool,
) -> anyhow::Result<(DynChildId, Option<DynChildId>)> {
    let index = if edges { 1 } else { 2 };
    let mut batch = children.batch();
    let theme_for_panel = theme.clone();
    let pane = batch.insert_with::<ResizablePanel, _>(index, move |panel, ctx| {
        panel_setup(
            panel,
            ctx,
            &theme_for_panel,
            "middle",
            "Middle",
            ResizablePanelProps {
                default_size: Some(PanelLength::Percent(40.)),
                min_size: PanelLength::Px(88.),
                max_size: PanelLength::Percent(55.),
                ..Default::default()
            },
        )
    })?;
    let handle = if edges {
        None
    } else {
        let theme = theme.clone();
        Some(
            batch.insert_with::<ResizableHandle, _>(index + 1, move |handle, ctx| {
                setup_handle(handle, ctx, &theme, "second", "Last splitter", false)
            })?,
        )
    };
    children.submit(batch)?;
    Ok((pane, handle))
}

fn panel_setup(
    panel: &mut ResizablePanel,
    ctx: &BuildContext,
    theme: &Theme,
    id: &'static str,
    label: &'static str,
    mut props: ResizablePanelProps,
) -> Result<()> {
    props.id = Some(id.into());
    panel.configure(ctx, props, ResizablePanelEvents::default())?;
    panel.automation_id(id);
    let colors = theme.tokens.get_val();
    panel
        .content
        .display(flex())
        .align_items(align_center())
        .justify_content(justify_center());
    if id != "middle" {
        panel.content.surface_mut().color(colors.muted);
    }
    panel
        .content
        .handle()
        .push_with::<Text, _>(move |text, _| {
            text.text(label.to_owned())
                .font_size(14.)
                .color(colors.foreground);
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    Ok(())
}

fn setup_handle(
    handle: &mut ResizableHandle,
    ctx: &BuildContext,
    theme: &Theme,
    id: &'static str,
    name: &'static str,
    with_handle: bool,
) -> Result<()> {
    handle.configure(
        ctx,
        theme,
        ResizableHandleProps {
            id: Some(id),
            name: Some(name),
            with_handle,
        },
    )?;
    handle.automation_id(id);
    if with_handle {
        handle.grip.automation_id("grip");
    }
    Ok(())
}
