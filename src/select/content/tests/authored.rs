use super::*;
use crate::{
    data::{Attributes, SourceElement},
    select::{Align, SelectPopupTransition, Side},
};
use gfx_ui::{
    build::{Opacitable, RenderCtx},
    lib::taffy::LengthPercentageAuto,
    testing::layout_node_count,
};

#[test]
fn authored_popup_retains_its_identity_and_publishes_live_placement_and_phase() {
    gfx_ui::testing::with_build_context(|ctx| {
        ctx.font_system
            .db_mut()
            .load_font_data(crate::theme::FONT_INTER.to_vec());
        let mut host = Host::build(ctx).unwrap();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let select = SelectState::new(Some("apple".to_owned()));
        select.modal.set(false);
        host.select
            .configure(ctx, &select, SelectEvents::default())
            .unwrap();
        let owner = host.select.context();
        host.trigger
            .configure(ctx, &theme, &owner, SelectTriggerProps::default())
            .unwrap();
        let top = StateCell::new(LengthPercentageAuto::length(90.));
        host.trigger
            .width(px(192.))
            .position(absolute())
            .inset_left(px(36.))
            .inset_top(&top);
        host.trigger
            .content_mut()
            .configure(ctx, &owner, "")
            .unwrap();
        let metadata = State::new(Attributes::default().with("author", "caller"));
        let published = Rc::new(RefCell::new(None));
        let snapshot = published.clone();
        let attributes = metadata.clone();
        let recipe = theme.clone();
        host.select
            .set_content_with_parts::<SelectItem<String>, DynChildren, DynChildren, DynChildren, _>(
                ctx,
                &theme,
                SelectContentProps {
                    align_item_with_trigger: false,
                    ..Default::default()
                },
                move |content, ctx, context| {
                    let popup = content.popup_id();
                    let mut state = None;
                    content.render_popup_root(
                        ctx,
                        SelectPopupRootProps {
                            source_element: SourceElement::Link,
                            attributes: Some(&attributes),
                        },
                        |root, projected| {
                            assert_eq!(root.id(), popup);
                            root.surface_mut().automation_id("custom-popup");
                            state = Some(projected.clone());
                        },
                    )?;
                    assert_eq!(content.popup_mut().id(), popup);
                    assert_eq!(content.popup_root_mut().id(), popup);
                    snapshot.replace(Some((popup, content.list_id(), state.unwrap())));
                    content.body_mut().configure(
                        ctx,
                        &recipe,
                        context,
                        SelectItemProps::new("apple".into(), "Apple"),
                    )
                },
            )
            .unwrap();
        select.open.set(true);
        let viewport = (620., 360.);
        frames::idle(host.as_mut(), ctx, viewport).unwrap();
        let (popup, list, state) = published.borrow().clone().expect("mounted authored Popup");
        let source = Reading::new(ctx, Rc::downgrade(&host.get_base().get_redraw_signal()));
        assert_eq!(
            state.get_val(),
            SelectPopupState {
                open: true,
                side: Some(Side::Bottom),
                align: Align::Center,
                transition: SelectPopupTransition::Idle,
                align_item_with_trigger: false,
            }
        );
        assert!(source.matches(ctx, popup, "slot", "select-content"));
        assert!(source.matches(ctx, popup, "author", "caller"));
        assert!(source.matches(ctx, popup, "side", "bottom"));
        assert_eq!(source.source_parent(ctx, popup).unwrap(), None);
        assert_eq!(source.source_parent(ctx, list).unwrap(), Some(popup));
        metadata.set(
            Attributes::default()
                .without("slot")
                .with("author", "updated"),
        );
        assert!(!source.contains(ctx, popup, "slot"));
        assert!(source.matches(ctx, popup, "author", "updated"));
        top.set(LengthPercentageAuto::length(301.));
        frames::idle(host.as_mut(), ctx, viewport).unwrap();
        assert_eq!(published.borrow().as_ref().unwrap().0, popup);
        assert_eq!(state.get_val().side, Some(Side::Top));
        assert!(source.matches(ctx, popup, "side", "top"));
        select.open.set(false);
        assert!(!state.get_val().open);
        assert_eq!(state.get_val().transition, SelectPopupTransition::Ending);
        assert!(source.contains(ctx, popup, "ending-style"));
    });
}

#[component(hierarchy:root {descendant})]
struct InvalidPopup {
    #[child]
    root: Rect,
    #[child]
    descendant: Rect,
}

impl Opacitable for InvalidPopup {
    fn begin_opacity(&mut self, ctx: &mut RenderCtx<'_>) -> gfx_ui::errors::Result<bool> {
        self.root.begin_opacity(ctx)
    }

    fn end_opacity(&mut self, ctx: &mut RenderCtx<'_>) -> gfx_ui::errors::Result<()> {
        self.root.end_opacity(ctx)
    }
}

impl SelectPopupSurface for InvalidPopup {
    fn select_popup_surface_mut(&mut self) -> &mut Rect {
        &mut self.descendant
    }
}

#[test]
fn rejecting_a_nonroot_popup_surface_rolls_back_construction() {
    gfx_ui::testing::with_build_context(|ctx| {
        let before = layout_node_count(ctx);
        let candidate = SelectContent::<String, DynChildren, Rect, Rect, InvalidPopup>::build(ctx);
        assert!(candidate.is_err());
        assert_eq!(layout_node_count(ctx), before);
    });
}
