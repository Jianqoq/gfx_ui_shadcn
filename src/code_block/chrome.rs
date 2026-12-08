use super::{
    CodeBlockSize, CodeBlockState, CodeBlockVariant,
    family::{CodePart, Kind, RootScope, Scope},
};
use crate::{
    data,
    direction::{Direction, DirectionReading, use_direction},
    motion,
    theme::{FONT_FAMILY, Mode, Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildId, DynChildren, Rect, Svg, SvgDocument, Text},
    interaction::PointerEvents,
    layout::StyleExt,
    lib::taffy::{
        Dimension, Display, FlexDirection, LengthPercentage, LengthPercentageAuto, Position,
    },
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::SemanticRole,
    text::{TextEllipsize, TextStyle, TextWeight, TextWrap},
    var::{State, StateCell},
};
use std::num::NonZeroUsize;

#[component(hierarchy:root,initialize:initialize,prepare:prepare,after_prepare:stack_actions)]
pub struct CodeBlock {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    part: Option<CodePart>,
    #[default(None)]
    direction: Option<DirectionReading>,
    #[default(None)]
    attributes: Option<data::Reading>,
    #[default(State::new(Vec::new()))]
    foreground: State<Vec<DynChildId>>,
    #[default(None)]
    foreground_key: Option<(u64, u64, u64)>,
    #[default(StateCell::new(false))]
    hovered: StateCell<bool>,
    #[default(StateCell::new(false))]
    focused_within: StateCell<bool>,
}
impl CodeBlock {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(CodePart::new(ctx, self.root.as_ref(), Kind::Root)?);
        self.direction = Some(use_direction(ctx, self.root.as_ref())?);
        self.attributes = Some(data::Reading::new(
            ctx,
            std::rc::Rc::downgrade(&self.root.get_base().get_redraw_signal()),
        ));
        self.root.foreground_children(&self.foreground);
        let id = self.id();
        let hovered = self.hovered.clone();
        let pointer = ctx.pointer_observer(id, move |event| {
            hovered.set_if_changed(event.is_within(id));
            Ok(())
        })?;
        pointer.set_enabled(true);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)?;
        let id = self.id();
        self.focused_within
            .set_if_changed(ctx.focused_element().is_some_and(|focused| {
                ctx.tree
                    .node(focused)
                    .is_ok_and(|node| node.ancestors().any(|ancestor| ancestor.id() == id))
            }));
        self.part.as_ref().unwrap().prepare(ctx)
    }

    fn stack_actions(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        let attributes = self.attributes.as_ref().unwrap();
        let key = (
            ctx.tree.structure_generation(),
            attributes.revision(),
            attributes.presence_revision(),
        );
        if self.foreground_key == Some(key) {
            return Ok(());
        }
        let root = ctx.tree.node(self.id())?;
        // Dynamic children are the committed suffix of the actual layout children.
        // Elevate direct actions for paint and hit testing while retaining their authored tab order.
        let prefix = root.child_ids().count().saturating_sub(self.root.len());
        let order = self
            .root
            .child_ids()
            .zip(root.child_ids().skip(prefix))
            .filter_map(|(id, element)| {
                attributes
                    .matches(ctx, element, "slot", "code-block-actions")
                    .then_some(id)
            })
            .collect::<Vec<_>>();
        if self.foreground.get_ref().as_slice() != order.as_slice() {
            self.foreground.set(order);
        }
        self.foreground_key = Some(key);
        Ok(())
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &CodeBlockState,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.part.validate(ctx)?;
        let bindings = &part.part.bindings;
        bindings.clear();
        let options = state.clone();
        let direction = self.direction.as_ref().unwrap().source();
        let hovered = self.hovered.clone();
        let focused_within = self.focused_within.clone();
        let scope = bindings.cell(
            [
                options.dependency(),
                direction.dependency(),
                hovered.dependency(),
                focused_within.dependency(),
            ],
            move || {
                Scope::Root(RootScope {
                    options: options.get_val(),
                    direction: direction.get_val(),
                    hovered: hovered.get_val(),
                    focused_within: focused_within.get_val(),
                })
            },
        );
        part.part.bind_scope_source(scope.as_state());
        let options = state.clone();
        let attributes = part.attributes();
        part.data(
            ctx,
            bindings
                .value([options.dependency()], move || {
                    let options = options.get_val();
                    attributes
                        .clone()
                        .with(
                            "size",
                            if options.size == CodeBlockSize::Sm {
                                "sm"
                            } else {
                                "default"
                            },
                        )
                        .with(
                            "variant",
                            if options.variant == CodeBlockVariant::Destructive {
                                "destructive"
                            } else {
                                "default"
                            },
                        )
                })
                .as_state(),
        )?;
        self.root
            .position(relative())
            .width(pct(100.))
            .min_width(px(0.))
            .flex_direction(flex_column())
            .align_items(align_stretch())
            .clip_children(true);
        let tokens = theme.tokens.clone();
        let facts = part.facts();
        let f = facts.clone();
        let t = tokens.clone();
        let fill = bindings.value([f.dependency(), t.dependency()], move || {
            let t = t.get_val();
            Brush::Solid(if t.mode == Mode::Dark && !f.get_val().destructive() {
                alpha(t.input, 0.3)
            } else {
                Color::TRANSPARENT
            })
        });
        let f = facts.clone();
        let t = tokens.clone();
        let border = bindings.value([f.dependency(), t.dependency()], move || {
            let f = f.get_val();
            let t = t.get_val();
            Brush::Solid(if f.destructive() {
                alpha(t.destructive, if t.mode == Mode::Dark { 0.4 } else { 0.3 })
            } else if f.focus_visible {
                t.ring
            } else {
                t.input
            })
        });
        let f = facts.clone();
        let t = tokens.clone();
        self.root
            .surface_mut()
            .color(fill)
            .border_widths(BorderWidths::all(1.))
            .border_color(border)
            .border_radius(&bindings.cell([t.dependency()], move || {
                BorderRadius::all(t.get_val().radius * 0.8)
            }))
            .ring(
                &bindings.cell([f.dependency()], move || {
                    if f.get_val().focus_visible { 3. } else { 0. }
                }),
                bindings.value([tokens.dependency()], move || {
                    Brush::Solid(alpha(tokens.get_val().ring, 0.5))
                }),
            );
        text_style(ctx, self.id(), part, theme, Kind::Root)?;
        Ok(())
    }
}

