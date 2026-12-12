mod shadows;
mod skin;
#[cfg(test)]
mod tests;
use super::{DialogOverlay, DialogPortal, movement::Movement};
use crate::{
    bindings::Bindings,
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    theme::Theme,
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    ids::ElementId,
    layout::StyleExt,
    macros::component,
    prelude::*,
    var::StateCell,
};
const CLOSE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m18 6-12 12M6 6l12 12"/></svg>"#;

/// Layout overrides for an application-owned centered dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DialogLayout {
    /// Maximum outer width in logical pixels, subject to a 16px gutter on each side.
    pub max_width: Option<f32>,
    /// Popup padding in logical pixels. Zero allows edge-to-edge body content.
    pub padding: Option<f32>,
}
impl DialogLayout {
    pub(super) fn validate(self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.max_width
                .is_none_or(|width| width.is_finite() && width > 0.0),
            "dialog maximum width must be finite and positive"
        );
        anyhow::ensure!(
            self.padding
                .is_none_or(|padding| padding.is_finite() && padding >= 0.0),
            "dialog padding must be finite and nonnegative"
        );
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub struct DialogContentProps<'a> {
    pub show_close_button: bool,
    pub show_close_button_source: Option<&'a StateCell<bool>>,
    pub labelled_by: Option<ElementId>,
    pub described_by: Option<ElementId>,
    /// Optional externally owned transition progress. New Root instances supply their timeline.
    pub progress: Option<&'a StateCell<f32>>,
    /// A distinct opacity timeline, used by Sheet's 150ms backdrop.
    pub overlay_progress: Option<&'a StateCell<f32>>,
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
            overlay_progress: None,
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

#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct DialogContent<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: DialogPortal<DialogSurface<W>>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(StateCell::new((0.0,0.0)))]
    popup_size: StateCell<(f32, f32)>,
    #[default(None)]
    structural: Option<crate::popup_parts::Part>,
    #[default(None)]
    close_source: Option<crate::data::Provider>,
}
impl<W: Widget + StyleExt + 'static> DialogContent<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.close_source = Some(crate::data::Provider::new(
            ctx,
            self.root.content.close.as_ref(),
        )?);
        self.structural = Some(crate::popup_parts::Part::new(
            ctx,
            self.root.content.popup.as_ref(),
            crate::popup_parts::Kind::Content,
        )?);
        let measured = self.popup_size.clone();
        let popup = self.popup_id();
        self.root.content.popup.on_layout_update(ctx, move |e| {
            measured.set_if_changed(e.size(popup)?);
            Ok(())
        });
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.structural.as_ref().unwrap().prepare(ctx)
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
        self.configure_presentation(
            ctx,
            theme,
            props,
            close,
            &StateCell::new(super::Presentation::Dialog),
            DialogLayout::default(),
        )
    }
    pub(crate) fn configure_presentation(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: DialogContentProps<'_>,
        close: ButtonEvents,
        presentation: &StateCell<super::Presentation>,
        layout: DialogLayout,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_placement(
            ctx,
            theme,
            props,
            close,
            presentation,
            Placement {
                layout,
                ..Default::default()
            },
        )
    }
    pub(super) fn configure_placement(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: DialogContentProps<'_>,
        close: ButtonEvents,
        presentation: &StateCell<super::Presentation>,
        placement: Placement<'_>,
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
        let structural = self.structural.as_ref().unwrap();
        structural.bindings.clear();
        crate::popup_parts::bind_content(structural, presentation, &viewport);
        let surface = &mut self.root.content;
        ctx.set_scroll_parent(
            surface.root.id(),
            gfx_ui::scene::scroll::ScrollParent::WindowRoot,
        )?;
        surface
            .root
            .color(Color::TRANSPARENT)
            .width(pct(100.0))
            .height(pct(100.0));
        surface
            .overlay
            .configure(ctx, props.overlay_progress.unwrap_or(&progress))?;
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
        // The built-in X is itself a Close on Dialog and Sheet. Alert Dialog and
        // Drawer only render explicitly authored actions, never this fallback.
        let recipe = presentation.get_val();
        let mut attributes = crate::data::Attributes::default();
        if recipe.is_sheet() {
            attributes = attributes.with("slot", super::ActionFamily::Sheet.close_slot());
        } else if matches!(
            recipe,
            super::Presentation::Dialog | super::Presentation::Command
        ) {
            attributes = attributes.with("slot", super::ActionFamily::Dialog.close_slot());
        }
        self.close_source
            .as_ref()
            .unwrap()
            .bind(ctx, &gfx_ui::var::State::new(attributes))?;
        if let Some(visible) = props.show_close_button_source {
            surface.close.visible(visible);
        } else {
            surface.close.visible(props.show_close_button);
        }
        surface.popup.interaction_handle().set_focus_target(true);
        surface.popup.interaction_handle().set_tab_stop(false);
        surface
            .popup
            .semantic_labelled_by(props.labelled_by.into_iter().collect::<Vec<_>>());
        surface
            .popup
            .semantic_described_by(props.described_by.into_iter().collect::<Vec<_>>());
        skin::configure(
            surface,
            ctx,
            theme,
            &self.bindings,
            skin::Sources {
                viewport: &viewport,
                size: &self.popup_size,
                progress: &progress,
                presentation,
                layout: placement.layout,
                movement: placement.movement,
                sheet_translation: placement.sheet_translation,
            },
        )?;
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Placement<'a> {
    pub layout: DialogLayout,
    pub movement: Option<&'a Movement>,
    pub sheet_translation: Option<&'a StateCell<(f32, f32)>>,
}

impl DialogContent<DynChildren> {
    pub fn body(&self) -> gfx_ui::elements::DynChildrenHandle {
        self.root.content.body.handle()
    }
}
