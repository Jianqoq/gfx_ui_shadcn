//! The native width query for the installed CardHeader's named container.
use crate::scoped;
use gfx_ui::{
    build::{BuildContext, Widget},
    var::{DerivedCell, StateCell},
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct InlineSize(Option<u32>);

pub(super) struct HeaderContainer(scoped::Provider<InlineSize>);

impl HeaderContainer {
    pub(super) fn new(
        ctx: &mut BuildContext,
        root: &mut impl Widget,
    ) -> gfx_ui::errors::Result<Self> {
        let provider = scoped::Provider::new(ctx, root)?;
        let output = provider.value();
        let owner = root.id();
        root.on_layout_update(ctx, move |event| {
            let ctx = event.build_context()?;
            let node = ctx.tree.node(owner)?;
            let width = node
                .ancestors()
                .all(|ancestor| ancestor.is_visible())
                .then(|| node.layout().content_box_width().max(0.0).to_bits());
            output.set_if_changed(InlineSize(width));
            Ok(())
        });
        Ok(Self(provider))
    }

    pub(super) fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.0.prepare(ctx)
    }
}

/// The measured content-box width of the closest ancestor CardHeader.
pub struct CardHeaderInlineSize {
    reading: scoped::Reading<InlineSize>,
    width: DerivedCell<Option<f32>>,
}

impl CardHeaderInlineSize {
    /// The latest committed width in logical pixels. Before layout, or without a header,
    /// the value is `None`. Retain this reading while binding its source to a style.
    pub fn source(&self) -> &StateCell<Option<f32>> {
        self.width.as_state()
    }

    /// Refresh ancestor membership. Call during preparation of the widget that owns the reading.
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.reading.prepare(ctx)
    }
}

/// Read the named CardHeader container from a descendant widget's own layout scope.
pub fn use_card_header_inline_size(
    ctx: &mut BuildContext,
    owner: &impl Widget,
) -> gfx_ui::errors::Result<CardHeaderInlineSize> {
    let reading = scoped::Reading::<InlineSize>::new_source_ancestor(ctx, owner)?;
    let source = reading.value();
    let width = DerivedCell::computed_eq([source.dependency()], move || {
        source.get_val().0.map(f32::from_bits)
    });
    Ok(CardHeaderInlineSize { reading, width })
}

#[cfg(test)]
mod tests;
