//! The connected divider applies the Separator recipe to the caller's actual native root.
use super::{ButtonGroupItem, ButtonGroupMember, Orientation};
use crate::{
    data::DataAttributes,
    separator::{SeparatorKind, SeparatorProps, SeparatorSkin, SeparatorSurface},
    theme::Theme,
};
use gfx_ui::{
    build::BuildContext,
    elements::{DynChildren, Rect},
    macros::component,
    props::BorderRadius,
};

#[derive(Clone, Copy, Debug)]
pub struct ButtonGroupSeparatorProps {
    pub orientation: Orientation,
}
impl Default for ButtonGroupSeparatorProps {
    fn default() -> Self {
        Self {
            orientation: Orientation::Vertical,
        }
    }
}

/// Default ButtonGroup divider on a native Rect.
pub type ButtonGroupSeparator = ButtonGroupSeparatorRender<Rect>;

/// ButtonGroup divider on a retained caller-authored root.
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct ButtonGroupSeparatorRender<W: SeparatorSurface = DynChildren> {
    #[child]
    pub root: W,
    #[default(None)]
    skin: Option<SeparatorSkin>,
    #[default(None)]
    group: Option<ButtonGroupItem>,
}
impl<W: SeparatorSurface> ButtonGroupSeparatorRender<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.skin = Some(SeparatorSkin::new(
            ctx,
            self.root.as_mut(),
            SeparatorKind::ButtonGroup,
        )?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.skin.as_ref().unwrap().prepare(ctx);
        Ok(())
    }

    /// The default group divider is vertical. Use native style setters for authored dimensions.
    pub fn configure(&mut self, theme: &Theme, props: ButtonGroupSeparatorProps) {
        self.configure_with_props(
            theme,
            SeparatorProps {
                orientation: props.orientation,
                ..Default::default()
            },
        );
    }

    /// Apply the specified orientation, an optional live source and an accessible orientation.
    pub fn configure_with_props(&mut self, theme: &Theme, props: SeparatorProps<'_>) {
        let skin = self.skin.as_ref().unwrap();
        skin.configure(self.root.as_mut(), theme, props);
        let surface = self.root.separator_surface_mut();
        let base = BorderRadius::all(0.0);
        if let Some(group) = &self.group {
            let source = skin.bindings.cell([], move || base);
            surface.border_radius(&group.radius(&skin.bindings, &source, false));
        } else {
            surface.border_radius(base);
        }
    }
}

impl<W: SeparatorSurface> ButtonGroupMember for ButtonGroupSeparatorRender<W> {
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        self.group = Some(item);
    }
}

impl<W: SeparatorSurface> ButtonGroupMember for DataAttributes<ButtonGroupSeparatorRender<W>> {
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        self.root.set_button_group_item(item);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Reading;
    use gfx_ui::{
        build::Widget,
        semantics::{SemanticOrientation, SemanticRole},
        testing::{settled_semantic_snapshot, with_build_context},
        var::StateCell,
    };
    use std::rc::Rc;

    #[test]
    fn group_separator_publishes_its_default_slot_on_its_actual_root() {
        with_build_context(|ctx| {
            let mut separator = ButtonGroupSeparator::build(ctx).unwrap();
            separator.automation_id("rule");
            let id = separator.id();
            let data = Reading::new(
                ctx,
                Rc::downgrade(&separator.get_base().get_redraw_signal()),
            );
            let snapshot = settled_semantic_snapshot(separator.as_mut(), ctx, (80., 30.)).unwrap();
            let node = snapshot.unique_node_by_automation_id("rule").unwrap();
            assert_eq!(separator.root.id(), id);
            assert_eq!(
                data.value(ctx, id, "slot").as_deref(),
                Some("button-group-separator")
            );
            assert_eq!(
                data.value(ctx, id, "orientation").as_deref(),
                Some("vertical")
            );
            assert_eq!(node.role, SemanticRole::Separator);
            assert_eq!(node.orientation, Some(SemanticOrientation::Vertical));
            assert!(!node.focusable && !node.invokable);
            let old = StateCell::new(Orientation::Vertical);
            let next = StateCell::new(Orientation::Horizontal);
            let theme = Theme::default();
            for axis in [&old, &next] {
                separator.configure_with_props(
                    &theme,
                    SeparatorProps {
                        orientation_source: Some(axis),
                        accessible_orientation: Some(Orientation::Vertical),
                        ..Default::default()
                    },
                );
            }
            old.set(Orientation::Horizontal);
            old.set(Orientation::Vertical);
            let snapshot = settled_semantic_snapshot(separator.as_mut(), ctx, (80., 30.)).unwrap();
            let node = snapshot.unique_node_by_automation_id("rule").unwrap();
            assert_eq!(
                data.value(ctx, id, "orientation").as_deref(),
                Some("horizontal")
            );
            assert_eq!(node.orientation, Some(SemanticOrientation::Vertical));
            ctx.remove(id).unwrap();
            let revision = data.revision();
            next.set(Orientation::Vertical);
            assert_eq!(data.revision(), revision);
            assert!(!data.contains(ctx, id, "slot"));
        });
    }
}
