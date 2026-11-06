//! Structural selectors and retained paint for the official OTP slot, group and separator.
use super::InputOTPContext;
use crate::{
    animation_cycle,
    bindings::Bindings,
    data, motion,
    part_index::{Entries, Family, Part},
    style::{ControlColors, Style},
    theme::{FONT_FAMILY, Mode, Theme, Tokens, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Svg, Text},
    ids::ElementId,
    layout::StyleExt,
    lib::taffy::Dimension,
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths, RectShadow},
    semantics::SemanticRole,
    text::TextWeight,
    var::{State, StateCell},
};
use std::{collections::HashMap, time::Duration};

const MINUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/></svg>"#;

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Container,
    Group,
    Slot,
}
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Facts {
    first: bool,
    last: bool,
    invalid_descendant: bool,
}
pub(super) struct OTPParts;
pub(super) type StructuralPart = Part<OTPParts>;
impl Family for OTPParts {
    const NAME: &'static str = "Input OTP";
    type Kind = Kind;
    type Scope = bool;
    type Facts = Facts;

    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Facts>> {
        let mut facts: HashMap<ElementId, Facts> = HashMap::new();
        for (&id, entry) in live {
            if !matches!(entry.kind, Kind::Slot) {
                continue;
            }
            let Some(parent) = ctx.tree.node(id)?.parent() else {
                continue;
            };
            let mut siblings = parent.child_ids().filter(|id| data.is_mounted(ctx, *id));
            let first = siblings.next();
            let last = siblings.last().or(first);
            let direct = live
                .get(&parent.id())
                .is_some_and(|entry| matches!(entry.kind, Kind::Container));
            // The source appends its editor after authored direct children. Within an
            // ordinary group, first/last use live siblings, independent of the slot index.
            let slot = facts.entry(id).or_default();
            slot.first = first == Some(id);
            slot.last = !direct && last == Some(id);
            if entry.scope.get() == Some(true) {
                for ancestor in parent.ancestors() {
                    if live
                        .get(&ancestor.id())
                        .is_some_and(|entry| matches!(entry.kind, Kind::Group))
                    {
                        facts.entry(ancestor.id()).or_default().invalid_descendant = true;
                    }
                }
            }
        }
        for &id in live.keys() {
            facts.entry(id).or_default();
        }
        Ok(facts)
    }
}

pub(super) fn container_part(
    ctx: &mut BuildContext,
    root: &impl Widget,
) -> gfx_ui::errors::Result<StructuralPart> {
    Part::new(ctx, root, Kind::Container)
}

pub(super) fn slot_size(style: Style) -> f32 {
    if style == Style::Nova { 32.0 } else { 36.0 }
}
fn radius(style: Style, tokens: Tokens) -> f32 {
    tokens.radius * if style == Style::Nova { 1.0 } else { 0.8 }
}
fn invalid_ring(tokens: Tokens) -> Color {
    alpha(
        tokens.destructive,
        if tokens.mode == Mode::Dark { 0.4 } else { 0.2 },
    )
}

#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct InputOTPGroup {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    part: Option<StructuralPart>,
    #[default(None)]
    data: Option<data::Provider>,
}
impl InputOTPGroup {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Group)?);
        self.data = Some(data::Provider::new(ctx, self.root.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        self.data.as_ref().unwrap().bind(
            ctx,
            &State::new(data::Attributes::default().with("slot", "input-otp-group")),
        )?;
        part.bindings.clear();
        let tokens = theme.tokens.clone();
        let style = theme.style.clone();
        let corners = part
            .bindings
            .cell([tokens.dependency(), style.dependency()], move || {
                BorderRadius::all(radius(style.get_val(), tokens.get_val()))
            });
        let facts = part.facts();
        let invalid = part.bindings.cell([facts.dependency()], move || {
            facts.get_val().invalid_descendant
        });
        let tokens = theme.tokens.clone();
        self.root
            .flex_direction(flex_row())
            .align_items(align_center())
            .flex_shrink(0.0);
        // DynChildren carries the native layout. Draw the group ring on its own surface so
        // any active slot remains above the group-level invalid ring.
        self.root.surface_mut().border_radius(&corners).ring(
            &part.bindings.cell([invalid.dependency()], move || {
                if invalid.get_val() { 3.0 } else { 0.0 }
            }),
            part.bindings.value([tokens.dependency()], move || {
                Brush::Solid(invalid_ring(tokens.get_val()))
            }),
        );
        Ok(())
    }
}

