//! The source Collection and render-function Value are fragments, without native layout wrappers.
use super::{ComboboxContext, ComboboxValue};
pub use crate::retained_collection::CollectionItem as ComboboxCollectionItem;
use crate::retained_collection::RetainedCollection;
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::DynChildren,
    layout::StyleExt,
    var::State,
};
use std::rc::Rc;
/// Retain this owner while its rendered fragment is mounted. Dropping it removes only its rows.
/// Rows occupy the leading dynamic range of the supplied host; other children may follow them.
pub struct ComboboxCollection<T: Clone + PartialEq + 'static = String> {
    _content: RetainedCollection<T>,
}
impl<T: Clone + PartialEq + 'static> ComboboxCollection<T> {
    pub fn mount<W: Widget + StyleExt + WidgetTraceNode + 'static>(
        ctx: &mut BuildContext,
        host: &mut DynChildren,
        context: &ComboboxContext<T>,
        render: impl Fn(
            &mut Box<W>,
            &mut BuildContext,
            ComboboxCollectionItem<T>,
        ) -> gfx_ui::errors::Result<()>
        + 'static,
    ) -> gfx_ui::errors::Result<Self> {
        let model = context.model()?;
        model.validate_part(ctx, host)?;
        Self::from_source(ctx, host, context, model.0.filtered.clone(), render)
    }
    fn from_source<W: Widget + StyleExt + WidgetTraceNode + 'static>(
        ctx: &mut BuildContext,
        host: &mut DynChildren,
        context: &ComboboxContext<T>,
        source: State<Vec<T>>,
        render: impl Fn(
            &mut Box<W>,
            &mut BuildContext,
            ComboboxCollectionItem<T>,
        ) -> gfx_ui::errors::Result<()>
        + 'static,
    ) -> gfx_ui::errors::Result<Self> {
        let context = context.clone();
        let equal =
            Rc::new(move |a: &T, b: &T| context.state().is_ok_and(|state| (state.equal)(a, b)));
        Ok(Self {
            _content: RetainedCollection::mount(ctx, host, source, equal, render)?,
        })
    }
}
impl ComboboxValue {
    /// Function-child equivalent: selected values render directly into the existing host.
    /// Bind item.value/item.index in the candidate renderer; reordering preserves native identity.
    pub fn render<
        T: Clone + PartialEq + 'static,
        W: Widget + StyleExt + WidgetTraceNode + 'static,
    >(
        ctx: &mut BuildContext,
        host: &mut DynChildren,
        context: &ComboboxContext<T>,
        render: impl Fn(
            &mut Box<W>,
            &mut BuildContext,
            ComboboxCollectionItem<T>,
        ) -> gfx_ui::errors::Result<()>
        + 'static,
    ) -> gfx_ui::errors::Result<ComboboxCollection<T>> {
        let model = context.model()?;
        model.validate_part(ctx, host)?;
        let chips = super::chips::nearest::<T>(ctx, host.id())?;
        if let Some(chips) = &chips
            && !chips.root()?.same_owner(context)
        {
            return Err(
                anyhow::anyhow!("Value and Chips belong to different Combobox roots").into(),
            );
        }
        let collection = ComboboxCollection::from_source(
            ctx,
            host,
            context,
            model.0.selected_values.clone(),
            render,
        )?;
        if let Some(chips) = chips {
            chips.track(collection._content.projection())?;
        }
        Ok(collection)
    }
}