fn text_style(
    ctx: &mut BuildContext,
    id: gfx_ui::ids::ElementId,
    part: &CodePart,
    theme: &Theme,
    kind: Kind,
) -> gfx_ui::errors::Result<()> {
    let facts = part.facts();
    let tokens = theme.tokens.clone();
    let style = part
        .part
        .bindings
        .value([facts.dependency(), tokens.dependency()], move || {
            let facts = facts.get_val();
            let tokens = tokens.get_val();
            let color = match kind {
                Kind::Root | Kind::Title if !facts.destructive() => tokens.foreground,
                Kind::Root | Kind::Title | Kind::Header if facts.destructive() => {
                    tokens.destructive
                }
                _ => tokens.muted_foreground,
            };
            TextStyle {
                family: Some(FONT_FAMILY),
                font_size: Some(facts.font_size()),
                line_height: Some((if facts.small() { 16. } else { 20. }).into()),
                weight: (kind == Kind::Title).then_some(TextWeight::MEDIUM),
                color: Some(Brush::Solid(color)),
                ..Default::default()
            }
        });
    ctx.provide_default_text_style(id, style)?;
    Ok(())
}

fn row(
    ctx: &mut BuildContext,
    root: &mut DynChildren,
    part: &CodePart,
    theme: &Theme,
    kind: Kind,
) -> gfx_ui::errors::Result<()> {
    part.part.validate(ctx)?;
    let b = &part.part.bindings;
    b.clear();
    part.data(ctx, &State::new(part.attributes()))?;
    let f = part.facts();
    let style = theme.style.clone();
    let spacing = b.cell([f.dependency(), style.dependency()], move || {
        LengthPercentage::length(f.get_val().spacing(style.get_val()))
    });
    let f = part.facts();
    root.min_width(px(0.))
        .flex_shrink(0.)
        .gap(px(8.))
        .align_items(align_center())
        .flex_direction(&b.cell([f.dependency()], move || inline(f.get_val().root.direction)))
        .pad_left(&spacing)
        .pad_right(&spacing);
    if kind == Kind::Header {
        root.pad_top(&spacing);
    } else {
        root.pad_bottom(&spacing);
        // Footer content is caller-owned. Publish passive text in the footer's
        // own scope while keeping any authored semantic roles and actions.
        root.semantics_handle().set_name_from_descendant_text(true);
    }
    text_style(ctx, root.id(), part, theme, kind)
}

fn inline(direction: Direction) -> FlexDirection {
    if direction == Direction::Rtl {
        FlexDirection::RowReverse
    } else {
        FlexDirection::Row
    }
}

macro_rules! section {
    ($name:ident, $kind:ident) => {
        #[component(hierarchy:root,initialize:initialize,prepare:prepare)]
        pub struct $name {
            #[child]
            pub root: DynChildren,
            #[default(None)]
            part: Option<CodePart>,
        }
        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part = Some(CodePart::new(ctx, self.root.as_ref(), Kind::$kind)?);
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
                row(
                    ctx,
                    &mut self.root,
                    self.part.as_ref().unwrap(),
                    theme,
                    Kind::$kind,
                )
            }
        }
    };
}
section!(CodeBlockHeader, Header);
section!(CodeBlockFooter, Footer);

