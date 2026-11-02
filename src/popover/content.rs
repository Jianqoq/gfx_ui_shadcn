//! Popover's actual native panel uses the shared source-derived anchored surface.
pub(crate) use crate::anchored_panel::ContentConfiguration;
pub use crate::anchored_view::AnchoredContentProps as PopoverContentProps;
pub type PopoverContent<W = gfx_ui::elements::DynChildren> =
    crate::anchored_panel::AnchoredPanel<W, crate::anchored_panel::PopoverRecipe>;
