use super::{
    ResizableGroupEvents, ResizableLayout, ResizablePanelGroupProps,
    model::{Model, parts::AttributesPart},
};
use crate::{bindings::Bindings, data::Attributes, native_alias::native_alias};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, DynChildrenHandle, Rect},
    hit_test::result::{BoxHitTestResult, HitTestEntry},
    input::MouseButton,
    interaction::spatial_index::ClipRegion,
    layout::StyleExt,
    macros::WidgetTrace,
    prelude::*,
    scene::scene_ctx::SceneCtx,
};
use std::rc::{Rc, Weak};

/// A group retains caller-owned panels and handles as ordinary direct children.
#[derive(WidgetTrace)]
pub struct ResizablePanelGroup {
    #[widget_trace]
    inner: Box<DynChildren>,
    model: Rc<Model>,
    attributes: AttributesPart,
    _bindings: Bindings,
}
impl ResizablePanelGroup {
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        props: ResizablePanelGroupProps<'_>,
        events: ResizableGroupEvents,
    ) -> gfx_ui::errors::Result<()> {
        let attributes = group_attributes(props.id.unwrap_or(&format!("{:?}", self.id())));
        self.model.configure(ctx, props, events)?;
        self.attributes.source.set_if_changed(attributes);
        Ok(())
    }

    pub fn children(&self) -> DynChildrenHandle {
        self.inner.handle()
    }

    pub fn surface_mut(&mut self) -> &mut Rect {
        self.inner.surface_mut()
    }

    pub fn group_ref(&self) -> ResizableGroupRef {
        ResizableGroupRef(Rc::downgrade(&self.model))
    }

    #[cfg(test)]
    pub(super) fn model_for_test(&self) -> &Model {
        &self.model
    }
}

/// Weak imperative reference. A retired group's layout reads empty and writes return an error.
#[derive(Clone)]
pub struct ResizableGroupRef(Weak<Model>);
impl ResizableGroupRef {
    pub fn get_layout(&self) -> ResizableLayout {
        self.0
            .upgrade()
            .map_or_else(ResizableLayout::new, |model| model.get_layout())
    }

    pub fn set_layout(&self, layout: &ResizableLayout) -> anyhow::Result<ResizableLayout> {
        self.0
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("ResizablePanelGroup has retired"))?
            .set_layout(layout)
    }
}

fn group_attributes(id: &str) -> Attributes {
    Attributes::default()
        .with("slot", "resizable-panel-group")
        .with("group", "")
        .with("id", id)
}
fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<ResizablePanelGroup>> {
    ctx.construct(|ctx| {
        let mut inner = DynChildren::build(ctx)?;
        let model = Model::new(ctx, inner.as_ref())?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        let orientation = model.orientation.clone();
        let direction = model.direction.clone();
        inner
            .display(flex())
            .width(pct(100.))
            .height(pct(100.))
            .min_width(px(0.))
            .min_height(px(0.))
            .flex_direction(&bindings.cell(
                [orientation.dependency(), direction.dependency()],
                move || orientation.get_val().direction(direction.get_val()),
            ))
            .clip_children(true);
        let id = inner.id();
        let attributes =
            AttributesPart::new(ctx, inner.as_ref(), group_attributes(&format!("{id:?}")))?;
        let weak = Rc::downgrade(&model);
        install_pointer(ctx, inner.surface_mut(), false, move || weak.upgrade());
        Ok(Box::new(ResizablePanelGroup {
            inner,
            model,
            attributes,
            _bindings: bindings,
        }))
    })
}

fn before(
    widget: &mut ResizablePanelGroup,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    // Existing direct children receive current weights before their style preparation.
    widget.model.prepare(ctx)?;
    let visible = widget.inner.before_compute_layout(ctx, visible)?;
    // DynChildren may have committed a mutation while preparing this host.
    widget.model.prepare(ctx)?;
    Ok(visible)
}
fn projected(widget: &mut ResizablePanelGroup, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<()> {
    let base = widget.inner.get_base();
    widget.model.project(
        &ctx.build_context(),
        base.inverse_world_transform(),
        widget.inner.is_visible(),
    )?;
    Ok(())
}
fn hit(
    widget: &ResizablePanelGroup,
    result: &mut BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    let base = widget.inner.get_base();
    if !result.ignores_subtree(widget.id())
        && result.pointer_events_allow(widget.inner.pointer_events())
        && base.is_enabled()
        && !clip.is_some_and(|clip| !clip.region.contains_point(point.0, point.1))
        && widget.inner.contains_point(point)?
        && let Some(target) = widget.model.target(point)
    {
        let cursor = widget.model.cursor();
        if let Some(handle) = target.handle {
            result.add_for_input(
                HitTestEntry {
                    target: handle,
                    position: point,
                    cursor,
                },
                true,
            );
        }
        result.add_for_input(
            HitTestEntry {
                target: widget.id(),
                position: point,
                cursor,
            },
            true,
        );
        return Ok(true);
    }
    widget.inner.hit_test(result, point, clip)
}
native_alias!([] ResizablePanelGroup => DynChildren, build:build,before:before,hit:hit,projected:projected);

pub(super) fn install_pointer(
    ctx: &mut BuildContext,
    root: &mut Rect,
    explicit: bool,
    group: impl Fn() -> Option<Rc<Model>> + Clone + 'static,
) {
    let find = group.clone();
    root.on_mouse_down(ctx, MouseButton::Left, move |event| {
        let Some(model) = find() else { return Ok(()) };
        let id = event.event.id;
        let point = (event.event.x, event.event.y);
        let Some(target) = model.target(point) else {
            return Ok(());
        };
        if target.handle == explicit.then_some(id) && event.pointer().buttons == [MouseButton::Left]
        {
            model.begin(id, target, point);
            if explicit {
                event.request_focus_with_visibility(id, false);
            }
        }
        Ok(())
    });
    let find = group.clone();
    root.on_drag_started(ctx, move |event| {
        if let Some(model) = find()
            && let Some(cursor) =
                model.native_drag_cursor(event.event.id, (event.event.x, event.event.y))?
        {
            event.set_cursor_icon(cursor);
        }
        Ok(())
    });
    let find = group.clone();
    root.on_drag(ctx, move |event| {
        if let Some(model) = find()
            && let Some(cursor) =
                model.native_drag_cursor(event.event.id, (event.event.x, event.event.y))?
        {
            event.set_cursor_icon(cursor);
        }
        Ok(())
    });
    let find = group.clone();
    root.on_mouse_up(ctx, MouseButton::Left, move |event| {
        if let Some(model) = find() {
            model.finish(
                event.event.id,
                (event.event.x, event.event.y),
                event.event.cancelled,
                event.event.released_over_target,
            )?;
        }
        Ok(())
    });
    if explicit {
        let find = group.clone();
        root.on_hovered(ctx, move |event| {
            if let Some(model) = find() {
                model.hover(Some(event.event.id));
            }
            Ok(())
        });
        root.on_hovered_out(ctx, move |_| {
            if let Some(model) = group() {
                model.hover(None);
            }
            Ok(())
        });
    }
}