#[derive(Clone, Default)]
pub struct InputOTPSlotProps {
    pub index: usize,
    /// Only a slot with this state receives aria-invalid styling and marks its containing group.
    pub invalid: StateCell<bool>,
}

#[component(hierarchy:root {text caret_area {caret}},initialize:initialize,prepare:prepare)]
pub struct InputOTPSlot {
    #[child]
    pub root: Rect,
    #[child]
    text: Text,
    #[child]
    #[overlay]
    caret_area: Rect,
    #[child]
    #[opacity]
    caret: Rect,
    #[default(None)]
    part: Option<StructuralPart>,
    #[default(None)]
    data: Option<data::Provider>,
    #[default(StateCell::new(false))]
    active: StateCell<bool>,
}
impl InputOTPSlot {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Slot)?);
        self.data = Some(data::Provider::new(ctx, self.root.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)?;
        self.root
            .paint_layer(if self.active.get_val() { 10 } else { 0 });
        Ok(())
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &InputOTPContext,
        props: InputOTPSlotProps,
    ) -> gfx_ui::errors::Result<()> {
        context.0.owner.validate(ctx)?;
        let id = self.root.id();
        self.part.as_ref().unwrap().validate(ctx)?;
        self.drop_animations(ctx)?;
        let part = self.part.as_ref().unwrap();
        let scope = &part.bindings;
        scope.clear();
        part.bind_scope_source(&props.invalid);
        let projection = context.0.projection.clone();
        let index = props.index;
        let read = projection.clone();
        let unit = scope.cell([read.dependency()], move || read.get_ref().unit(index));
        let active = scope.cell([projection.dependency()], move || {
            projection.get_ref().active(index)
        });
        let paint = self.active.clone();
        scope.watch(active.as_state(), move |value| paint.set_if_changed(value));
        let active_flag = self.active.clone();
        let attributes = scope.value([active_flag.dependency()], move || {
            data::Attributes::default()
                .with("slot", "input-otp-slot")
                .with(
                    "active",
                    if active_flag.get_val() {
                        "true"
                    } else {
                        "false"
                    },
                )
        });
        self.data
            .as_ref()
            .unwrap()
            .bind(ctx, attributes.as_state())?;

        let tokens = theme.tokens.clone();
        let style = theme.style.clone();
        let size = scope.cell([style.dependency()], move || {
            Dimension::length(slot_size(style.get_val()))
        });
        self.root
            .width(&size)
            .height(&size)
            .flex_shrink(0.0)
            .align_items(align_center())
            .justify_content(justify_center())
            .exclude_from_semantics();
        let facts = part.facts();
        let edges = facts.clone();
        self.root
            .border_widths(&scope.cell([edges.dependency()], move || BorderWidths {
                left: if edges.get_val().first { 1.0 } else { 0.0 },
                ..BorderWidths::all(1.0)
            }));
        let style = theme.style.clone();
        self.root.border_radius(&scope.cell(
            [facts.dependency(), tokens.dependency(), style.dependency()],
            move || {
                let r = radius(style.get_val(), tokens.get_val());
                let Facts { first, last, .. } = facts.get_val();
                BorderRadius {
                    top_left: if first { r } else { 0.0 },
                    bottom_left: if first { r } else { 0.0 },
                    top_right: if last { r } else { 0.0 },
                    bottom_right: if last { r } else { 0.0 },
                }
            },
        ));
        let colors = slot_colors(ctx, id, scope, theme, &self.active, &props.invalid);
        self.root
            .color(color(scope, &colors, |colors| colors.background));
        self.root
            .border_color(color(scope, &colors, |colors| colors.border));
        let active = self.active.clone();
        let ring = scope.cell([active.dependency()], move || {
            if active.get_val() { 3.0 } else { 0.0 }
        });
        let width = motion::bind(ctx, id, scope, ring.as_state(), &theme.motion);
        self.root
            .ring(&width, color(scope, &colors, |colors| colors.ring));
        let style = theme.style.clone();
        self.root.shadow(
            RectShadow::new(0.0, 1.0, 1.0).outer(),
            scope.value([style.dependency()], move || {
                Brush::Solid(if style.get_val() == Style::Vega {
                    alpha(Color::BLACK, 0.05)
                } else {
                    Color::TRANSPARENT
                })
            }),
        );

        let character = unit.clone();
        self.text
            .text(scope.value([character.dependency()], move || {
                character
                    .get_val()
                    .map_or_else(String::new, |unit| String::from_utf16_lossy(&[unit]))
            }))
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .weight(TextWeight::NORMAL)
            .color(color(scope, &colors, |colors| colors.foreground));
        self.caret_area
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .inset_right(px(0.0))
            .inset_bottom(px(0.0))
            .align_items(align_center())
            .justify_content(justify_center());
        self.caret_area.set_enabled(false);
        let active = self.active.clone();
        self.caret
            .visible(
                &scope.cell([active.dependency(), unit.dependency()], move || {
                    active.get_val() && unit.get_val().is_none()
                }),
            )
            .width(px(1.0))
            .height(px(16.0))
            .color(color(scope, &colors, |colors| colors.foreground));
        let phase = animation_cycle::bind(
            ctx,
            self.caret.as_mut(),
            scope,
            &theme.motion,
            Duration::from_secs(1),
        );
        self.caret
            .opacity(&scope.cell([phase.dependency()], move || caret_opacity(phase.get_val())));
        Ok(())
    }
}

