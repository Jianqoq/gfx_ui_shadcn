//! Layout and paint recipes for the same Base popup host; no behavior or extra layout root.
use super::DialogSurface;
use crate::{
    bindings::Bindings,
    dialog::Presentation,
    style::Style,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{Dimension, LengthPercentage, LengthPercentageAuto},
    },
    prelude::*,
    props::{BorderRadius, RectShadow},
    semantics::SemanticRole,
    text::TextStyle,
    var::StateCell,
};
pub(super) struct Sources<'a> {
    pub viewport: &'a StateCell<(f32, f32)>,
    pub size: &'a StateCell<(f32, f32)>,
    pub progress: &'a StateCell<f32>,
    pub presentation: &'a StateCell<Presentation>,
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
            Presentation::Dialog => align_center(),
            Presentation::Right => align_end(),
            _ => align_start(),
        }));
    let p = presentation.clone();
    surface
        .root
        .justify_content(&scope.cell([p.dependency()], move || match p.get_val() {
            Presentation::Dialog => justify_center(),
            Presentation::Bottom => gfx_ui::lib::taffy::JustifyContent::FLEX_END,
            _ => gfx_ui::lib::taffy::JustifyContent::FLEX_START,
        }));
    surface.root.flex_direction(flex_column());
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
    let tokens = theme.tokens.clone();
    surface
        .popup
        .semantic_role(SemanticRole::Dialog)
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
            if p == Presentation::Dialog {
                LengthPercentageAuto::length(if w < 640.0 {
                    (w - 32.0).max(0.0)
                } else if style.get_val() == Style::Nova {
                    384.0
                } else {
                    448.0
                })
            } else if p.vertical() && w >= 640.0 {
                LengthPercentageAuto::length(384.0)
            } else {
                LengthPercentageAuto::auto()
            }
        },
    ));
    let (p, style) = (presentation.clone(), theme.style.clone());
    surface
        .popup
        .pad(&scope.cell([p.dependency(), style.dependency()], move || {
            LengthPercentage::length(if p.get_val().is_sheet() {
                0.0
            } else if style.get_val() == Style::Nova {
                16.0
            } else {
                24.0
            })
        }));
    let (p, style) = (presentation.clone(), theme.style.clone());
    surface
        .body
        .width(pct(100.0))
        .flex_direction(flex_column())
        .gap(&scope.cell([p.dependency(), style.dependency()], move || {
            LengthPercentage::length(
                if p.get_val().is_sheet() || style.get_val() == Style::Nova {
                    16.0
                } else {
                    24.0
                },
            )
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
    let p = presentation.clone();
    surface.popup.shadow(
        &scope.cell([p.dependency()], move || {
            if p.get_val().is_sheet() {
                RectShadow::new(0.0, 10.0, 7.5).outer().spread(-3.0)
            } else {
                RectShadow::new(0.0, 0.0, 0.0).outer().spread(1.0)
            }
        }),
        {
            let (p, t) = (presentation.clone(), theme.tokens.clone());
            scope.value([p.dependency(), t.dependency()], move || {
                Brush::Solid(if p.get_val().is_sheet() {
                    Color::rgba(0, 0, 0, 0.1)
                } else {
                    alpha(t.get_val().foreground, 0.1)
                })
            })
        },
    );
    let (paint, size, p) = (progress.clone(), size.clone(), presentation.clone());
    surface.popup.translate(&scope.cell(
        [paint.dependency(), size.dependency(), p.dependency()],
        move || {
            let remaining = f64::from(1.0 - paint.get_val());
            match p.get_val() {
                Presentation::Top => Affine::translate((0.0, -40.0 * remaining)),
                Presentation::Bottom => Affine::translate((0.0, 40.0 * remaining)),
                Presentation::Left => Affine::translate((-40.0 * remaining, 0.0)),
                Presentation::Right => Affine::translate((40.0 * remaining, 0.0)),
                Presentation::Dialog => {
                    let scale = 0.95 + 0.05 * paint.get_val();
                    let (w, h) = size.get_val();
                    Affine::translate((f64::from(w) * 0.5, f64::from(h) * 0.5))
                        * Affine::scale(f64::from(scale))
                        * Affine::translate((-f64::from(w) * 0.5, -f64::from(h) * 0.5))
                }
            }
        },
    ));
    let tokens = theme.tokens.clone();
    ctx.provide_text_style(
        surface.popup.id(),
        scope.value([tokens.dependency()], move || TextStyle {
            family: Some(crate::theme::FONT_FAMILY),
            font_size: Some(14.0),
            line_height: Some(20.0),
            color: Some(Brush::Solid(tokens.get_val().popover_foreground)),
            ..Default::default()
        }),
    )?;
    Ok(())
}
