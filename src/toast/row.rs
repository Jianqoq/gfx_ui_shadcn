//! Retained Toast root. Only Motion changes its on-screen transform and animated height.
mod gesture;
mod pose;
use super::{
    ToastContext, ToastEntry, ToastPhase, ToastSwipe,
    store::{Record, Store},
};
use crate::{
    bindings::Bindings,
    motion,
    owner::Owner,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    ids::ElementId,
    interaction::PointerEvents,
    layout::StyleExt,
    lib::taffy::Dimension,
    macros::component,
    motion::MotionPolicy,
    prelude::*,
    props::{BorderRadius, BorderWidths, RectShadow, RectShadowLayer},
    semantics::{SemanticRole, SemanticTargets},
    var::StateCell,
};
use pose::{CURVE, Pose};
use std::{
    rc::{Rc, Weak},
    time::Duration,
};

#[derive(Clone)]
pub struct ToastHandle {
    context: ToastContext,
    entry: Weak<Record>,
}
impl ToastHandle {
    pub(super) fn new(context: ToastContext, record: &Rc<Record>) -> Self {
        Self {
            context,
            entry: Rc::downgrade(record),
        }
    }
    pub(super) fn record(&self) -> anyhow::Result<(Rc<Store>, Rc<Record>)> {
        let store = self.context.store()?;
        let record = self
            .entry
            .upgrade()
            .filter(|record| store.is_current(record))
            .ok_or_else(|| anyhow::anyhow!("Toast has retired"))?;
        Ok((store, record))
    }
    pub fn snapshot(&self) -> anyhow::Result<ToastEntry> {
        Ok(self.record()?.1.entry.get_ref().clone())
    }
    /// Mark a custom button, link or input subtree as ineligible to start a toast swipe.
    pub fn ignore_swipe(&self, ctx: &mut BuildContext, widget: &impl Widget) -> anyhow::Result<()> {
        let (store, record) = self.record()?;
        store.owner.validate(ctx)?;
        let id = widget.id();
        if !record.swipe_ignored.borrow().contains(&id) {
            let entry = Rc::downgrade(&record);
            ctx.on_unmount(id, move |_| {
                if let Some(record) = entry.upgrade() {
                    record
                        .swipe_ignored
                        .borrow_mut()
                        .retain(|owner| *owner != id);
                }
                Ok(())
            })?;
            record.swipe_ignored.borrow_mut().push(id);
        }
        Ok(())
    }

    pub fn close(&self) -> anyhow::Result<()> {
        let (store, record) = self.record()?;
        store.close(&record, None);
        Ok(())
    }
}