#[component(hierarchy:root {icon label},initialize:initialize,prepare:prepare)]
pub struct CodeBlockTitle {
    #[child]
    pub root: Rect,
    #[child]
    pub icon: Svg,
    #[child]
    pub label: Text,
    #[default(None)]
    part: Option<CodePart>,
}
impl CodeBlockTitle {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(CodePart::new(ctx, self.root.as_ref(), Kind::Title)?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        label: &State<String>,
        icon: Option<&str>,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.part.validate(ctx)?;
        let asset = icon
            .map(|source| SvgDocument::parse(source, theme.tokens.get_val().foreground))
            .transpose()?;
        let b = &part.part.bindings;
        b.clear();
        part.data(ctx, &State::new(part.attributes()))?;
        text_style(ctx, self.id(), part, theme, Kind::Title)?;
        self.root
            .semantic_role(SemanticRole::Label)
            .accessible_name(label);
        let f = part.facts();
        self.root
            .min_width(px(0.))
            .align_items(align_center())
            .gap(px(6.))
            .color(Color::TRANSPARENT)
            .flex_direction(&b.cell([f.dependency()], move || inline(f.get_val().root.direction)));
        self.label
            .inherit_text_style()
            .text(label)
            .min_width(px(0.));
        self.label.wrap(TextWrap::None);
        self.label.ellipsize(TextEllipsize::End(NonZeroUsize::MIN));
        let show = asset.is_some();
        if let Some(asset) = asset {
            self.icon.document(asset);
        }
        let f = part.facts();
        let style = theme.style.clone();
        let extent = b.cell([f.dependency(), style.dependency()], move || {
            Dimension::length(
                if style.get_val() == crate::style::Style::Nova || f.get_val().small() {
                    14.
                } else {
                    16.
                },
            )
        });
        self.icon
            .display(if show { Display::Flex } else { Display::None })
            .visible(show)
            .width(&extent)
            .height(&extent)
            .flex_shrink(0.);
        self.icon.set_pointer_events(PointerEvents::None);
        let f = part.facts();
        let tokens = theme.tokens.clone();
        self.icon
            .current_color(&b.cell([f.dependency(), tokens.dependency()], move || {
                let t = tokens.get_val();
                if f.get_val().destructive() {
                    t.destructive
                } else {
                    t.foreground
                }
            }));
        Ok(())
    }
}

#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct CodeBlockActions {
    #[child]
    #[opacity]
    pub root: DynChildren,
    #[default(None)]
    part: Option<CodePart>,
    #[default(StateCell::new(false))]
    prepared: StateCell<bool>,
}
impl CodeBlockActions {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(CodePart::new(ctx, self.root.as_ref(), Kind::Actions)?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)?;
        self.prepared.set_if_changed(true);
        Ok(())
    }
    pub fn button_style(&self, theme: &Theme) -> super::CodeBlockActionStyle {
        super::CodeBlockActionStyle::new(self.part.as_ref().unwrap().facts(), theme)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.part.validate(ctx)?;
        let b = &part.part.bindings;
        b.clear();
        part.data(ctx, &State::new(part.attributes()))?;
        let f = part.facts();
        let style = theme.style.clone();
        let inset = move |side: Option<Direction>| {
            let f = f.clone();
            let style = style.clone();
            b.cell([f.dependency(), style.dependency()], move || {
                let f = f.get_val();
                if f.floating && side.is_none_or(|side| f.root.direction == side) {
                    LengthPercentageAuto::length(f.spacing(style.get_val()) - 4.)
                } else {
                    LengthPercentageAuto::auto()
                }
            })
        };
        let margin = |left: bool| {
            let f = part.facts();
            b.cell([f.dependency()], move || {
                let f = f.get_val();
                if f.floating {
                    LengthPercentageAuto::length(0.)
                } else if left == (f.root.direction == Direction::Ltr) {
                    LengthPercentageAuto::auto()
                } else {
                    LengthPercentageAuto::length(-6.)
                }
            })
        };
        let f = part.facts();
        let direction = b.cell([f.dependency()], move || inline(f.get_val().root.direction));
        let f = part.facts();
        let position = b.cell([f.dependency()], move || {
            if f.get_val().floating {
                Position::Absolute
            } else {
                Position::Relative
            }
        });
        let f = part.facts();
        let vertical_margin = b.cell([f.dependency()], move || {
            LengthPercentageAuto::length(if f.get_val().floating { 0. } else { -4. })
        });
        self.root
            .position(&position)
            .flex_shrink(0.)
            .flex_direction(&direction)
            .align_items(align_center())
            .gap(px(4.))
            .inset_top(&inset(None))
            .inset_left(&inset(Some(Direction::Rtl)))
            .inset_right(&inset(Some(Direction::Ltr)))
            .margin_left(&margin(true))
            .margin_right(&margin(false))
            .margin_top(&vertical_margin)
            .margin_bottom(&vertical_margin);
        let f = part.facts();
        let target = b.cell([f.dependency()], move || {
            if f.get_val().actions_visible() {
                1.
            } else {
                0.
            }
        });
        let id = self.id();
        let prepared = self.prepared.clone();
        let motion_policy = theme.motion.clone();
        let policy = b.cell(
            [prepared.dependency(), motion_policy.dependency()],
            move || {
                if prepared.get_val() {
                    motion_policy.get_val()
                } else {
                    gfx_ui::motion::MotionPolicy::Instant
                }
            },
        );
        // A child queued during mount has no committed parent until preparation.
        // Apply its first selector result synchronously to avoid a flash of floating actions.
        let opacity = motion::bind(ctx, id, b, target.as_state(), policy.as_state());
        self.root.surface_mut().opacity(&opacity);
        Ok(())
    }
}