fn color(
    scope: &Bindings,
    source: &StateCell<ControlColors>,
    project: fn(ControlColors) -> Color,
) -> gfx_ui::var::Derived<Brush> {
    let source = source.clone();
    scope.value([source.dependency()], move || {
        Brush::Solid(project(source.get_val()))
    })
}
fn slot_colors(
    ctx: &mut BuildContext,
    id: ElementId,
    scope: &Bindings,
    theme: &Theme,
    active: &StateCell<bool>,
    invalid: &StateCell<bool>,
) -> StateCell<ControlColors> {
    let tokens = theme.tokens.clone();
    let active = active.clone();
    let invalid = invalid.clone();
    let target = scope.cell(
        [
            tokens.dependency(),
            active.dependency(),
            invalid.dependency(),
        ],
        move || {
            let tokens = tokens.get_val();
            let active = active.get_val();
            let invalid = invalid.get_val();
            ControlColors {
                background: if tokens.mode == Mode::Dark {
                    alpha(tokens.input, 0.3)
                } else {
                    Color::TRANSPARENT
                },
                foreground: tokens.foreground,
                border: if invalid {
                    tokens.destructive
                } else if active {
                    tokens.ring
                } else {
                    tokens.input
                },
                ring: if invalid {
                    invalid_ring(tokens)
                } else {
                    alpha(tokens.ring, 0.5)
                },
            }
        },
    );
    motion::bind(ctx, id, scope, target.as_state(), &theme.motion)
}
fn caret_opacity(phase: f32) -> f32 {
    // The browser animation repeats a 1s timeline with ease-out on each authored segment.
    if phase < 0.2 {
        1.0 - motion::ease(phase / 0.2, 0.0, 0.58)
    } else if phase < 0.5 {
        0.0
    } else if phase < 0.7 {
        motion::ease((phase - 0.5) / 0.2, 0.0, 0.58)
    } else {
        1.0
    }
}

#[component(hierarchy:root {icon},initialize:initialize)]
pub struct InputOTPSeparator {
    #[child]
    pub root: Rect,
    #[child]
    icon: Svg,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    data: Option<data::Provider>,
}
impl InputOTPSeparator {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.data = Some(data::Provider::new(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        self.data.as_ref().unwrap().bind(
            ctx,
            &State::new(data::Attributes::default().with("slot", "input-otp-separator")),
        )?;
        let tokens = theme.tokens.clone();
        let icon = gfx_ui::elements::SvgDocument::parse(MINUS, tokens.get_val().foreground)?;
        self.bindings.clear();
        self.root
            .color(Color::TRANSPARENT)
            .align_items(align_center())
            .flex_shrink(0.0)
            .semantic_role(SemanticRole::Separator);
        self.icon
            .document(icon)
            .width(px(16.0))
            .height(px(16.0))
            .flex_shrink(0.0)
            .current_color(
                &self
                    .bindings
                    .cell([tokens.dependency()], move || tokens.get_val().foreground),
            );
        self.icon.exclude_from_semantics();
        Ok(())
    }
}
