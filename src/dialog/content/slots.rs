//! All three recipes use DialogSurface. Publish attributes on the actual panel and
//! backdrop, not the transparent viewport or the logical portal attachment.
use super::{DialogPortal, DialogSurface};
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider},
    dialog::{ActionFamily, Presentation},
};
use gfx_ui::{
    build::{BuildContext, Widget},
    layout::StyleExt,
    var::{State, StateCell},
};

pub(super) struct Slots {
    content: Provider,
    close: Provider,
}
impl Slots {
    pub(super) fn new<W: Widget + StyleExt + 'static>(
        ctx: &mut BuildContext,
        surface: &DialogSurface<W>,
    ) -> anyhow::Result<Self> {
        Ok(Self {
            content: Provider::new(ctx, surface.popup.as_ref())?,
            close: Provider::new(ctx, surface.close.as_ref())?,
        })
    }

    pub(super) fn bind<W: Widget + StyleExt + 'static>(
        &self,
        ctx: &BuildContext,
        portal: &DialogPortal<DialogSurface<W>>,
        bindings: &Bindings,
        presentation: &StateCell<Presentation>,
    ) -> anyhow::Result<()> {
        let recipe = presentation.get_val();
        let (portal_slot, overlay_slot, close) = if recipe.is_sheet() {
            ("sheet-portal", "sheet-overlay", Some(ActionFamily::Sheet))
        } else if recipe.is_alert() {
            ("alert-dialog-portal", "alert-dialog-overlay", None)
        } else {
            (
                "dialog-portal",
                "dialog-overlay",
                Some(ActionFamily::Dialog),
            )
        };
        portal.slot.as_ref().unwrap().bind_slot(ctx, portal_slot)?;
        portal.content.overlay.set_slot(ctx, overlay_slot)?;
        // Alert Dialog only has authored actions. Its internal hidden X is never Cancel.
        let attrs = close.map_or_else(Attributes::default, |family| {
            Attributes::default().with("slot", family.close_slot())
        });
        self.close.bind(ctx, &State::new(attrs))?;
        let p = presentation.clone();
        let content = bindings.value([p.dependency()], move || content_attributes(p.get_val()));
        self.content.bind(ctx, content.as_state())
    }
}

fn content_attributes(presentation: Presentation) -> Attributes {
    let attrs = Attributes::default();
    let side = match presentation {
        Presentation::Alert { small } => {
            return attrs
                .with("slot", "alert-dialog-content")
                .with("size", if small { "sm" } else { "default" });
        }
        Presentation::Left => "left",
        Presentation::Right => "right",
        Presentation::Top => "top",
        Presentation::Bottom => "bottom",
        _ => return attrs.with("slot", "dialog-content"),
    };
    attrs.with("slot", "sheet-content").with("side", side)
}
