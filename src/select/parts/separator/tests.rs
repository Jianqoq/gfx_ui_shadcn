use super::*;
use crate::data::Reading;
use gfx_ui::{
    build::Widget,
    interaction::PointerEvents,
    layout::StyleExt,
    prelude::*,
    semantics::{SemanticOrientation, SemanticRole},
    testing::{settled_semantic_snapshot, with_build_context},
};
use std::rc::Rc;

#[component(hierarchy:root)]
struct AuthoredRule {
    #[child]
    root: Rect,
}

impl SeparatorSurface for AuthoredRule {
    fn separator_surface_mut(&mut self) -> &mut Rect {
        &mut self.root
    }
}

#[test]
fn authored_orientation_state_markup_accessibility_and_geometry_have_independent_owners() {
    with_build_context(|ctx| {
        let mut separator = SelectSeparatorWithRoot::<AuthoredRule>::build(ctx).unwrap();
        let theme = Theme::default();
        let authored = State::new(Attributes::default().with("orientation", "diagonal"));
        let mut render_state = None;
        separator
            .configure_rendered(
                ctx,
                &theme,
                SeparatorProps {
                    orientation: Orientation::Vertical,
                    accessible_orientation: Some(Orientation::Horizontal),
                    ..Default::default()
                },
                SelectSeparatorRootProps {
                    source_element: SourceElement::Link,
                    attributes: Some(&authored),
                },
                |root, orientation| {
                    root.root
                        .automation_id("rule")
                        .width(px(104.))
                        .height(px(3.));
                    root.set_pointer_events(PointerEvents::Auto);
                    render_state = Some(orientation.clone());
                },
            )
            .unwrap();

        let id = separator.id();
        assert_eq!(id, separator.root.root.id());
        let data = Reading::new(
            ctx,
            Rc::downgrade(&separator.get_base().get_redraw_signal()),
        );
        let snapshot = settled_semantic_snapshot(separator.as_mut(), ctx, (180., 80.)).unwrap();
        let rule = snapshot.unique_node_by_automation_id("rule").unwrap();
        assert_eq!(rule.role, SemanticRole::Separator);
        assert_eq!(rule.orientation, Some(SemanticOrientation::Horizontal));
        assert_eq!((rule.bounds.width, rule.bounds.height), (104., 3.));
        assert_eq!(separator.root.pointer_events(), PointerEvents::Auto);
        assert!(matches!(data.element(ctx, id), Some(SourceElement::Link)));
        assert!(data.matches(ctx, id, "slot", "select-separator"));
        assert!(data.matches(ctx, id, "orientation", "diagonal"));

        authored.set(Attributes::default().without("orientation"));
        assert!(!data.contains(ctx, id, "orientation"));
        authored.set(Attributes::default());
        assert!(data.matches(ctx, id, "orientation", "vertical"));
        let render_state = render_state.unwrap();
        assert_eq!(render_state.get_val(), Orientation::Vertical);
        render_state.set(Orientation::Horizontal);
        assert!(data.matches(ctx, id, "orientation", "horizontal"));
        let snapshot = settled_semantic_snapshot(separator.as_mut(), ctx, (180., 80.)).unwrap();
        let current = snapshot.unique_node_by_automation_id("rule").unwrap();
        assert_eq!(current.id, rule.id);
        assert_eq!(current.orientation, Some(SemanticOrientation::Horizontal));
        assert_eq!(current.bounds, rule.bounds);

        let next = StateCell::new(Orientation::Vertical);
        separator
            .configure_with_props(
                ctx,
                &theme,
                SeparatorProps {
                    orientation_source: Some(&next),
                    ..Default::default()
                },
            )
            .unwrap();
        render_state.set(Orientation::Vertical);
        render_state.set(Orientation::Horizontal);
        authored.set(Attributes::default().with("orientation", "stale"));
        let snapshot = settled_semantic_snapshot(separator.as_mut(), ctx, (180., 80.)).unwrap();
        let current = snapshot.unique_node_by_automation_id("rule").unwrap();
        assert_eq!(current.id, rule.id);
        assert_eq!(current.orientation, Some(SemanticOrientation::Vertical));
        assert_eq!((current.bounds.width, current.bounds.height), (104., 1.));
        assert!(data.matches(ctx, id, "orientation", "vertical"));
        assert_eq!(separator.root.pointer_events(), PointerEvents::None);
        assert!(matches!(data.element(ctx, id), Some(SourceElement::Other)));
        next.set(Orientation::Horizontal);
        assert!(data.matches(ctx, id, "orientation", "horizontal"));
    });
}
