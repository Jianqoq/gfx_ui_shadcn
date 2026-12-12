//! Caller-authored native transcript and real-window geometry/input acceptance commands.
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{DynChildrenHandle, GeometryHandle, Rect, Text},
        layout::StyleExt,
        lib::taffy::{Dimension, Direction, LengthPercentage, LengthPercentageAuto},
        macros::component,
        prelude::*,
        props::{BorderRadius, BorderWidths},
        var::{State, StateCell},
    },
    message_scroller::*,
    theme::Theme,
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
type Boxes = Rc<RefCell<Vec<(String, GeometryHandle)>>>;
fn record(
    ctx: &mut BuildContext,
    boxes: &Boxes,
    name: &str,
    widget: &mut impl StyleExt,
) -> anyhow::Result<()> {
    boxes
        .borrow_mut()
        .push((name.to_owned(), widget.geometry_handle(ctx)?));
    Ok(())
}
#[derive(Clone)]
struct ObservedRowStyle {
    width: StateCell<Dimension>,
    left: StateCell<LengthPercentageAuto>,
    right: StateCell<LengthPercentageAuto>,
}
#[derive(Clone)]
struct Rows {
    handle: DynChildrenHandle,
    provider: MessageScrollerProvider,
    theme: Theme,
    boxes: Boxes,
    first_min_width: StateCell<LengthPercentageAuto>,
    observed: ObservedRowStyle,
}
impl Rows {
    fn insert(
        &self,
        index: Option<usize>,
        name: String,
        height: StateCell<Dimension>,
        anchor: bool,
    ) -> anyhow::Result<()> {
        let (provider, theme, boxes) = (
            self.provider.clone(),
            self.theme.clone(),
            self.boxes.clone(),
        );
        let first_min_width = self.first_min_width.clone();
        let observed = self.observed.clone();
        let setup = move |item: &mut Box<MessageScrollerItem>, ctx: &mut BuildContext| {
            item.apply(
                ctx,
                &provider,
                MessageScrollerItemProps {
                    message_id: Some(name.clone()),
                    scroll_anchor: anchor,
                },
            )?;
            item.root.height(&height).pad(px(12.));
            if name == "m1" {
                item.root.min_width(&first_min_width);
            } else if name == "m7" {
                item.root
                    .width(&observed.width)
                    .margin_left(&observed.left)
                    .margin_right(&observed.right);
            }
            let tokens = theme.tokens.get_val();
            item.root
                .surface_mut()
                .color(tokens.muted)
                .border_widths(BorderWidths::all(1.))
                .border_color(tokens.border)
                .border_radius(BorderRadius::all(8.));
            record(ctx, &boxes, &format!("row-{name}"), item.as_mut())?;
            item.root
                .handle()
                .push_with::<Text, _>(move |text, _| {
                    text.text(name);
                    Ok(())
                })
                .map_err(|error| anyhow::anyhow!(error))?;
            Ok(())
        };
        if let Some(index) = index {
            self.handle
                .insert_with::<MessageScrollerItem, _>(index, setup)?;
        } else {
            self.handle.push_with::<MessageScrollerItem, _>(setup)?;
        }
        Ok(())
    }
}
#[component(hierarchy:root {scroller {viewport start end}}, prepare:prepare)]
pub struct Scene {
    #[child]
    pub root: Rect,
    #[child]
    scroller: MessageScroller,
    #[child]
    viewport: MessageScrollerViewport,
    #[child]
    start: MessageScrollerButton,
    #[child]
    end: MessageScrollerButton,
    #[default(State::new(String::new()))]
    readout: State<String>,
    #[default(None)]
    deferred_content: Option<(MessageScrollerProvider, StateCell<bool>)>,
}
impl Scene {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if let Some((provider, ready)) = &self.deferred_content
            && ready.get_val()
        {
            self.viewport.content_mut().apply(ctx, provider)?;
            self.deferred_content = None;
        }
        Ok(())
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        defer_content: bool,
    ) -> anyhow::Result<()> {
        self.root
            .width(px(900.))
            .height(px(650.))
            .pad(px(24.))
            .display(flex())
            .flex_direction(flex_column())
            .color(theme.tokens.get_val().background)
            .automation_id("scroller-scene")
            .semantic_value(&self.readout);
        theme.provide_text_style(ctx, self.root.id())?;
        let provider =
            MessageScrollerProvider::new(ctx, self.scroller.root.as_ref(), Options::default())?;
        self.scroller.apply(ctx, &provider)?;
        let height = StateCell::new(Dimension::length(240.));
        self.scroller.width(px(520.)).height(&height);
        self.viewport.apply(ctx, theme, &provider)?;
        let direction = StateCell::new(Direction::Ltr);
        self.viewport.inline_direction(&direction);
        self.viewport.inner.root.automation_id("scroller-viewport");
        let veto = StateCell::new(false);
        let allow = veto.clone();
        self.start.configure(
            ctx,
            theme,
            &provider,
            MessageScrollerButtonProps {
                direction: MessageScrollerButtonDirection::Start,
                behavior: Behavior::Instant,
                ..Default::default()
            },
            Some(Rc::new(move |_| Ok(!allow.get_val()))),
        )?;
        self.end.configure(
            ctx,
            theme,
            &provider,
            MessageScrollerButtonProps {
                behavior: Behavior::Instant,
                ..Default::default()
            },
            None,
        )?;
        self.start
            .view_mut()
            .root
            .automation_id("scroller-button-start");
        self.end
            .view_mut()
            .root
            .automation_id("scroller-button-end");
        let content = self.viewport.content_mut();
        let ready = StateCell::new(!defer_content);
        if defer_content {
            // Keep a real mounted transcript from another provider during the handoff.
            let previous =
                MessageScrollerProvider::new(ctx, self.scroller.root.as_ref(), Options::default())?;
            content.apply(ctx, &previous)?;
            self.deferred_content = Some((provider.clone(), ready.clone()));
        } else {
            content.apply(ctx, &provider)?;
        }
        let padding_bottom = StateCell::new(LengthPercentage::length(12.));
        content
            .root
            .pad(px(12.))
            .pad_bottom(&padding_bottom)
            .gap(px(8.));
        let handle = content.root.handle();
        let boxes: Boxes = Default::default();
        record(ctx, &boxes, "content", content)?;
        record(ctx, &boxes, "root", self.scroller.as_mut())?;
        record(ctx, &boxes, "viewport", self.viewport.as_mut())?;
        record(ctx, &boxes, "rail", self.viewport.inner.rail.as_mut())?;
        record(ctx, &boxes, "button-start", self.start.view_mut())?;
        record(ctx, &boxes, "button-end", self.end.view_mut())?;
        record(
            ctx,
            &boxes,
            "button-start-glyph",
            self.start.view_mut().leading.as_mut(),
        )?;
        record(
            ctx,
            &boxes,
            "button-end-glyph",
            self.end.view_mut().leading.as_mut(),
        )?;
        let first_min_width = StateCell::new(LengthPercentageAuto::auto());
        let observed = ObservedRowStyle {
            width: StateCell::new(Dimension::auto()),
            left: StateCell::new(LengthPercentageAuto::length(0.)),
            right: StateCell::new(LengthPercentageAuto::length(0.)),
        };
        let rows = Rows {
            handle,
            provider: provider.clone(),
            theme: theme.clone(),
            boxes: boxes.clone(),
            first_min_width: first_min_width.clone(),
            observed: observed.clone(),
        };
        for index in 1..=8 {
            rows.insert(
                None,
                format!("m{index}"),
                StateCell::new(Dimension::length(64.)),
                index == 3 || index == 7,
            )?;
        }
        let mut commands = vec![
            gfx_ui::Command::new("scroller.veto", "Toggle Start action veto", move |_| {
                veto.set(!veto.get_val());
                Ok(())
            }),
            gfx_ui::Command::new(
                "scroller.bind-content",
                "Bind the deferred transcript",
                move |event| {
                    ready.set(true);
                    event.request_redraw();
                    Ok(())
                },
            ),
        ];
        for (name, value) in [
            ("inline-ltr", Direction::Ltr),
            ("inline-rtl", Direction::Rtl),
        ] {
            let direction = direction.clone();
            commands.push(gfx_ui::Command::new(
                format!("scroller.{name}"),
                "Switch native transcript flow direction",
                move |event| {
                    direction.set(value);
                    event.request_redraw();
                    Ok(())
                },
            ));
        }
        for (name, minimum) in [
            ("horizontal-exact", 498.),
            ("horizontal-one", 499.),
            ("horizontal-wide", 630.),
            ("horizontal-fit", 486.),
            ("horizontal-shrink", 590.),
            ("horizontal-clamp", 530.),
        ] {
            let width = first_min_width.clone();
            commands.push(gfx_ui::Command::new(
                format!("scroller.{name}"),
                "Resize the first transcript row",
                move |event| {
                    width.set(LengthPercentageAuto::length(minimum));
                    event.request_redraw();
                    Ok(())
                },
            ));
        }
        for (name, client, padding) in [
            ("visibility-reading-edge", 64., 0.),
            ("visibility-reading-gap", 64., 1.),
            ("visibility-short-client", 48., 0.),
            ("visibility-bottom-edge", 84., 12.),
            ("visibility-restore-height", 240., 12.),
        ] {
            let (height, bottom) = (height.clone(), padding_bottom.clone());
            commands.push(gfx_ui::Command::new(
                format!("scroller.{name}"),
                "Resize the observation viewport",
                move |event| {
                    height.set(Dimension::length(client));
                    bottom.set(LengthPercentage::length(padding));
                    event.request_redraw();
                    Ok(())
                },
            ));
        }
        for (name, width, left, right) in [
            ("visibility-ltr-edge", Dimension::length(40.), 498., 0.),
            ("visibility-ltr-gap", Dimension::length(40.), 499., 0.),
            ("visibility-rtl-edge", Dimension::length(40.), 0., 498.),
            ("visibility-rtl-gap", Dimension::length(40.), 0., 499.),
            ("visibility-restore-row", Dimension::auto(), 0., 0.),
        ] {
            let style = observed.clone();
            commands.push(gfx_ui::Command::new(
                format!("scroller.{name}"),
                "Move the observed row relative to the client edge",
                move |event| {
                    style.width.set(width);
                    style.left.set(LengthPercentageAuto::length(left));
                    style.right.set(LengthPercentageAuto::length(right));
                    event.request_redraw();
                    Ok(())
                },
            ));
        }
        for name in ["start", "end", "middle", "nearest", "smooth-end", "unknown"] {
            let provider = provider.clone();
            commands.push(gfx_ui::Command::new(
                format!("scroller.{name}"),
                "Native scroller command",
                move |_| {
                    match name {
                        "start" => {
                            provider.scroll_to_start(Behavior::Instant)?;
                        }
                        "end" => {
                            provider.scroll_to_end(Behavior::Instant)?;
                        }
                        "smooth-end" => {
                            provider.scroll_to_end(Behavior::Smooth)?;
                        }
                        _ => {
                            provider.scroll_to_message(
                                if name == "unknown" { "missing" } else { "m3" },
                                ScrollOptions {
                                    align: if name == "nearest" {
                                        geometry::ScrollAlign::Nearest
                                    } else {
                                        geometry::ScrollAlign::Start
                                    },
                                    behavior: Behavior::Instant,
                                    ..Default::default()
                                },
                            )?;
                        }
                    }
                    Ok(())
                },
            ));
        }
        let serial = Rc::new(Cell::new(9));
        for name in ["prepend", "append", "append-anchor", "repeat-first-id"] {
            let (rows, serial) = (rows.clone(), serial.clone());
            commands.push(gfx_ui::Command::new(
                format!("scroller.{name}"),
                "Change native transcript",
                move |_| {
                    let (index, id, size) = if name == "prepend" {
                        (Some(0), "older".to_owned(), 48.)
                    } else if name == "repeat-first-id" {
                        (None, "m1".to_owned(), 64.)
                    } else {
                        let n = serial.get();
                        serial.set(n + 1);
                        (None, format!("m{n}"), 64.)
                    };
                    rows.insert(
                        index,
                        id,
                        StateCell::new(Dimension::length(size)),
                        name == "append-anchor",
                    )
                },
            ));
        }
        commands.push(gfx_ui::Command::new(
            "scroller.resize",
            "Resize native transcript",
            move |_| {
                height.set(Dimension::length(320.));
                Ok(())
            },
        ));
        let reading = Rc::new(provider.visibility()?);
        let readout = self.readout.clone();
        let control = self.viewport.inner.rail.controller();
        let horizontal = self.viewport.inner.horizontal_rail.controller();
        let viewport_id = self.viewport.id();
        let uncontained_wheel = Rc::new(Cell::new(0));
        let outer_wheel = uncontained_wheel.clone();
        self.root.on_wheel(ctx, move |event| {
            if event.remaining_delta() != (0., 0.) {
                outer_wheel.set(outer_wheel.get() + 1);
            }
            Ok(())
        });
        commands.push(gfx_ui::Command::new("scroller.read","Read actual native scroller",move |e| {
            let ctx=e.build_context()?;
            let mut measured=Vec::new();
            for (name,handle) in boxes.borrow().iter() {
                if let Some(g)=handle.snapshot(ctx.tree)? {
                    let b=g.transform.transform_rect_bbox(g.border_box);
                    measured.push(json!({"name":name,"x":b.x0,"y":b.y0,"width":b.width(),"height":b.height()}));
                }
            }
            let visible=reading.snapshot()?;
            let edges=provider.scrollable()?;
            let node = ctx.tree.node(viewport_id)?;
            let rtl = node.style().direction.is_rtl();
            let layout = node.layout();
            let client_left = layout.border.left + if rtl { layout.scrollbar_size.width } else { 0. };
            let inline_origin = if rtl { horizontal.max_offset() } else { 0. };
            let result:Value=json!({"scrollTop":control.logical_offset(),
                "direction":if rtl { "rtl" } else { "ltr" },"clientLeft":client_left,
                "scrollLeft":horizontal.logical_offset() - inline_origin,
                "clientWidth":horizontal.viewport_extent(),
                "scrollWidth":horizontal.content_extent(),"uncontainedWheel":uncontained_wheel.get(),
                "scrollHeight":control.content_extent(),"clientHeight":control.viewport_extent(),
                "scrollable":{"start":edges.start,"end":edges.end},
                "visibility":{"currentAnchorId":visible.current_anchor_id,"visibleMessageIds":visible.visible_message_ids},
                "boxes":measured});
            readout.set_if_changed(result.to_string());Ok(())
        }));
        let owner = self.id();
        self.root.on_mounted(ctx, move |e| {
            let mut ctx = e.build_context()?;
            for command in &commands {
                ctx.register_command(owner, command)?;
            }
            Ok(())
        });
        Ok(())
    }
}
