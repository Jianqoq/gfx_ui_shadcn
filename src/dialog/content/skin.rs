//! Layout and paint recipes for the same Base popup host; no behavior or extra layout root.
use super::{DialogLayout, DialogSurface, Movement};
use crate::{bindings::Bindings, dialog::Presentation, style::Style, theme::Theme};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{Dimension, LengthPercentage, LengthPercentageAuto},
    },
    prelude::*,
    props::BorderRadius,
    semantics::SemanticRole,
    text::TextStyle,
    var::StateCell,
};
pub(super) struct Sources<'a> {
    pub viewport: &'a StateCell<(f32, f32)>,
    pub size: &'a StateCell<(f32, f32)>,
    pub progress: &'a StateCell<f32>,
    pub presentation: &'a StateCell<Presentation>,
    pub layout: DialogLayout,
    pub movement: Option<&'a Movement>,
}
pub(super) fn configure<W: Widget + StyleExt + 'static>(
    surface: &mut DialogSurface<W>,
    ctx: &mut BuildContext,
    theme: &Theme,
    scope: &Bindings,
    sources: Sources<'_>,
) -> gfx_ui::errors::Result<()> {
    let Sources {
        viewport,
        size,
        progress,
        presentation,
        layout,
        movement,
    } = sources;
    surface.close.position(absolute());
    let (style, p) = (theme.style.clone(), presentation.clone());
    let offset = scope.cell([style.dependency(), p.dependency()], move || {
        LengthPercentageAuto::length(if p.get_val().is_sheet() {
            if style.get_val() == Style::Nova {
                12.0
            } else {
                16.0
            }
        } else if style.get_val() == Style::Nova {
            8.0
        } else {
            16.0
        })
    });
    surface.close.inset_top(&offset).inset_right(&offset);
    let p = presentation.clone();
    surface
        .root
        .align_items(&scope.cell([p.dependency()], move || match p.get_val() {
            Presentation::Dialog | Presentation::Command | Presentation::Alert { .. } => {
                align_center()
            }
            Presentation::Right => align_end(),
            _ => align_start(),
        }));
    let p = presentation.clone();
    surface
        .root
        .justify_content(&scope.cell([p.dependency()], move || match p.get_val() {
            Presentation::Dialog | Presentation::Alert { .. } => justify_center(),
            Presentation::Bottom => gfx_ui::lib::taffy::JustifyContent::FLEX_END,
            _ => gfx_ui::lib::taffy::JustifyContent::FLEX_START,
        }));
    surface.root.flex_direction(flex_column());
    let (p, v) = (presentation.clone(), viewport.clone());
    surface
        .popup
        .margin_top(&scope.cell([p.dependency(), v.dependency()], move || {
            LengthPercentageAuto::length(if p.get_val() == Presentation::Command {
                v.get_val().1 / 3.
            } else {
                0.
            })
        }));
    surface
        .popup
        .clip_children(presentation.get_val() == Presentation::Command);
    let (tokens, p) = (theme.tokens.clone(), presentation.clone());
    surface
        .popup
        .border_radius(&scope.cell([tokens.dependency(), p.dependency()], move || {
            BorderRadius::all(if p.get_val().is_sheet() {
                0.0
            } else {
                tokens.get_val().radius * 1.4
            })
        }));
    let semantics = surface.popup.semantics_handle();
    scope.watch(presentation, move |p| {
        semantics.set_role(if p.is_alert() {
            SemanticRole::AlertDialog
        } else {
            SemanticRole::Dialog
        })
    });
    let tokens = theme.tokens.clone();
    surface
        .popup
        .flex_direction(flex_column())
        .opacity(progress)
        .color(scope.value([tokens.dependency()], move || {
            Brush::Solid(tokens.get_val().popover)
        }));
    let (p, v) = (presentation.clone(), viewport.clone());
    surface
        .popup
        .width(&scope.cell([p.dependency(), v.dependency()], move || {
            Dimension::length(v.get_val().0 * if p.get_val().vertical() { 0.75 } else { 1.0 })
        }));
    let p = presentation.clone();
    surface.popup.height(&scope.cell([p.dependency()], move || {
        if p.get_val().vertical() {
            Dimension::percent(1.0)
        } else {
            Dimension::auto()
        }
    }));
    let (p, style, v) = (presentation.clone(), theme.style.clone(), viewport.clone());
    surface.popup.max_width(&scope.cell(
        [p.dependency(), style.dependency(), v.dependency()],
        move || {
            let w = v.get_val().0;
            let p = p.get_val();
            if let Presentation::Alert { small } = p {
                LengthPercentageAuto::length(if small || w < 640.0 {
                    320.0
                } else if style.get_val() == Style::Nova {
                    384.0
                } else {
                    512.0
                })
            } else if matches!(p, Presentation::Dialog | Presentation::Command) {
                LengthPercentageAuto::length(dialog_width(
                    w,
                    style.get_val(),
                    layout.max_width.filter(|_| p == Presentation::Dialog),
                ))
            } else if p.vertical() && w >= 640.0 {
                LengthPercentageAuto::length(384.0)
            } else {
                LengthPercentageAuto::auto()
            }
        },
    ));
    let (p, style) = (presentation.clone(), theme.style.clone());
    let padding = scope.cell([p.dependency(), style.dependency()], move || {
        LengthPercentage::length(popup_padding(p.get_val(), style.get_val(), layout))
    });
    if layout == DialogLayout::default() {
        surface.popup.pad(&padding);
    } else {
        let (p, style, v) = (presentation.clone(), theme.style.clone(), viewport.clone());
        let horizontal = scope.cell(
            [p.dependency(), style.dependency(), v.dependency()],
            move || {
                let p = p.get_val();
                let style = style.get_val();
                let padding = popup_padding(p, style, layout);
                // Taffy includes padding in the minimum box. Keep the viewport gutter when the
                // entire available width is narrower than the requested horizontal padding.
                LengthPercentage::length(if p == Presentation::Dialog {
                    padding.min(dialog_width(v.get_val().0, style, layout.max_width) * 0.5)
                } else {
                    padding
                })
            },
        );
        surface.popup.pad_2sides(&padding, &horizontal);
    }
    let p = presentation.clone();
    surface.body.display(&scope.cell([p.dependency()], move || {
        if p.get_val().is_alert() {
            gfx_ui::lib::taffy::Display::Grid
        } else {
            gfx_ui::lib::taffy::Display::Flex
        }
    }));
    let (p, style) = (presentation.clone(), theme.style.clone());
    surface
        .body
        .width(pct(100.0))
        .flex_direction(flex_column())
        .gap(&scope.cell([p.dependency(), style.dependency()], move || {
            LengthPercentage::length(if p.get_val() == Presentation::Command {
                0.0
            } else if p.get_val().is_sheet() || style.get_val() == Style::Nova {
                16.0
            } else {
                24.0
            })
        }));
    let p = presentation.clone();
    surface
        .body
        .flex_grow(&scope.cell([p.dependency()], move || {
            if p.get_val().vertical() { 1.0 } else { 0.0 }
        }));
    // Sheet's Footer margin-top:auto needs the real remaining popup height. The body is one
    // retained composition host, so its own child gaps reproduce the source direct-child gaps.
    surface.body.min_height(px(0.0));
    let p = presentation.clone();
    surface
        .popup
        .border_widths(&scope.cell([p.dependency()], move || {
            let p = p.get_val();
            gfx_ui::props::BorderWidths {
                top: if p == Presentation::Bottom { 1.0 } else { 0.0 },
                right: if p == Presentation::Left { 1.0 } else { 0.0 },
                bottom: if p == Presentation::Top { 1.0 } else { 0.0 },
                left: if p == Presentation::Right { 1.0 } else { 0.0 },
            }
        }));
    let t = theme.tokens.clone();
    surface
        .popup
        .border_color(scope.value([t.dependency()], move || Brush::Solid(t.get_val().border)));
    let (p, t) = (presentation.clone(), theme.tokens.clone());
    // Shadow recipes depend on palette/side, not animation progress or viewport. Their list
    // is retained; opening, dragging and fading never allocate shadow data each frame.
    surface
        .popup
        .shadows(scope.value([p.dependency(), t.dependency()], move || {
            super::shadows::layers(p.get_val(), &t.get_val())
        }));
    // Fit resting UI ink, but preserve continuous fractional motion throughout the transition.
    let paint = progress.clone();
    surface
        .popup
        .pixel_snap_scope(&scope.cell([paint.dependency()], move || paint.get_val() == 1.0));
    let (paint, size, p) = (progress.clone(), size.clone(), presentation.clone());
    let movement_dependencies = movement.map(|movement| {
        let [remembered, preview] = movement.dependencies();
        [viewport.dependency(), remembered, preview]
    });
    let movement = movement.cloned();
    let viewport = viewport.clone();
    surface.popup.translate(
        &scope.cell(
            [paint.dependency(), size.dependency(), p.dependency()]
                .into_iter()
                .chain(movement_dependencies.into_iter().flatten()),
            move || {
                let remaining = f64::from(1.0 - paint.get_val());
                let presentation = p.get_val();
                let transform = match presentation {
                    Presentation::Top => Affine::translate((0.0, -40.0 * remaining)),
                    Presentation::Bottom => Affine::translate((0.0, 40.0 * remaining)),
                    Presentation::Left => Affine::translate((-40.0 * remaining, 0.0)),
                    Presentation::Right => Affine::translate((40.0 * remaining, 0.0)),
                    Presentation::Dialog
                    | Presentation::Command
                    | Presentation::Alert { .. }
                    | Presentation::Tooltip
                    | Presentation::Drawer { .. } => {
                        let scale = 0.95 + 0.05 * paint.get_val();
                        let (w, h) = size.get_val();
                        Affine::translate((f64::from(w) * 0.5, f64::from(h) * 0.5))
                            * Affine::scale(f64::from(scale))
                            * Affine::translate((-f64::from(w) * 0.5, -f64::from(h) * 0.5))
                    }
                };
                if presentation == Presentation::Dialog
                    && let Some(movement) = &movement
                {
                    Affine::translate(movement.offset(viewport.get_val(), size.get_val()))
                        * transform
                } else {
                    transform
                }
            },
        ),
    );
    let tokens = theme.tokens.clone();
    ctx.provide_default_text_style(
        surface.popup.id(),
        scope.value([tokens.dependency()], move || TextStyle {
            family: Some(crate::theme::FONT_FAMILY),
            font_size: Some(14.0),
            line_height: Some(20.0.into()),
            color: Some(Brush::Solid(tokens.get_val().popover_foreground)),
            ..Default::default()
        }),
    )?;
    Ok(())
}

fn dialog_width(viewport_width: f32, style: Style, limit: Option<f32>) -> f32 {
    let available = (viewport_width - 32.0).max(0.0);
    if let Some(limit) = limit {
        available.min(limit)
    } else if viewport_width < 640.0 {
        available
    } else if style == Style::Nova {
        384.0
    } else {
        448.0
    }
}

fn popup_padding(presentation: Presentation, style: Style, layout: DialogLayout) -> f32 {
    if presentation.is_sheet() || presentation == Presentation::Command {
        0.0
    } else if let Some(padding) = layout
        .padding
        .filter(|_| presentation == Presentation::Dialog)
    {
        padding
    } else if style == Style::Nova {
        16.0
    } else {
        24.0
    }
}
