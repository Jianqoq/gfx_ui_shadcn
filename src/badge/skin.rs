//! Own the Badge declarations on its real render surface. The host owns input policy.
use super::{BadgeRenderProps, BadgeSurface, BadgeVariant, BadgeVisualState, badge_variants};
use crate::{
    bindings::Bindings,
    data,
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    motion,
    part_index::{Entries, Family},
    theme::{Theme, Tokens, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, HandlerScope, Widget},
    elements::SvgDescendantStyle,
    ids::ElementId,
    interaction::PointerEvents,
    lib::taffy::{Dimension, LengthPercentage, Overflow},
    motion::MotionPolicy,
    prelude::*,
    props::{BorderRadius, BorderWidths, RectShadow, RectShadowLayer},
    text::{
        TextColorReading, TextColorScope, TextStyle, TextUnderline, TextUnderlinePaint, TextWeight,
        TextWrap,
    },
    var::StateCell,
};
use std::collections::HashMap;

#[derive(Clone, Copy, Default, PartialEq)]
struct Edges {
    start: bool,
    end: bool,
    measured: bool,
}
struct Badges;
impl Family for Badges {
    const NAME: &'static str = "Badge";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = ();
    type Scope = ();
    type Facts = Edges;

    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Edges>> {
        let mut facts = HashMap::with_capacity(live.len());
        for &id in live.keys() {
            // Before a badge's first box, initial child attributes are part of its starting
            // recipe. A later attribute change transitions from already displayed padding.
            let (width, height) = ctx.tree.node(id)?.size();
            facts.insert(
                id,
                Edges {
                    measured: width > 0.0 || height > 0.0,
                    ..Edges::default()
                },
            );
        }
        for (id, edge) in data.matching_values(ctx, "icon", &["inline-start", "inline-end"]) {
            for ancestor in ctx.tree.node(id)?.ancestors().skip(1) {
                if let Some(edges) = facts.get_mut(&ancestor.id()) {
                    edges.start |= edge == "inline-start";
                    edges.end |= edge == "inline-end";
                }
            }
        }
        Ok(facts)
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Inputs {
    tokens: Tokens,
    variant: BadgeVariant,
    invalid: bool,
    anchor: bool,
}

#[derive(Default)]
struct Observers {
    hovered: StateCell<bool>,
    focused: StateCell<bool>,
    enter: HandlerScope,
    leave: HandlerScope,
    focus: HandlerScope,
    blur: HandlerScope,
}

impl Observers {
    fn prepare(
        &mut self,
        ctx: &mut BuildContext,
        root: &mut impl Widget,
    ) -> gfx_ui::errors::Result<()> {
        let id = root.id();
        if !self.enter.is_alive() {
            let hover = self.hovered.clone();
            root.on_hovered(ctx, move |_| {
                hover.set_if_changed(true);
                Ok(())
            });
            self.enter = ctx.hovered_scope(id);
        }
        if !self.leave.is_alive() {
            let hover = self.hovered.clone();
            root.on_hovered_out(ctx, move |_| {
                hover.set_if_changed(false);
                Ok(())
            });
            self.leave = ctx.hovered_out_scope(id);
        }
        if !self.focus.is_alive() {
            let focused = self.focused.clone();
            self.focus = ctx.observe_focused(id, move |event| {
                focused.set_if_changed(event.event.focus_visible);
                Ok(())
            })?;
        }
        if !self.blur.is_alive() {
            let focused = self.focused.clone();
            self.blur = ctx.observe_blurred(id, move |_| {
                focused.set_if_changed(false);
                Ok(())
            })?;
        }
        Ok(())
    }
}

pub(super) struct Skin {
    part: crate::part_index::Part<Badges>,
    _attributes: data::Provider,
    incoming: Bindings,
    inputs: StateCell<Inputs>,
    policy: StateCell<MotionPolicy>,
    direction: LayoutDirectionReading,
    inherited: TextColorReading,
    observers: Observers,
    underline: StateCell<Option<TextUnderline>>,
}

impl Skin {
    pub(super) fn new(
        ctx: &mut BuildContext,
        root: &mut impl BadgeSurface,
    ) -> gfx_ui::errors::Result<Self> {
        let owner = root.id();
        if root.badge_surface_mut().id() != owner {
            return Err(anyhow::anyhow!("Badge surface must be the render root").into());
        }
        ctx.provide_svg_descendant_style(
            owner,
            SvgDescendantStyle {
                direct_size: Some([12.0, 12.0]),
                direct_pointer_events: Some(PointerEvents::None),
                inherit_current_color: true,
            },
        )?;
        let part = crate::part_index::Part::<Badges>::new(ctx, root, ())?;
        let attrs = data::Provider::new(ctx, root)?;
        let bindings = &part.bindings;
        let incoming = Bindings::default();
        let release_incoming = incoming.clone();
        bindings.on_retire(move || release_incoming.clear());
        let inputs = StateCell::<Inputs>::default();
        let policy = StateCell::new(MotionPolicy::Instant);
        let direction = use_layout_direction(ctx, root)?;
        let inherited = ctx.text_color_reader(owner, TextColorScope::Ancestors)?;
        let mut observers = Observers::default();
        observers.prepare(ctx, root)?;

        let config = inputs.clone();
        let metadata = bindings.value([config.dependency()], move || {
            data::Attributes::default().with("slot", "badge").with(
                "variant",
                badge_variants(config.get_val().variant).data_variant(),
            )
        });
        attrs.bind(ctx, metadata.as_state())?;
        let config = inputs.clone();
        let invalid = bindings.cell([config.dependency()], move || config.get_val().invalid);
        root.semantic_invalid(&invalid);

        let flow = direction.source();
        let edges = part.facts();
        let [left, right] = [true, false].map(|start| {
            let edges = edges.clone();
            let policy = policy.clone();
            let target = bindings.cell([edges.dependency(), policy.dependency()], move || {
                let edges = edges.get_val();
                let marked = if start { edges.start } else { edges.end };
                let policy = if edges.measured {
                    policy.get_val()
                } else {
                    MotionPolicy::Instant
                };
                (if marked { 6.0 } else { 8.0 }, policy, motion::STANDARD)
            });
            let pixels = motion::bind_target(ctx, owner, bindings, target.as_state());
            bindings.cell([pixels.dependency()], move || {
                LengthPercentage::length(pixels.get_val())
            })
        });
        root.display(flex())
            .width(Dimension::fit_content())
            .height(px(20.0))
            .flex_shrink(0.0)
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center())
            .gap(px(4.0))
            .pad_top(px(2.0))
            .pad_bottom(px(2.0))
            .overflow_x(Overflow::Hidden)
            .overflow_y(Overflow::Hidden)
            .pad_left(&left)
            .pad_right(&right)
            .layout_direction(&bindings.cell([flow.dependency()], move || {
                flow.get_val().unwrap_or_default()
            }));

        let config = inputs.clone();
        let hover = observers.hovered.clone();
        let focused = observers.focused.clone();
        let inherited_color = inherited.source();
        let ancestor = inherited_color.clone();
        let target = bindings.cell(
            [
                config.dependency(),
                hover.dependency(),
                focused.dependency(),
                ancestor.dependency(),
            ],
            move || {
                let config = config.get_val();
                let base = match ancestor.get_ref().as_ref() {
                    Some(Brush::Solid(color)) => *color,
                    _ => config.tokens.foreground,
                };
                badge_variants(config.variant).colors(
                    config.tokens,
                    base,
                    BadgeVisualState {
                        anchor: config.anchor,
                        invalid: config.invalid,
                        hovered: hover.get_val(),
                        focus_visible: focused.get_val(),
                    },
                )
            },
        );
        let colors = motion::bind(ctx, owner, bindings, target.as_state(), &policy);
        let config = inputs.clone();
        let radius = bindings.cell([config.dependency()], move || {
            let config = config.get_val();
            badge_variants(config.variant).radius(config.tokens)
        });
        let radius = motion::bind(ctx, owner, bindings, radius.as_state(), &policy);
        let radius = bindings.cell([radius.dependency()], move || {
            BorderRadius::all(radius.get_val())
        });
        let p = colors.clone();
        let surface = root.badge_surface_mut();
        surface
            .clip_children(true)
            .border_radius(&radius)
            .border_widths(BorderWidths::all(1.0))
            .color(bindings.value([p.dependency()], move || {
                Brush::Solid(p.get_val().background)
            }));
        let p = colors.clone();
        surface.border_color(
            bindings.value([p.dependency()], move || Brush::Solid(p.get_val().border)),
        );
        let focused = observers.focused.clone();
        let focus = focused.clone();
        let spread = bindings.cell([focus.dependency()], move || {
            if focus.get_val() { 3.0 } else { 0.0 }
        });
        let spread = motion::bind(ctx, owner, bindings, spread.as_state(), &policy);
        let p = colors.clone();
        let config = inputs.clone();
        surface.shadows(bindings.value(
            [
                p.dependency(),
                spread.dependency(),
                focused.dependency(),
                config.dependency(),
            ],
            move || {
                let ring = p.get_val().ring;
                let width = spread.get_val();
                let mut layers = Vec::new();
                if focused.get_val() {
                    // Chromium's auto outline is painted over the authored box-shadow ring:
                    // a tinted inner pixel on top of its opaque 2px contrast boundary.
                    layers.push(focus_layer(1.0, alpha(config.get_val().tokens.ring, 0.5)));
                    layers.push(focus_layer(2.0, Color::WHITE));
                }
                if width > 0.0 && ring.a != 0 {
                    layers.push(focus_layer(width, ring));
                }
                layers
            },
        ));

        let underline_colors = colors.clone();
        let config = inputs.clone();
        let hover = observers.hovered.clone();
        ctx.provide_default_text_style(
            owner,
            bindings.value(
                [
                    colors.dependency(),
                    config.dependency(),
                    hover.dependency(),
                    inherited_color.dependency(),
                ],
                move || {
                    let native_brush = inherited_color.get_ref();
                    let inherits_non_css_brush = config.get_val().variant == BadgeVariant::Ghost
                        && !hover.get_val()
                        && native_brush
                            .as_ref()
                            .is_some_and(|brush| !matches!(brush, Brush::Solid(_)));
                    TextStyle {
                        font_size: Some(12.0),
                        line_height: Some(16.0.into()),
                        weight: Some(TextWeight::MEDIUM),
                        wrap: Some(TextWrap::None),
                        color: (!inherits_non_css_brush)
                            .then(|| Brush::Solid(colors.get_val().foreground)),
                        ..Default::default()
                    }
                },
            ),
        )?;

        let config = inputs.clone();
        let hover = observers.hovered.clone();
        let decoration = TextUnderline::new(4.0, 1.0).map_err(anyhow::Error::new)?;
        let underline = bindings
            .cell([config.dependency(), hover.dependency()], move || {
                badge_variants(config.get_val().variant)
                    .underline(hover.get_val())
                    .then_some(decoration)
            })
            .as_state()
            .clone();
        let geometry = underline.clone();
        let paint = bindings.cell(
            [geometry.dependency(), underline_colors.dependency()],
            move || {
                geometry.get_val().map(|underline| TextUnderlinePaint {
                    underline,
                    color: underline_colors.get_val().foreground,
                })
            },
        );
        ctx.provide_text_underline(owner, paint.as_state())?;

        Ok(Self {
            part,
            _attributes: attrs,
            incoming,
            inputs,
            policy,
            direction,
            inherited,
            observers,
            underline,
        })
    }

    pub(super) fn prepare(
        &mut self,
        ctx: &mut BuildContext,
        root: &mut impl Widget,
    ) -> gfx_ui::errors::Result<()> {
        self.part.prepare(ctx)?;
        self.direction.prepare(ctx)?;
        self.inherited.prepare(ctx)?;
        self.observers.prepare(ctx, root)
    }

    pub(super) fn configure(
        &self,
        theme: &Theme,
        props: BadgeRenderProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        if !self.part.is_alive() {
            return Err(anyhow::anyhow!("Badge has retired").into());
        }
        self.incoming.clear();
        // An explicit setup establishes the starting recipe immediately. Subsequent live changes
        // go through the same owner-scoped CSS transition as hover and focus.
        self.policy.set_if_changed(MotionPolicy::Instant);
        let variant = props
            .variant_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.variant));
        let invalid = props.invalid.cloned().unwrap_or_default();
        let tokens = theme.tokens.clone();
        let anchor = props.anchor;
        let incoming = self.incoming.cell(
            [
                variant.dependency(),
                invalid.dependency(),
                tokens.dependency(),
            ],
            move || Inputs {
                tokens: tokens.get_val(),
                variant: variant.get_val(),
                invalid: invalid.get_val(),
                anchor,
            },
        );
        let output = self.inputs.clone();
        self.incoming.watch(incoming.as_state(), move |value| {
            output.set_if_changed(value)
        });
        let policy = self.policy.clone();
        self.incoming
            .watch(&theme.motion, move |value| policy.set_if_changed(value));
        Ok(())
    }

    pub(super) fn underline(&self) -> StateCell<Option<TextUnderline>> {
        self.underline.clone()
    }
}

fn focus_layer(spread: f32, color: Color) -> RectShadowLayer {
    RectShadowLayer::new(RectShadow::new(0.0, 0.0, 0.0).outer().spread(spread), color)
}
