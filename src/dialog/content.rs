use super::{DialogOverlay, DialogPortal};
use crate::{
    bindings::Bindings,
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    style::Style,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    ids::ElementId,
    layout::StyleExt,
    lib::{peniko::kurbo::Affine, taffy::LengthPercentageAuto},
    macros::component,
    prelude::*,
    props::{BorderRadius, RectShadow},
    semantics::SemanticRole,
    var::StateCell,
};
const CLOSE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m18 6-12 12M6 6l12 12"/></svg>"#;

#[derive(Clone, Copy)]
pub struct DialogContentProps<'a> {
    pub show_close_button: bool,
    pub show_close_button_source: Option<&'a StateCell<bool>>,
    pub labelled_by: Option<ElementId>,
    pub described_by: Option<ElementId>,
    /// Optional externally owned transition progress. New Root instances supply their timeline.
    pub progress: Option<&'a StateCell<f32>>,
    /// Logical viewport override for embedded/offscreen hosts; native windows track their size.
    pub viewport: Option<&'a StateCell<(f32, f32)>>,
}
impl Default for DialogContentProps<'_> {
    fn default() -> Self {
        Self {
            show_close_button: true,
            show_close_button_source: None,
            labelled_by: None,
            described_by: None,
            progress: None,
            viewport: None,
        }
    }
}

#[doc(hidden)]
#[component(hierarchy:root {overlay popup {body close}})]
pub struct DialogSurface<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: Rect,
    #[child]
    pub overlay: DialogOverlay,
    #[child]
    #[view_transform]
    #[opacity]
    pub popup: Rect,
    #[child]
    pub body: W,
    #[child]
    pub close: Button,
}

#[component(hierarchy:root,initialize:initialize)]
pub struct DialogContent<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: DialogPortal<DialogSurface<W>>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(StateCell::new((0.0,0.0)))]
    popup_size: StateCell<(f32, f32)>,
}
impl<W: Widget + StyleExt + 'static> DialogContent<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        let measured = self.popup_size.clone();
        let popup = self.popup_id();
        self.root.content.popup.on_layout_update(ctx, move |e| {
            measured.set_if_changed(e.size(popup)?);
            Ok(())
        });
        Ok(())
    }
    pub fn popup_id(&self) -> ElementId {
        self.root.content.popup.id()
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: DialogContentProps<'_>,
        close: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.bindings.clear();
        let progress = props
            .progress
            .cloned()
            .unwrap_or_else(|| StateCell::new(1.0));
        let viewport = props
            .viewport
            .cloned()
            .unwrap_or_else(|| self.root.viewport_source());
        self.root.configure_viewport(props.viewport);
        let surface = &mut self.root.content;
        ctx.set_scroll_parent(
            surface.root.id(),
            gfx_ui::scene::scroll::ScrollParent::WindowRoot,
        )?;
        surface
            .root
            .color(Color::TRANSPARENT)
            .width(pct(100.0))
            .height(pct(100.0))
            .align_items(align_center())
            .justify_content(justify_center());
        surface.overlay.configure(ctx, &progress)?;
        surface.close.configure(
            ctx,
            theme,
            ButtonProps {
                leading_icon: Some(CLOSE),
                accessible_name: Some("Close"),
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                ..Default::default()
            },
            close,
        )?;
        if let Some(visible) = props.show_close_button_source {
            surface.close.visible(visible);
        } else {
            surface.close.visible(props.show_close_button);
        }
        surface.close.position(absolute());
        let style = theme.style.clone();
        let offset = self.bindings.cell([style.dependency()], move || {
            LengthPercentageAuto::length(if style.get_val() == Style::Nova {
                8.0
            } else {
                16.0
            })
        });
        surface.close.inset_top(&offset).inset_right(&offset);
        let tokens = theme.tokens.clone();
        // The pinned globals define radius-xl proportionally. Adding 4px only happened to
        // match the default 10px token and broke imported/custom theme radii.
        let radius = self.bindings.cell([tokens.dependency()], move || {
            BorderRadius::all(tokens.get_val().radius * 1.4)
        });
        let tokens = theme.tokens.clone();
        surface
            .popup
            .semantic_role(SemanticRole::Dialog)
            .width(pct(100.0))
            .flex_direction(flex_column())
            .border_radius(&radius)
            .opacity(&progress)
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().popover)
            }));
        let tokens = theme.tokens.clone();
        surface.popup.shadow(
            RectShadow::new(0.0, 0.0, 0.0).outer().spread(1.0),
            self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(alpha(tokens.get_val().foreground, 0.1))
            }),
        );
        surface.popup.interaction_handle().set_focus_target(true);
        surface.popup.interaction_handle().set_tab_stop(false);
        if let Some(id) = props.labelled_by {
            surface.popup.semantic_labelled_by([id]);
        } else {
            surface.popup.semantic_labelled_by([]);
        }
        if let Some(id) = props.described_by {
            surface.popup.semantic_described_by([id]);
        } else {
            surface.popup.semantic_described_by([]);
        }
        let style = theme.style.clone();
        let padding = self.bindings.cell([style.dependency()], move || {
            gfx_ui::lib::taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                16.0
            } else {
                24.0
            })
        });
        surface.popup.pad(&padding);
        let style = theme.style.clone();
        let gap = self.bindings.cell([style.dependency()], move || {
            gfx_ui::lib::taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                16.0
            } else {
                24.0
            })
        });
        surface
            .body
            .width(pct(100.0))
            .flex_direction(flex_column())
            .gap(&gap);
        let style = theme.style.clone();
        let dimensions = viewport.clone();
        surface.popup.max_width(&self.bindings.cell(
            [viewport.dependency(), style.dependency()],
            move || {
                let w = dimensions.get_val().0;
                LengthPercentageAuto::length(if w < 640.0 {
                    (w - 32.0).max(0.0)
                } else if style.get_val() == Style::Nova {
                    384.0
                } else {
                    448.0
                })
            },
        ));
        let paint = progress.clone();
        let size = self.popup_size.clone();
        surface.popup.translate(&self.bindings.cell(
            [progress.dependency(), size.dependency()],
            move || {
                let scale = 0.95 + 0.05 * paint.get_val();
                let (w, h) = size.get_val();
                Affine::translate((f64::from(w) * 0.5, f64::from(h) * 0.5))
                    * Affine::scale(f64::from(scale))
                    * Affine::translate((-f64::from(w) * 0.5, -f64::from(h) * 0.5))
            },
        ));
        Ok(())
    }
}

impl DialogContent<DynChildren> {
    pub fn body(&self) -> gfx_ui::elements::DynChildrenHandle {
        self.root.content.body.handle()
    }
}
