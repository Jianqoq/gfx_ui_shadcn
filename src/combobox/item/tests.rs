use super::*;
use crate::{
    combobox::{Combobox, ComboboxEvents, ComboboxState},
    data::{Attributes, Reading, SourceElement},
};
use gfx_ui::{
    testing::with_build_context,
    var::{State, StateCell},
};
use std::rc::Rc;

#[test]
fn an_authored_option_rebinds_source_state_on_the_same_root_and_content() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let owner = Combobox::<String>::build(ctx).unwrap();
        let mut item = ComboboxItemWithRoot::<Rect>::build(ctx).unwrap();
        let state = ComboboxState::new(None::<String>);
        owner
            .configure(ctx, &state, ComboboxEvents::default(), None, None)
            .unwrap();
        let disabled = StateCell::new(false);
        let attributes = State::new(
            Attributes::default()
                .with("author", "first")
                .without("slot"),
        );
        let owner_context = owner.context();
        let root_id = item.id();
        let content_id = item.label.id();
        let mut label_style = None;
        item.configure_rendered(
            ctx,
            &theme,
            &owner_context,
            ComboboxItemProps {
                value: "a".to_owned(),
                label: "Apple",
                disabled: Some(&disabled),
            },
            ComboboxItemRootProps {
                source_element: SourceElement::Button,
                attributes: Some(&attributes),
            },
            |root, content, style| {
                assert_eq!(root.id(), root_id);
                assert_eq!(content.id(), content_id);
                label_style =
                    Some(style.bind_value(|state| {
                        if state.disabled { "Muted" } else { "Ready" }.to_owned()
                    }));
            },
        )
        .unwrap();
        let reading = Reading::new(ctx, Rc::downgrade(&item.get_base().get_redraw_signal()));
        assert!(reading.element(ctx, root_id) == Some(SourceElement::Button));
        assert!(reading.matches(ctx, root_id, "author", "first"));
        assert!(!reading.contains(ctx, root_id, "slot"));
        let label_style = label_style.unwrap();
        assert_eq!(&*label_style.get_ref(), "Ready");
        disabled.set(true);
        assert_eq!(&*label_style.get_ref(), "Muted");
        assert!(reading.contains(ctx, root_id, "disabled"));
        attributes.set(Attributes::default().with("author", "updated"));
        assert!(reading.matches(ctx, root_id, "author", "updated"));
        assert!(reading.matches(ctx, root_id, "slot", "combobox-item"));

        item.configure_rendered(
            ctx,
            &theme,
            &owner_context,
            ComboboxItemProps::new("a".to_owned(), "Renamed"),
            ComboboxItemRootProps::default(),
            |root, content, _| {
                assert_eq!(root.id(), root_id);
                assert_eq!(content.id(), content_id);
            },
        )
        .unwrap();
        disabled.set(false);
        attributes.set(Attributes::default().with("author", "retired"));
        assert!(!reading.contains(ctx, root_id, "author"));
        assert!(reading.element(ctx, root_id) == Some(SourceElement::Other));
        assert_eq!(&*label_style.get_ref(), "Muted");
    });
}