#[component(hierarchy:root {body {content} ring},initialize:initialize)]
pub struct Toast<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    #[opacity]
    pub root: Rect,
    #[child]
    #[opacity]
    body: Rect,
    #[child]
    pub content: W,
    #[child]
    #[overlay]
    ring: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    owner: Option<Owner>,
    #[default(false)]
    configured: bool,
}
impl<W: Widget + StyleExt + 'static> Toast<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Toast")?);
        self.bindings.attach(ctx, self.id())
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        toast: &ToastHandle,
        swipe_directions: &[ToastSwipe],
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let (store, record) = toast.record()?;
        store.owner.validate(ctx)?;
        if self.configured || record.owner.get().is_some() {
            return Err(anyhow::anyhow!("A Toast record owns one mounted row").into());
        }
        let owner = self.id();
        let lease = RowLease {
            record: Rc::downgrade(&record),
            owner,
        };
        ctx.on_unmount(owner, move |_| {
            drop(lease);
            Ok(())
        })?;
        record.owner.set(Some(owner));
        self.configured = true;
        let dimensions = StateCell::new((0.0, 0.0));
        let entered = StateCell::new(false);
        let offset = StateCell::new(gesture::SwipeOffset::default());
        self.bind_geometry(ctx, theme, &store, &record, &dimensions, &entered, &offset)?;
        gesture::install(
            ctx,
            self.root.as_ref(),
            &store,
            &record,
            swipe_directions,
            &offset,
        )?;
        self.bind_skin(ctx, theme, &record);
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn bind_geometry(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        store: &Rc<Store>,
        record: &Rc<Record>,
        size: &StateCell<(f32, f32)>,
        entered: &StateCell<bool>,
        offset: &StateCell<gesture::SwipeOffset>,
    ) -> anyhow::Result<()> {
        let b = &self.bindings;
        let owner = self.id();
        let signal = entered.clone();
        let enter = ctx.frame_callback(owner, move || {
            signal.set_if_changed(true);
            Ok(())
        })?;
        let dimensions = size.clone();
        let model = Rc::downgrade(store);
        let item = Rc::downgrade(record);
        let body = self.body.id();
        self.body.on_layout_update(ctx, move |event| {
            let (width, height) = event.size(body)?;
            let height = height + 2.0;
            let previous = dimensions.get_val();
            dimensions.set_if_changed((width + 2.0, height));
            if let (Some(model), Some(item)) = (model.upgrade(), item.upgrade()) {
                model.measure(&item, height);
            }
            if previous.1 == 0.0 {
                enter.request();
            }
            Ok(())
        });

        let stack = record.stack.clone();
        let geometry = size.clone();
        let height_target = b.cell([stack.dependency(), geometry.dependency()], move || {
            let stack = stack.get_val();
            let natural = geometry.get_val().1;
            if stack.expanded || stack.phase == ToastPhase::Ending || stack.front_height == 0.0 {
                natural
            } else {
                stack.front_height
            }
        });
        let theme_policy = theme.motion.clone();
        let entering = entered.clone();
        let target = height_target.clone();
        let height_command = b.cell(
            [
                theme_policy.dependency(),
                entering.dependency(),
                target.dependency(),
            ],
            move || {
                (
                    target.get_val(),
                    policy(theme_policy.get_val(), entering.get_val(), 150),
                    motion::CSS_EASE,
                )
            },
        );
        let height = motion::bind_target(ctx, owner, b, height_command.as_state());
        let height_property = height.clone();
        self.root
            .position(absolute())
            .inset_bottom(px(0.0))
            .inset_right(px(0.0))
            .width(pct(100.0))
            .height(&b.cell([height_property.dependency()], move || {
                Dimension::length(height_property.get_val())
            }))
            .border_widths(BorderWidths::all(1.0));
        self.body
            .position(absolute())
            .inset_left(px(0.0))
            .inset_right(px(0.0))
            .inset_top(px(0.0))
            .flex_direction(flex_column());
        self.content
            .width(pct(100.0))
            .min_width(px(0.0))
            .flex_shrink(0.0);
        let stack = record.stack.clone();
        let geometry = size.clone();
        let drag = offset.clone();
        let entering = entered.clone();
        let target_height = height_target.clone();
        let theme_policy = theme.motion.clone();
        let pose_command = b.cell(
            [
                stack.dependency(),
                geometry.dependency(),
                drag.dependency(),
                entering.dependency(),
                target_height.dependency(),
                theme_policy.dependency(),
            ],
            move || {
                let (width, _) = geometry.get_val();
                let drag = drag.get_val();
                let stack = stack.get_val();
                let entered = entering.get_val();
                let pose =
                    Pose::for_stack(stack, target_height.get_val(), width, drag.delta, entered);
                (
                    pose,
                    policy(
                        theme_policy.get_val(),
                        entered && (!drag.dragging || stack.phase == ToastPhase::Ending),
                        500,
                    ),
                    CURVE,
                )
            },
        );
        let pose = motion::bind_target(ctx, owner, b, pose_command.as_state());
        let rendered = pose.clone();
        let measured = size.clone();
        let box_height = height.clone();
        self.root.translate(&b.cell(
            [
                rendered.dependency(),
                measured.dependency(),
                box_height.dependency(),
            ],
            move || {
                rendered
                    .get_val()
                    .affine(measured.get_val().0, box_height.get_val())
            },
        ));
        let model = Rc::downgrade(store);
        let item = Rc::downgrade(record);
        let complete = ctx.frame_callback(owner, move || {
            if let (Some(model), Some(item)) = (model.upgrade(), item.upgrade()) {
                match item.stack.get_val().phase {
                    ToastPhase::Starting => model.complete_open(&item),
                    ToastPhase::Ending => model.complete_exit(&item),
                    ToastPhase::Open => {}
                }
            }
            Ok(())
        })?;
        let s = record.stack.clone();
        let target = pose_command.clone();
        let entering = entered.clone();
        let settled = b.cell(
            [
                s.dependency(),
                pose.dependency(),
                target.dependency(),
                entering.dependency(),
            ],
            move || {
                s.get_val().phase != ToastPhase::Open
                    && entering.get_val()
                    && pose.get_val() == target.get_val().0
            },
        );
        b.watch(settled.as_state(), move |done| {
            if done {
                complete.request();
            } else {
                complete.cancel();
            }
        });
        Ok(())
    }

    fn bind_skin(&mut self, ctx: &mut BuildContext, theme: &Theme, record: &Rc<Record>) {
        let b = &self.bindings;
        let t = theme.tokens.clone();
        let radius = b.cell([t.dependency()], move || {
            BorderRadius::all(t.get_val().radius + 8.0)
        });
        let t = theme.tokens.clone();
        let background = b.value([t.dependency()], move || Brush::Solid(t.get_val().popover));
        let t = theme.tokens.clone();
        let ring = b.cell([t.dependency()], move || {
            BorderRadius::all(t.get_val().radius + 11.0)
        });
        let focus = StateCell::new(false);
        let state = focus.clone();
        self.root.on_focused(ctx, move |e| {
            state.set_if_changed(e.event.focus_visible);
            Ok(())
        });
        let state = focus.clone();
        self.root.on_blurred(ctx, move |_| {
            state.set_if_changed(false);
            Ok(())
        });
        let focus_visible = focus.clone();
        let t = theme.tokens.clone();
        let stroke = b.value([focus.dependency(), t.dependency()], move || {
            let t = t.get_val();
            Brush::Solid(if focus_visible.get_val() {
                t.ring
            } else {
                t.border
            })
        });
        let t = theme.tokens.clone();
        let halo = b.value([focus.dependency(), t.dependency()], move || {
            Brush::Solid(if focus.get_val() {
                alpha(t.get_val().ring, 0.5)
            } else {
                Color::TRANSPARENT
            })
        });
        self.root
            .color(background)
            .border_color(stroke)
            .border_radius(&radius)
            .semantic_role(SemanticRole::Dialog);
        let item = Rc::downgrade(record);
        self.root
            .semantic_labelled_by(SemanticTargets::computed(move || {
                item.upgrade()
                    .and_then(|record| record.title.get())
                    .into_iter()
                    .collect()
            }));
        let item = Rc::downgrade(record);
        self.root
            .semantic_described_by(SemanticTargets::computed(move || {
                item.upgrade()
                    .and_then(|record| record.description.get())
                    .into_iter()
                    .collect()
            }));
        self.root.shadows(vec![
            RectShadowLayer::new(
                RectShadow::new(0.0, 10.0, 7.5).outer().spread(-3.0),
                alpha(Color::BLACK, 0.1),
            ),
            RectShadowLayer::new(
                RectShadow::new(0.0, 4.0, 3.0).outer().spread(-4.0),
                alpha(Color::BLACK, 0.1),
            ),
        ]);
        self.ring
            .position(absolute())
            .inset_left(px(-4.0))
            .inset_right(px(-4.0))
            .inset_top(px(-4.0))
            .inset_bottom(px(-4.0))
            .border_widths(BorderWidths::all(3.0))
            .border_radius(&ring)
            .color(Color::TRANSPARENT)
            .border_color(halo);
        // The painted focus outline must never intercept the controls inside the card.
        self.ring.set_pointer_events(PointerEvents::None);
        self.ring.semantics_handle().set_excluded(true);
        let stack = record.stack.clone();
        let theme_policy = theme.motion.clone();
        let opacity = b.cell([stack.dependency(), theme_policy.dependency()], move || {
            (
                if stack.get_val().limited { 0.0 } else { 1.0 },
                policy(theme_policy.get_val(), true, 500),
                motion::CSS_EASE,
            )
        });
        self.root
            .opacity(&motion::bind_target(ctx, self.id(), b, opacity.as_state()));
        let stack = record.stack.clone();
        let theme_policy = theme.motion.clone();
        let body_opacity = b.cell([stack.dependency(), theme_policy.dependency()], move || {
            let s = stack.get_val();
            (
                if s.index > 0 && !s.expanded { 0.0 } else { 1.0 },
                policy(theme_policy.get_val(), true, 250),
                CURVE,
            )
        });
        self.body.opacity(&motion::bind_target(
            ctx,
            self.id(),
            b,
            body_opacity.as_state(),
        ));
        let state = record.stack.clone();
        let available = b.cell([state.dependency()], move || {
            let state = state.get_val();
            let open = state.phase != ToastPhase::Ending && !state.limited;
            (open, open && (state.index == 0 || state.expanded))
        });
        let hit = self.root.interaction_handle();
        let content = self.body.interaction_handle();
        hit.set_focus_target(true);
        hit.set_tab_stop(false);
        b.watch(available.as_state(), move |(open, body)| {
            hit.set_enabled(open);
            hit.set_pointer_events(if open {
                PointerEvents::Auto
            } else {
                PointerEvents::None
            });
            content.set_enabled(body);
            content.set_pointer_events(if body {
                PointerEvents::Inherit
            } else {
                PointerEvents::None
            });
        });
    }
}
fn policy(policy: MotionPolicy, animated: bool, ms: u64) -> MotionPolicy {
    if animated && policy.duration().is_some() {
        MotionPolicy::Animated(Duration::from_millis(ms))
    } else {
        MotionPolicy::Instant
    }
}

struct RowLease {
    record: Weak<Record>,
    owner: ElementId,
}
impl Drop for RowLease {
    fn drop(&mut self) {
        if let Some(record) = self.record.upgrade()
            && record.owner.get() == Some(self.owner)
        {
            record.owner.set(None);
        }
    }
}
