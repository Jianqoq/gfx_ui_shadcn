//! Keep native select ownership/roles separate from popup painting and input routing.
use super::*;
use gfx_ui::semantics::SemanticRole;
impl<W: Widget + StyleExt + WidgetTraceNode + 'static> NativeSelect<W> {
    pub(super) fn install_semantics(
        &mut self,
        ctx: &mut BuildContext,
        props: NativeSelectProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let view = self.model.view();
        let b = &self.bindings;
        self.inner
            .root
            .semantic_disabled(&view.disabled)
            .semantic_required(&view.required)
            .semantic_invalid(&view.invalid);
        let semantics = self.inner.root.semantics_handle();
        self.inner
            .list
            .root
            .semantics_handle()
            .set_role(SemanticRole::MenuListPopup);
        self.inner
            .list
            .root
            .semantics_handle()
            .set_logical_children(self.model.logical_children(None));
        let popup = self.inner.list.root.semantic_node_ref();
        let children = self.model.logical_children(None);
        let open = view.open.clone();
        let text = view.text.clone();
        // Single select owns a persistent logical popup. Multiple select owns the inline
        // options directly; hidden inline rows are absent, unlike hidden native popup options.
        b.watch(&view.multiple, move |multiple| {
            semantics.set_role(if multiple {
                SemanticRole::ListBox
            } else {
                SemanticRole::ComboBox
            });
            if multiple {
                semantics.set_multiselectable(true);
                semantics.clear_has_popup();
                semantics.clear_expanded();
                semantics.clear_value();
                semantics.set_orientation(gfx_ui::semantics::SemanticOrientation::Vertical);
                semantics.set_logical_children(children.clone());
            } else {
                semantics.clear_multiselectable();
                semantics.set_has_popup(gfx_ui::semantics::SemanticPopup::Menu);
                semantics.set_expanded(&open);
                semantics.set_expansion_action(true);
                semantics.set_value(&text);
                semantics.clear_orientation();
                semantics.set_logical_children([popup.clone()]);
            }
        });
        let name = props.accessible_name.filter(|name| !name.trim().is_empty());
        // The source root is an actual <select>. Use its mounted HTML label even for
        // disabled and multiple controls, and retire aria-label when it is removed.
        crate::label::LabelLink::use_native_reference(
            ctx,
            self.inner.root.as_mut(),
            true,
            name.is_some(),
        )?;
        let semantics = self.inner.root.semantics_handle();
        if let Some(name) = name {
            semantics.set_name(name);
        } else {
            semantics.clear_name();
        }
        let active = self.model.popup_active();
        // Native providers resolve the current option from the actual input owner. Inline
        // multiple mode uses its cursor; a single popup uses its separate provisional candidate.
        self.inner
            .root
            .semantics_handle()
            .set_active_descendant(self.model.accessibility_active_descendant());
        let semantics = self.inner.list.root.semantics_handle();
        b.watch(&active, move |active| {
            if let Some(id) = active {
                semantics.set_active_descendant(id);
            } else {
                semantics.clear_active_descendant();
            }
        });
        Ok(())
    }
}
