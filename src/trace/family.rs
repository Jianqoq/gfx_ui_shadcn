//! The same owner index resolves direct-child title shimmer, sibling inset and action rings.
use super::TraceStatus;
use crate::{
    bindings::Bindings,
    data,
    direction::{Direction, DirectionReading},
    motion,
    part_index::{Entries, Family as PartFamily},
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    ids::ElementId,
    layout::StyleExt,
    lib::taffy::{Dimension, Display, FlexDirection},
    motion::MotionPolicy,
    prelude::*,
    props::BorderRadius,
    text::TextStyle,
    var::{State, StateCell},
};
use std::{collections::HashMap, ops::Deref, time::Duration};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Root,
    Line,
    Title,
    Icon,
    Action,
    Trigger,
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Facts {
    pub shimmer: bool,
    pub after_title: bool,
    pub action_ring: bool,
    pub trigger_error: bool,
}
pub(super) struct Family;
impl PartFamily for Family {
    const NAME: &'static str = "Trace";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = Kind;
    type Scope = bool;
    type Facts = Facts;
    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Facts>> {
        let mut facts = HashMap::with_capacity(live.len());
        for (&id, entry) in live {
            let parent = data.source_parent(ctx, id)?;
            let mut result = Facts::default();
            match entry.kind {
                Kind::Title => {
                    result.shimmer = parent.is_some_and(|parent| {
                        data.matches(ctx, parent, "slot", "trace-line")
                            && data.matches(ctx, parent, "status", "running")
                    });
                }
                Kind::Icon => {
                    if let Some(parent) = parent {
                        let generated_after = entry.scope.get() == Some(true);
                        for sibling in ctx.tree.node(parent)?.child_ids() {
                            if sibling == id && !generated_after {
                                break;
                            }
                            if data.matches(ctx, sibling, "slot", "trace-title") {
                                result.after_title = true;
                                break;
                            }
                        }
                    }
                }
                Kind::Action => {
                    result.action_ring = parent
                        .is_some_and(|parent| data.matches(ctx, parent, "slot", "trace"))
                        && ctx
                            .tree
                            .node(id)?
                            .child_ids()
                            .any(|child| data.matches(ctx, child, "slot", "trace-line"));
                }
                Kind::Trigger => {
                    let mut children: Vec<_> = ctx.tree.node(id)?.child_ids().collect();
                    while let Some(child) = children.pop() {
                        if data.matches(ctx, child, "status", "error") {
                            result.trigger_error = true;
                            break;
                        }
                        children.extend(ctx.tree.node(child)?.child_ids());
                    }
                }
                Kind::Root | Kind::Line => {}
            }
            facts.insert(id, result);
        }
        Ok(facts)
    }
}
pub(super) struct TracePart {
    part: crate::part_index::Part<Family>,
    _data: data::Provider,
    attributes: State<data::Attributes>,
    slot: &'static str,
}
impl TracePart {
    pub fn new(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        kind: Kind,
        slot: &'static str,
    ) -> anyhow::Result<Self> {
        let part = crate::part_index::Part::new(ctx, owner, kind)?;
        let attributes = State::new(data::Attributes::default().with("slot", slot));
        let provider = data::Provider::new(ctx, owner)?;
        provider.bind(ctx, &attributes)?;
        Ok(Self {
            part,
            _data: provider,
            attributes,
            slot,
        })
    }
    pub fn bind_status(&self, status: &StateCell<TraceStatus>) {
        let attributes = self.attributes.clone();
        let slot = self.slot;
        self.bindings.watch(status, move |status| {
            let next = data::Attributes::default().with("slot", slot);
            attributes.set_if_changed(if let Some(status) = status.data() {
                next.with("status", status)
            } else {
                next
            });
        });
    }
}
impl Deref for TracePart {
    type Target = crate::part_index::Part<Family>;
    fn deref(&self) -> &Self::Target {
        &self.part
    }
}

/// The source uses the standard CSS easing for color, transform and height.
pub(super) fn timing(policy: MotionPolicy, ms: u64) -> MotionPolicy {
    if policy.duration().is_some() {
        MotionPolicy::Animated(Duration::from_millis(ms))
    } else {
        MotionPolicy::Instant
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Hover(pub bool);

pub(super) fn row(root: &mut DynChildren, scope: &Bindings, direction: &DirectionReading) {
    let direction = direction.source();
    root.display(Display::Flex)
        .width(Dimension::fit_content())
        .max_width(pct(100.0))
        .min_width(px(0.0))
        .align_items(align_center())
        .flex_direction(&scope.cell([direction.dependency()], move || {
            if direction.get_val() == Direction::Rtl {
                FlexDirection::RowReverse
            } else {
                FlexDirection::Row
            }
        }));
}
pub(super) fn stack(
    root: &mut DynChildren,
    scope: &Bindings,
    direction: &DirectionReading,
    gap: f32,
) {
    let direction = direction.source();
    root.display(Display::Flex)
        .width(pct(100.0))
        .min_width(px(0.0))
        .flex_direction(flex_column())
        .gap(px(gap))
        .align_items(&scope.cell([direction.dependency()], move || {
            if direction.get_val() == Direction::Rtl {
                align_end()
            } else {
                align_start()
            }
        }));
}

/// Every glyph shares the current color, while description paint has its own muted recipe.
pub(super) fn foreground(
    ctx: &mut BuildContext,
    owner: ElementId,
    scope: &Bindings,
    theme: &Theme,
    hovered: StateCell<bool>,
    error: StateCell<bool>,
    line: bool,
) -> gfx_ui::errors::Result<()> {
    let tokens = theme.tokens.clone();
    let target = scope.cell(
        [
            tokens.dependency(),
            hovered.dependency(),
            error.dependency(),
        ],
        move || {
            let tokens = tokens.get_val();
            if error.get_val() {
                tokens.destructive
            } else if hovered.get_val() {
                tokens.foreground
            } else {
                tokens.muted_foreground
            }
        },
    );
    let policy = theme.motion.clone();
    let policy = scope.cell([policy.dependency()], move || timing(policy.get_val(), 150));
    let color = motion::bind(ctx, owner, scope, target.as_state(), policy.as_state());
    ctx.provide_default_text_style(
        owner,
        scope.value([color.dependency()], move || TextStyle {
            color: Some(Brush::Solid(color.get_val())),
            font_size: line.then_some(14.0),
            line_height: line.then_some(20.0.into()),
            ..Default::default()
        }),
    )?;
    Ok(())
}
pub(super) fn outline(
    root: &mut Rect,
    scope: &Bindings,
    theme: &Theme,
    focus: StateCell<bool>,
    enabled: StateCell<bool>,
) {
    let tokens = theme.tokens.clone();
    let radius = tokens.clone();
    root.color(Color::TRANSPARENT)
        .border_radius(&scope.cell([radius.dependency()], move || {
            BorderRadius::all(radius.get_val().radius * 0.8)
        }))
        .ring(
            &scope.cell([focus.dependency(), enabled.dependency()], move || {
                if focus.get_val() && enabled.get_val() {
                    3.0
                } else {
                    0.0
                }
            }),
            &scope.cell([tokens.dependency()], move || {
                alpha(tokens.get_val().ring, 0.5)
            }),
        );
}

pub(super) fn metadata(
    ctx: &mut BuildContext,
    owner: &impl Widget,
    slot: &'static str,
) -> anyhow::Result<data::Provider> {
    let provider = data::Provider::new(ctx, owner)?;
    provider.bind(
        ctx,
        &State::new(data::Attributes::default().with("slot", slot)),
    )?;
    Ok(provider)
}
