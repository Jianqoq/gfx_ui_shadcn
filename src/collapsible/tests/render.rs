use super::*;
use crate::data::SourceElement;
use gfx_ui::build::BuildContext;

#[component(hierarchy:root {trigger panel})]
struct Authored {
    #[child]
    root: Collapsible,
    #[child]
    trigger: CollapsibleTriggerRender<Rect>,
    #[child]
    panel: CollapsibleContent,
}

#[test]
fn authored_trigger_reconfiguration_keeps_identity_layout_and_live_attributes() {
    with_build_context(|ctx| {
        let mut fixture = Authored::build(ctx).unwrap();
        let state = CollapsibleState::new(true);
        state.disabled.set(true);
        fixture
            .root
            .configure(ctx, &state, Default::default())
            .unwrap();
        let context = fixture.root.context();
        fixture
            .trigger
            .content_mut()
            .width(Dimension::length(174.0))
            .height(Dimension::length(34.0))
            .accessible_name("Caller name")
            .automation_id("authored");
        fixture.panel.automation_id("panel");
        fixture
            .panel
            .configure::<Rect, _>(ctx, &context, Default::default(), |body, _| {
                body.height(Dimension::length(32.0));
                Ok(())
            })
            .unwrap();

        let id = fixture.trigger.id();
        assert_eq!(id, fixture.trigger.content().id());
        let index = Reading::new(ctx, Rc::downgrade(&fixture.get_base().get_redraw_signal()));
        let slot = State::new(Attributes::default().with("slot", "author-slot"));
        let disabled = StateCell::new(false);
        let configure = |fixture: &mut Authored,
                         ctx: &mut BuildContext,
                         source: CollapsibleTriggerRenderProps| {
            fixture.trigger.configure(ctx, &context, source).unwrap();
            crate::test_frames::idle(fixture, ctx, (320.0, 180.0)).unwrap()
        };

        let initial = configure(
            fixture.as_mut(),
            ctx,
            CollapsibleTriggerRenderProps {
                attributes: Some(&slot),
                disabled_source: Some(&disabled),
                ..Default::default()
            },
        );
        let node = initial.unique_node_by_automation_id("authored").unwrap();
        let identity = node.id;
        assert_eq!((node.bounds.width, node.bounds.height), (174.0, 34.0));
        assert_eq!(node.name.as_deref(), Some("Caller name"));
        assert_eq!(
            node.controls,
            vec![initial.unique_node_by_automation_id("panel").unwrap().id]
        );
        assert!(node.expandable && !node.disabled);
        assert!(index.element(ctx, id) == Some(SourceElement::Button));
        assert_eq!(index.value(ctx, id, "slot"), Some("author-slot".to_owned()));
        assert!(index.contains(ctx, id, "disabled"));
        slot.set(Attributes::default().without("panel-open"));
        assert_eq!(
            index.value(ctx, id, "slot"),
            Some("collapsible-trigger".to_owned())
        );
        assert!(!index.contains(ctx, id, "panel-open"));

        let link = CollapsibleTriggerRenderLink::new("#detail", |_, _| Ok(()));
        let linked = configure(
            fixture.as_mut(),
            ctx,
            CollapsibleTriggerRenderProps {
                attributes: Some(&slot),
                disabled: Some(false),
                link: Some(&link),
                ..Default::default()
            },
        );
        let node = linked.unique_node_by_automation_id("authored").unwrap();
        assert_eq!(node.id, identity);
        assert_eq!(node.url.as_deref(), Some("#detail"));
        assert!(index.element(ctx, id) == Some(SourceElement::Link));
        disabled.set(true);

        let other = configure(
            fixture.as_mut(),
            ctx,
            CollapsibleTriggerRenderProps {
                native_button: false,
                disabled: Some(false),
                ..Default::default()
            },
        );
        let node = other.unique_node_by_automation_id("authored").unwrap();
        assert_eq!(node.id, identity);
        assert_eq!(node.name.as_deref(), Some("Caller name"));
        assert!(node.url.is_none() && node.expandable && !node.disabled);
        assert!(index.element(ctx, id) == Some(SourceElement::Other));
        assert!(index.contains(ctx, id, "panel-open"));
    });
}
