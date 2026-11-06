//! Native Motion targets and real hit geometry for the retained notification.
use super::super::model::{Model, Record};
use super::{SonnerRow, gesture::DragValue, pose::Pose, skin::styled};
use crate::{motion, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    interaction::PointerEvents,
    layout::StyleExt,
    lib::taffy::{Dimension, LengthPercentageAuto},
    motion::{Ease, MotionPolicy},
    prelude::*,
    utils::flags::common::CommonFlag,
    var::StateCell,
};
use std::{rc::Rc, time::Duration};

const CSS_EASE_OUT: Ease = Ease::CubicBezier(0.0, 0.0, 0.58, 1.0);

impl SonnerRow {
    pub(super) fn bind_motion(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        model: &Rc<Model>,
        record: &Rc<Record>,
        drag: &StateCell<DragValue>,
    ) -> gfx_ui::errors::Result<()> {
        let owner = self.id();
        let scope = &self.bindings;
        let entered = StateCell::new(false);
        let started = entered.clone();
        let enter = ctx.frame_callback(owner, move || {
            started.set_if_changed(true);
            Ok(())
        })?;
        let weak = Rc::downgrade(model);
        let row = Rc::downgrade(record);
        let started = entered.clone();
        let body = self.body.id();
        let props = model.props.clone();
        let notice = record.notice.clone();
        self.body.on_layout_update(ctx, move |event| {
            let (_, height) = event.size(body)?;
            if let (Some(model), Some(row)) = (weak.upgrade(), row.upgrade()) {
                let border = if styled(&props.get_ref(), &notice.get_ref()) {
                    2.0
                } else {
                    0.0
                };
                model.measure(&row, height + border);
            }
            if !started.get_val() {
                enter.request();
            }
            Ok(())
        });

        let stack = record.stack.clone();
        let mode = theme.motion.clone();
        let ready = entered.clone();
        let height_target = scope.cell(
            [stack.dependency(), mode.dependency(), entered.dependency()],
            move || {
                (
                    stack.get_val().target_height(),
                    policy(mode.get_val(), ready.get_val(), 400),
                    motion::CSS_EASE,
                )
            },
        );
        let height = motion::bind_target(ctx, owner, scope, height_target.as_state());
        let h = height.clone();
        let stack = record.stack.clone();
        let adjusted = height.clone();
        self.root
            .position(absolute())
            .height(&scope.cell([h.dependency()], move || Dimension::length(h.get_val())))
            .inset_top(
                &scope.cell([stack.dependency(), adjusted.dependency()], move || {
                    let s = stack.get_val();
                    LengthPercentageAuto::length(if s.position.top() {
                        s.anchor
                    } else {
                        s.anchor - adjusted.get_val()
                    })
                }),
            );
        let s = record.stack.clone();
        self.root.width(&scope.cell([s.dependency()], move || {
            Dimension::length(s.get_val().width)
        }));
        let s = record.stack.clone();
        self.root.inset_left(&scope.cell([s.dependency()], move || {
            LengthPercentageAuto::length(s.get_val().x)
        }));
        self.body
            .position(absolute())
            .inset_left(px(0.0))
            .inset_right(px(0.0))
            .inset_top(px(0.0));

        let stack = record.stack.clone();
        let mode = theme.motion.clone();
        let ready = entered.clone();
        let offset = drag.clone();
        let props = model.props.clone();
        let target = scope.cell(
            [
                stack.dependency(),
                mode.dependency(),
                entered.dependency(),
                drag.dependency(),
                props.dependency(),
            ],
            move || {
                let stack = stack.get_val();
                let offset = offset.get_val();
                let ready = ready.get_val();
                let collapsed_exit = stack.ending && stack.index != 0 && !stack.expanded;
                let (ms, ease) = if stack.swipe.is_some() {
                    (200, CSS_EASE_OUT)
                } else if collapsed_exit {
                    (500, motion::CSS_EASE)
                } else {
                    (400, motion::CSS_EASE)
                };
                (
                    Pose::new(stack, props.get_ref().gap, ready, offset.offset),
                    policy(
                        mode.get_val(),
                        ready && (!offset.active || stack.ending),
                        ms,
                    ),
                    ease,
                )
            },
        );
        let pose = motion::bind_target(ctx, owner, scope, target.as_state());
        let s = record.stack.clone();
        let transform_height = height.clone();
        let transform = scope.cell(
            [pose.dependency(), s.dependency(), height.dependency()],
            move || {
                pose.get_val()
                    .affine(s.get_val().width, transform_height.get_val())
            },
        );
        self.root.translate(&transform);
        let s = record.stack.clone();
        let shape = scope.cell(
            [s.dependency(), transform.dependency(), height.dependency()],
            move || {
                let s = s.get_val();
                (s.visible && !s.ending).then(|| {
                    (
                        s.x,
                        s.anchor,
                        s.width,
                        height.get_val(),
                        transform.get_val(),
                    )
                })
            },
        );
        let dirty = self.root.get_base().get_common_dirty();
        // The transform binding invalidates paint. Moving a live hit target also
        // requires the window's coalesced hit refresh after geometry is committed.
        scope.watch(shape.as_state(), move |_| {
            dirty.set(dirty.get() | CommonFlag::POINTER_DIRTY)
        });

        let stack = record.stack.clone();
        let mode = theme.motion.clone();
        let ready = entered.clone();
        let target = scope.cell(
            [stack.dependency(), mode.dependency(), entered.dependency()],
            move || {
                let stack = stack.get_val();
                let ready = ready.get_val();
                let (ms, ease) = if stack.swipe.is_some() {
                    (200, CSS_EASE_OUT)
                } else if stack.ending && stack.index != 0 && !stack.expanded {
                    (200, motion::CSS_EASE)
                } else {
                    (400, motion::CSS_EASE)
                };
                (
                    if stack.visible && ready && !stack.ending {
                        1.0
                    } else {
                        0.0
                    },
                    policy(mode.get_val(), ready, ms),
                    ease,
                )
            },
        );
        self.root
            .opacity(&motion::bind_target(ctx, owner, scope, target.as_state()));
        let stack = record.stack.clone();
        let notice = record.notice.clone();
        let props = model.props.clone();
        let available = scope.cell(
            [stack.dependency(), notice.dependency(), props.dependency()],
            move || {
                let s = stack.get_val();
                let root = s.visible && !s.ending;
                let body = root
                    && (s.expanded || s.index == 0 || !styled(&props.get_ref(), &notice.get_ref()));
                (root, body)
            },
        );
        let root = self.root.interaction_handle();
        let body = self.body.interaction_handle();
        root.set_focus_target(true);
        scope.watch(available.as_state(), move |(row, contents)| {
            root.set_enabled(row);
            root.set_tab_stop(row);
            root.set_pointer_events(if row {
                PointerEvents::Auto
            } else {
                PointerEvents::None
            });
            body.set_enabled(contents);
            body.set_pointer_events(if contents {
                PointerEvents::Inherit
            } else {
                PointerEvents::None
            });
        });
        let stack = record.stack.clone();
        let notice = record.notice.clone();
        let props = model.props.clone();
        let mode = theme.motion.clone();
        let target = scope.cell(
            [
                stack.dependency(),
                notice.dependency(),
                props.dependency(),
                mode.dependency(),
            ],
            move || {
                let s = stack.get_val();
                let show =
                    s.index == 0 || s.expanded || !styled(&props.get_ref(), &notice.get_ref());
                (
                    if show { 1.0 } else { 0.0 },
                    policy(mode.get_val(), true, 400),
                    motion::CSS_EASE,
                )
            },
        );
        let body_alpha = motion::bind_target(ctx, owner, scope, target.as_state());
        self.body.opacity(&body_alpha);
        self.close.root.opacity(&body_alpha);
        Ok(())
    }
}

pub(super) fn policy(theme: MotionPolicy, enabled: bool, ms: u64) -> MotionPolicy {
    if enabled && theme.duration().is_some() {
        MotionPolicy::Animated(Duration::from_millis(ms))
    } else {
        MotionPolicy::Instant
    }
}
