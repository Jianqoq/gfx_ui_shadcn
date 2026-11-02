#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::Rect,
        macros::component,
        testing::with_build_context,
        var::StateCell,
    },
    popover::*,
    theme::{FONT_INTER, Theme},
};
#[component(hierarchy:root {header {title description} action})]
struct Body {
    #[child]
    root: Rect,
    #[child]
    header: PopoverHeader,
    #[child]
    title: PopoverTitle,
    #[child]
    description: PopoverDescription,
    #[child]
    action: Button,
}
impl Body {
    fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> gfx_ui::errors::Result<()> {
        self.header.configure(ctx, theme)?;
        self.title.configure(ctx, theme)?;
        self.title.root.text("Dimensions".to_owned());
        self.description.configure(ctx, theme)?;
        self.description
            .root
            .text("Set the dimensions for the layer.".to_owned());
        self.action.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Apply",
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        Ok(())
    }
}
fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 0.04, "{a} != {b}");
}
#[test]
fn standalone_native_content_tracks_live_anchor_and_keeps_all_parts_and_child_identity() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut content = PopoverContent::<Body>::build(ctx).unwrap();
        let anchor = StateCell::new(Some(AnchorRect {
            x: 100.0,
            y: 80.0,
            width: 40.0,
            height: 30.0,
        }));
        let viewport = StateCell::new((640.0, 480.0));
        content
            .configure(
                ctx,
                &theme,
                PopoverContentProps {
                    viewport: Some(&viewport),
                    ..PopoverContentProps::new(&anchor)
                },
            )
            .unwrap();
        content.body_mut().configure(ctx, &theme).unwrap();
        content.inner.popup.automation_id("popup");
        let button = content.body_mut().action.id();
        let snapshot = frames::idle(content.as_mut(), ctx, (640.0, 480.0)).unwrap();
        let node = snapshot.unique_node_by_automation_id("popup").unwrap();
        near(node.bounds.width, 288.0);
        near(node.bounds.x, 5.0);
        near(node.bounds.y, 114.0);
        anchor.set(Some(AnchorRect {
            x: 500.0,
            y: 420.0,
            width: 40.0,
            height: 30.0,
        }));
        let snapshot = frames::idle(content.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert_eq!(content.body_mut().action.id(), button);
        let node = snapshot.unique_node_by_automation_id("popup").unwrap();
        assert!(node.bounds.y < 420.0);
        assert_eq!(content.placement().get_val().unwrap().side, Side::Top);
    });
}
#[test]
fn default_state_is_nonmodal_and_controlled_values_remain_application_owned() {
    let state = PopoverState::<()>::default();
    assert_eq!(state.modal.get_val(), PopoverModal::NonModal);
    let source = StateCell::new(true);
    let controlled = PopoverState::<()>::controlled(source.clone());
    assert_eq!(controlled.modal.get_val(), PopoverModal::NonModal);
    assert!(controlled.open.get_val());
    source.set(false);
    assert!(!controlled.open.get_val());
}
#[test]
fn a_rejected_position_configuration_preserves_existing_native_bindings() {
    with_build_context(|ctx| {
        let mut content = PopoverContent::<Body>::build(ctx).unwrap();
        let anchor = StateCell::new(Some(AnchorRect {
            x: 100.0,
            y: 80.0,
            width: 40.0,
            height: 30.0,
        }));
        let viewport = StateCell::new((640.0, 480.0));
        content
            .configure(
                ctx,
                &Theme::default(),
                PopoverContentProps {
                    viewport: Some(&viewport),
                    ..PopoverContentProps::new(&anchor)
                },
            )
            .unwrap();
        content
            .body_mut()
            .configure(ctx, &Theme::default())
            .unwrap();
        frames::idle(content.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert!(
            content
                .configure(
                    ctx,
                    &Theme::default(),
                    PopoverContentProps {
                        position: Position {
                            side_offset: f64::NAN,
                            ..Default::default()
                        },
                        ..PopoverContentProps::new(&StateCell::new(None))
                    }
                )
                .is_err()
        );
        anchor.set(Some(AnchorRect {
            x: 200.0,
            y: 180.0,
            width: 40.0,
            height: 30.0,
        }));
        frames::idle(content.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert!(content.placement().get_val().unwrap().y > 180.0);
    });
}

#[test]
fn an_unpositioned_or_fully_hidden_anchor_removes_input_and_semantics_without_losing_measurement() {
    with_build_context(|ctx| {
        let mut content = PopoverContent::<Body>::build(ctx).unwrap();
        let anchor = StateCell::new(Some(AnchorRect {
            x: 100.0,
            y: 80.0,
            width: 40.0,
            height: 30.0,
        }));
        let viewport = StateCell::new((640.0, 480.0));
        content
            .configure(
                ctx,
                &Theme::default(),
                PopoverContentProps {
                    viewport: Some(&viewport),
                    ..PopoverContentProps::new(&anchor)
                },
            )
            .unwrap();
        content.inner.popup.automation_id("popup");
        content
            .body_mut()
            .configure(ctx, &Theme::default())
            .unwrap();
        content.body_mut().action.automation_id("action");
        let first = frames::idle(content.as_mut(), ctx, (640.0, 480.0)).unwrap();
        let id = first.unique_node_by_automation_id("action").unwrap().id;
        for next in [
            None,
            Some(AnchorRect {
                x: 1000.0,
                y: 80.0,
                width: 40.0,
                height: 30.0,
            }),
        ] {
            anchor.set(next);
            let hidden = frames::idle(content.as_mut(), ctx, (640.0, 480.0)).unwrap();
            assert!(hidden.unique_node_by_automation_id("popup").is_none());
            assert!(hidden.unique_node_by_automation_id("action").is_none());
            assert!(!content.inner.root.interaction_handle().is_enabled());
            assert!(
                ctx.tree.layout(content.popup_id()).unwrap().size.height > 0.0,
                "hidden geometry must remain measurable"
            );
        }
        anchor.set(Some(AnchorRect {
            x: 200.0,
            y: 180.0,
            width: 40.0,
            height: 30.0,
        }));
        let restored = frames::idle(content.as_mut(), ctx, (640.0, 480.0)).unwrap();
        assert_eq!(
            restored.unique_node_by_automation_id("action").unwrap().id,
            id
        );
        assert!(content.inner.root.interaction_handle().is_enabled());
    });
}
