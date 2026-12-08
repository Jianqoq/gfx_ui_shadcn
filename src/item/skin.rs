use super::{
    ItemEvents, ItemMediaVariant, ItemProps, ItemRender, ItemSize, ItemVariant,
    context::{Kind, Part},
};
use crate::{
    style::Style,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    lib::{peniko::kurbo::Affine, taffy},
    motion::MotionPolicy,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::SemanticRole,
    text::{TextAlign, TextEllipsize, TextLineHeight, TextStyle, TextWeight, TextWrap},
    var::StateCell,
};
use std::{num::NonZeroUsize, time::Duration};

fn pxlen(v: f32) -> taffy::LengthPercentage {
    taffy::LengthPercentage::length(v)
}
pub(super) fn plain(
    ctx: &mut BuildContext,
    root: &mut DynChildren,
    part: &Part,
    theme: &Theme,
) -> gfx_ui::errors::Result<()> {
    let b = &part.bindings;
    let facts = part.facts();
    root.display(flex());
    match part.kind() {
        Kind::Group => {
            root.width(pct(100.))
                .flex_direction(flex_column())
                .semantic_role(SemanticRole::List);
            root.gap(&b.cell([facts.dependency()], move || {
                let f = facts.get_val();
                pxlen(if f.xs {
                    8.
                } else if f.small {
                    10.
                } else {
                    16.
                })
            }));
        }
        Kind::Content => {
            root.flex_direction(flex_column());
            let f = facts.clone();
            root.flex_grow(&b.cell(
                [f.dependency()],
                move || if f.get_val().adjacent { 0. } else { 1. },
            ));
            let f = facts.clone();
            root.flex_shrink(&b.cell(
                [f.dependency()],
                move || if f.get_val().adjacent { 0. } else { 1. },
            ));
            let f = facts.clone();
            root.flex_basis(&b.cell([f.dependency()], move || {
                if f.get_val().adjacent {
                    taffy::Dimension::auto()
                } else {
                    taffy::Dimension::percent(0.)
                }
            }));
            root.gap(&b.cell([facts.dependency()], move || {
                pxlen(if facts.get_val().xs { 0. } else { 4. })
            }));
        }
        Kind::Title => {
            root.width(taffy::Dimension::fit_content())
                .overflow_x(taffy::Overflow::Hidden)
                .overflow_y(taffy::Overflow::Hidden)
                .clip_children(true)
                .align_items(align_center())
                .gap(px(8.));
            // Official line-clamp-1 is overridden by display:flex. A long title still wraps.
            // Keep unitless leading: authored font sizes must resolve it at the consuming text.
            ctx.provide_default_text_style(
                root.id(),
                TextStyle {
                    font_size: Some(14.),
                    line_height: Some(TextLineHeight::Multiple(1.375)),
                    weight: Some(TextWeight::MEDIUM),
                    wrap: Some(TextWrap::Word),
                    ..Default::default()
                },
            )?;
        }
        Kind::Description => {
            root.semantic_role(SemanticRole::Paragraph);
            root.display(taffy::Display::Block)
                .overflow_x(taffy::Overflow::Hidden)
                .overflow_y(taffy::Overflow::Hidden)
                .clip_children(true);
            // The shaped two-line budget determines height. Mixed span metrics can make
            // two lines taller than 42px; a fixed cap silently clips their actual glyphs.
            let t = theme.tokens.clone();
            ctx.provide_default_text_style(
                root.id(),
                b.value([facts.dependency(), t.dependency()], move || {
                    let size = if facts.get_val().xs { 12. } else { 14. };
                    TextStyle {
                        font_size: Some(size),
                        line_height: Some(TextLineHeight::Multiple(1.5)),
                        weight: Some(TextWeight::NORMAL),
                        align: Some(TextAlign::Left),
                        wrap: Some(TextWrap::Word),
                        // One budget owns all visual lines; keep full source for focus and copy.
                        ellipsize: Some(TextEllipsize::LineClamp(NonZeroUsize::new(2).unwrap())),
                        color: Some(Brush::Solid(t.get_val().muted_foreground)),
                        ..Default::default()
                    }
                }),
            )?;
        }
        Kind::Actions => {
            root.align_items(align_center()).gap(px(8.));
        }
        Kind::Header | Kind::Footer => {
            root.flex_basis(pct(100.))
                .align_items(align_center())
                .justify_content(justify_space_between())
                .gap(px(8.));
        }
        _ => unreachable!("plain Item parts only"),
    }
    Ok(())
}
pub(super) fn media(
    root: &mut DynChildren,
    part: &Part,
    theme: &Theme,
    variant: StateCell<ItemMediaVariant>,
) {
    let b = &part.bindings;
    let f = part.facts();
    root.display(flex())
        .flex_shrink(0.)
        .align_items(align_center())
        .justify_content(justify_center())
        .gap(px(8.));
    let facts = f.clone();
    root.align_self(&b.cell([facts.dependency()], move || {
        facts.get_val().description.then_some(align_start())
    }));
    let facts = f.clone();
    root.surface_mut()
        .translate(&b.cell([facts.dependency()], move || {
            Affine::translate((0., if facts.get_val().description { 2. } else { 0. }))
        }));
    let v = variant.clone();
    let facts = f.clone();
    let size = b.cell([v.dependency(), facts.dependency()], move || {
        let f = facts.get_val();
        if v.get_val() == ItemMediaVariant::Image {
            taffy::Dimension::length(if f.xs {
                24.
            } else if f.small {
                32.
            } else {
                40.
            })
        } else {
            taffy::Dimension::auto()
        }
    });
    root.width(&size).height(&size);
    let v = variant.clone();
    let overflow = b.cell([v.dependency()], move || {
        if v.get_val() == ItemMediaVariant::Image {
            taffy::Overflow::Hidden
        } else {
            taffy::Overflow::Visible
        }
    });
    root.overflow_x(&overflow).overflow_y(&overflow);
    root.clip_children(variant.get_val() == ItemMediaVariant::Image);
    let t = theme.tokens.clone();
    root.surface_mut()
        .border_radius(&b.cell([variant.dependency(), t.dependency()], move || {
            BorderRadius::all(if variant.get_val() == ItemMediaVariant::Image {
                t.get_val().radius * 0.6
            } else {
                0.
            })
        }));
}
pub(super) fn item(
    ctx: &mut BuildContext,
    item: &mut super::Item,
    theme: &Theme,
    size: StateCell<ItemSize>,
    variant: StateCell<ItemVariant>,
    props: ItemProps<'_>,
    events: ItemEvents,
) -> gfx_ui::errors::Result<()> {
    let root = item.root.as_mut();
    let part = item.part.as_ref().unwrap();
    let control = &item.control;
    let b = &part.bindings;
    let anchor = matches!(props.render, ItemRender::Anchor { .. });
    let href = match props.render {
        ItemRender::Anchor { href } => href,
        _ => None,
    };
    {
        let mut writer = ctx.replace_widget_event_bindings(root, &mut item.event_bindings)?;
        control.install_with_keys(
            root,
            &mut writer,
            b,
            &StateCell::new(false),
            gfx_ui::interaction::ActivationKeys::Enter,
        );
        if let (Some(href), Some(handler)) = (href, events.on_navigate) {
            let href = href.to_owned();
            writer.set_activation_default(move |event| handler(&href, event));
        }
    }
    root.interaction_handle()
        .set_activation_target(href.is_some());
    root.interaction_handle()
        .set_focus_target(href.is_some() || props.tab_stop == Some(true));
    root.interaction_handle()
        .set_tab_stop(props.tab_stop.unwrap_or(href.is_some()));
    root.semantic_role(if href.is_some() {
        SemanticRole::Link
    } else {
        SemanticRole::Generic
    });
    let semantics = root.semantics_handle();
    // The source anchor is named by its rendered children unless the author supplies a label.
    // An empty explicit name left the visible Item title out of the Windows accessibility tree.
    semantics.set_name_from_descendant_text(href.is_some());
    if let Some(name) = props.accessible_name.filter(|name| !name.trim().is_empty()) {
        semantics.set_name(name);
    } else {
        semantics.clear_name();
    }
    if let Some(href) = href {
        root.semantic_url(href);
        root.cursor_icon(gfx_ui::input::CursorIcon::Pointer);
    } else {
        root.semantics_handle().clear_url();
        root.clear_cursor_icon();
    }
    root.width(pct(100.))
        .display(flex())
        .flex_wrap(taffy::FlexWrap::Wrap)
        .align_items(align_center());
    let style = theme.style.clone();
    let s = size.clone();
    let gap = b.cell([s.dependency(), style.dependency()], move || {
        pxlen(match s.get_val() {
            ItemSize::Xs => 8.,
            ItemSize::Sm => 10.,
            ItemSize::Default => {
                if style.get_val() == Style::Nova {
                    10.
                } else {
                    14.
                }
            }
        })
    });
    root.gap(&gap);
    for horizontal in [true, false] {
        let s = size.clone();
        let style = theme.style.clone();
        let facts = part.facts();
        let padding = b.cell(
            [s.dependency(), style.dependency(), facts.dependency()],
            move || {
                let v = if s.get_val() == ItemSize::Xs && facts.get_val().dropdown {
                    0.
                } else {
                    match s.get_val() {
                        ItemSize::Xs => {
                            if horizontal {
                                10.
                            } else {
                                8.
                            }
                        }
                        ItemSize::Sm => {
                            if horizontal {
                                12.
                            } else {
                                10.
                            }
                        }
                        ItemSize::Default => {
                            if style.get_val() == Style::Nova {
                                if horizontal { 12. } else { 10. }
                            } else if horizontal {
                                16.
                            } else {
                                14.
                            }
                        }
                    }
                };
                pxlen(v)
            },
        );
        if horizontal {
            root.pad_left(&padding).pad_right(&padding);
        } else {
            root.pad_top(&padding).pad_bottom(&padding);
        }
    }
    let t = theme.tokens.clone();
    let style = theme.style.clone();
    root.surface_mut()
        .border_widths(BorderWidths::all(1.))
        .border_radius(&b.cell([t.dependency(), style.dependency()], move || {
            BorderRadius::all(
                t.get_val().radius
                    * if style.get_val() == Style::Nova {
                        1.
                    } else {
                        0.8
                    },
            )
        }));
    let t = theme.tokens.clone();
    let state = control.state.clone();
    let v = variant.clone();
    let fill = b.cell(
        [t.dependency(), state.dependency(), v.dependency()],
        move || {
            let t = t.get_val();
            if anchor && state.get_val().hovered {
                t.muted
            } else if v.get_val() == ItemVariant::Muted {
                alpha(t.muted, 0.5)
            } else {
                Color::TRANSPARENT
            }
        },
    );
    let t = theme.tokens.clone();
    let state = control.state.clone();
    let border = b.cell(
        [t.dependency(), state.dependency(), variant.dependency()],
        move || {
            let t = t.get_val();
            if state.get_val().focused {
                t.ring
            } else if variant.get_val() == ItemVariant::Outline {
                t.border
            } else {
                Color::TRANSPARENT
            }
        },
    );
    let t = theme.tokens.clone();
    let state = control.state.clone();
    let ring = b.value([t.dependency(), state.dependency()], move || {
        Brush::Solid(if state.get_val().focused {
            alpha(t.get_val().ring, 0.5)
        } else {
            Color::TRANSPARENT
        })
    });
    let transition = theme.motion.clone();
    let transition = b.cell([transition.dependency()], move || {
        match transition.get_val() {
            MotionPolicy::Instant => MotionPolicy::Instant,
            _ => MotionPolicy::Animated(Duration::from_millis(100)),
        }
    });
    // The CSS color properties retarget independently. The outside ring is a box shadow
    // and applies immediately, even while the background and borders are between colors.
    let paint = item.paint.as_ref().unwrap();
    paint.fill.bind(b, fill.as_state(), transition.as_state());
    paint
        .border
        .bind(b, border.as_state(), transition.as_state());
    let fill = paint.fill.output.clone();
    let border = paint.border.output.clone();
    root.surface_mut()
        .color(b.value([fill.dependency()], move || Brush::Solid(fill.get_val())))
        .border_color(b.value([border.dependency()], move || {
            Brush::Solid(border.get_val())
        }))
        .ring(3., ring);
    ctx.provide_default_text_style(
        root.id(),
        TextStyle {
            font_size: Some(14.),
            line_height: Some(20.0.into()),
            ..Default::default()
        },
    )?;
    Ok(())
}
