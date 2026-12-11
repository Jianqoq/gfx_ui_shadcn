use super::*;
use crate::{
    anchored::{Align, Position},
    data::{Attributes, DataAttributes, Reading},
    select::{SelectGroup, SelectLabel, SelectSelection, SelectSeparator, SelectSize},
};
use gfx_ui::var::State;
use gfx_ui::{ids::ElementId, lib::taffy::LengthPercentageAuto};

#[component(hierarchy:group {label item separator})]
struct Group {
    #[child]
    group: SelectGroup,
    #[child]
    label: SelectLabel,
    #[child]
    item: SelectItem,
    #[child]
    separator: SelectSeparator,
}

#[component(hierarchy:root {select trigger})]
struct SourceHost {
    #[child]
    root: Rect,
    #[child]
    select: Select,
    #[child]
    trigger: SelectTrigger<String, DataAttributes<SelectValue>>,
}

struct PopupParts {
    owner: ElementId,
    popup: ElementId,
    list: ElementId,
    group: ElementId,
    label: ElementId,
    item: ElementId,
    separator: ElementId,
    up: (ElementId, StateCell<bool>),
    down: (ElementId, StateCell<bool>),
}

#[test]
fn select_source_parts_follow_the_browser_structure_and_live_state() {
    for align_item_with_trigger in [false, true] {
        check_source_parts(align_item_with_trigger);
    }
}

fn check_source_parts(align_item_with_trigger: bool) {
    gfx_ui::testing::with_build_context(|ctx| {
        ctx.font_system
            .db_mut()
            .load_font_data(crate::theme::FONT_INTER.to_vec());
        let mut host = SourceHost::build(ctx).unwrap();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let state = SelectState::new(None::<String>);
        state.modal.set(false);
        host.select
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let owner = host.select.context();
        let trigger_left = StateCell::new(LengthPercentageAuto::length(120.));
        let trigger_top = StateCell::new(LengthPercentageAuto::length(140.));
        host.trigger
            .width(px(180.))
            .height(px(28.))
            .position(absolute())
            .inset_left(&trigger_left)
            .inset_top(&trigger_top);
        host.trigger
            .configure(
                ctx,
                &theme,
                &owner,
                SelectTriggerProps {
                    size: SelectSize::Sm,
                    ..Default::default()
                },
            )
            .unwrap();
        host.trigger
            .content_mut()
            .root
            .configure(ctx, &owner, "Choose")
            .unwrap();
        let parts = Rc::new(RefCell::new(None));
        let captured = parts.clone();
        let palette = theme.clone();
        host.select
            .set_content::<Group, _>(
                ctx,
                &theme,
                SelectContentProps {
                    position: Position {
                        align: Align::End,
                        align_offset: 48.,
                        ..Position::default()
                    },
                    align_item_with_trigger,
                    viewport: Some(StateCell::new((540., 360.))),
                    ..SelectContentProps::default()
                },
                move |content, ctx, owner| {
                    let body = content.body_mut();
                    body.label
                        .configure(ctx, &palette, &body.group.context(), "Fruits")?;
                    body.item.configure(
                        ctx,
                        &palette,
                        owner,
                        SelectItemProps::new("apple".to_owned(), "Apple"),
                    )?;
                    body.separator.configure(ctx, &palette)?;
                    let (group, label, item, separator) = (
                        body.group.id(),
                        body.label.id(),
                        body.item.id(),
                        body.separator.id(),
                    );
                    captured.replace(Some(PopupParts {
                        owner: content.id(),
                        popup: content.popup_id(),
                        list: content.list_id(),
                        group,
                        label,
                        item,
                        separator,
                        up: (content.inner.up.id(), content.scroll.0.up.clone()),
                        down: (content.inner.down.id(), content.scroll.0.down.clone()),
                    }));
                    Ok(())
                },
            )
            .unwrap();
        let (trigger, value) = (host.trigger.id(), host.trigger.content().id());
        let reading = Reading::new(ctx, Rc::downgrade(&host.get_base().get_redraw_signal()));
        owner.model().unwrap().force_mount();
        frames::idle(host.as_mut(), ctx, (540., 360.)).unwrap();
        let PopupParts {
            owner: owner_id,
            popup,
            list,
            group,
            label,
            item,
            separator: sep,
            up: (up, up_visible),
            down: (down, down_visible),
        } = parts.take().expect("Select mounts its configured popup");
        for (id, slot) in [
            (trigger, "select-trigger"),
            (value, "select-value"),
            (popup, "select-content"),
            (group, "select-group"),
            (label, "select-label"),
            (item, "select-item"),
            (sep, "select-separator"),
        ] {
            assert!(reading.matches(ctx, id, "slot", slot), "{slot}");
        }
        assert!(!reading.contains(ctx, owner_id, "slot"));
        assert!(!reading.contains(ctx, list, "slot"));
        assert_eq!(reading.source_parent(ctx, value).unwrap(), Some(trigger));
        assert_eq!(reading.source_parent(ctx, group).unwrap(), Some(list));
        assert_eq!(reading.source_parent(ctx, popup).unwrap(), None);
        assert!(reading.matches(ctx, trigger, "size", "sm"));
        assert!(reading.matches(
            ctx,
            popup,
            "align-trigger",
            if align_item_with_trigger {
                "true"
            } else {
                "false"
            }
        ));
        assert!(reading.matches(ctx, popup, "side", "bottom"));
        assert!(reading.matches(ctx, popup, "align", "end"));
        assert!(reading.matches(ctx, sep, "orientation", "horizontal"));
        assert!(reading.contains(ctx, trigger, "placeholder"));
        assert!(reading.contains(ctx, value, "placeholder"));
        assert!(reading.contains(ctx, popup, "closed"));
        assert!(!reading.contains(ctx, trigger, "popup-open"));
        assert!(!reading.contains(ctx, trigger, "popup-side"));
        assert!(!reading.is_mounted(ctx, up) && !reading.is_mounted(ctx, down));

        state
            .value
            .set(SelectSelection::Single(Some("apple".into())));
        state.read_only.set(true);
        state.disabled.set(true);
        frames::idle(host.as_mut(), ctx, (540., 360.)).unwrap();
        assert!(!reading.contains(ctx, trigger, "placeholder"));
        assert!(!reading.contains(ctx, value, "placeholder"));
        assert!(reading.contains(ctx, trigger, "disabled"));
        assert!(reading.contains(ctx, trigger, "readonly"));
        assert!(reading.contains(ctx, item, "selected"));
        state.read_only.set(false);
        state.disabled.set(false);
        state.open.set(true);
        frames::idle(host.as_mut(), ctx, (540., 360.)).unwrap();
        assert!(reading.contains(ctx, trigger, "popup-open"));
        assert!(reading.contains(ctx, trigger, "pressed"));
        assert!(reading.contains(ctx, popup, "open"));
        let open_side = if align_item_with_trigger {
            "none"
        } else {
            "bottom"
        };
        assert!(reading.matches(ctx, popup, "side", open_side));
        assert!(reading.matches(ctx, trigger, "popup-side", "bottom"));
        assert!(reading.matches(ctx, popup, "align", "end"));
        assert!(!reading.contains(ctx, popup, "closed"));
        assert!(!reading.contains(ctx, trigger, "disabled"));
        assert!(!reading.contains(ctx, trigger, "readonly"));

        if align_item_with_trigger {
            state.open.set(false);
            frames::idle(host.as_mut(), ctx, (540., 360.)).unwrap();
            assert!(reading.matches(ctx, popup, "side", "bottom"));
        }
        // An already-open ordinary popup flips live. A fresh selected-alignment popup
        // falls back to ordinary positioning this close to the viewport edge.
        trigger_top.set(LengthPercentageAuto::length(324.));
        if align_item_with_trigger {
            frames::idle(host.as_mut(), ctx, (540., 360.)).unwrap();
        }
        state.open.set(true);
        frames::idle(host.as_mut(), ctx, (540., 360.)).unwrap();
        let anchor = owner.model().unwrap().anchor().unwrap();
        assert_eq!(anchor.y, 324.);
        assert_eq!(
            reading.value(ctx, popup, "side").as_deref(),
            Some("top"),
            "selected alignment: {align_item_with_trigger}, trigger: {anchor:?}"
        );
        assert!(reading.matches(ctx, popup, "align", "end"));
        trigger_left.set(LengthPercentageAuto::length(20.));
        frames::idle(host.as_mut(), ctx, (540., 360.)).unwrap();
        assert_eq!(owner.model().unwrap().anchor().unwrap().x, 20.);
        assert!(reading.matches(ctx, popup, "side", "top"));
        assert!(reading.matches(ctx, trigger, "popup-side", "top"));
        assert_eq!(reading.value(ctx, popup, "align").as_deref(), Some("start"));

        let authored = State::new(Attributes::default().with("slot", "authored-value"));
        host.trigger.content().configure(ctx, &authored).unwrap();
        assert!(reading.matches(ctx, value, "slot", "authored-value"));
        assert_eq!(reading.source_parent(ctx, value).unwrap(), Some(trigger));
        authored.set(Attributes::default());
        assert!(reading.matches(ctx, value, "slot", "select-value"));

        for (id, slot, direction, visible) in [
            (up, "select-scroll-up-button", "up", up_visible),
            (down, "select-scroll-down-button", "down", down_visible),
        ] {
            visible.set(true);
            assert!(reading.matches(ctx, id, "slot", slot));
            assert!(reading.matches(ctx, id, "direction", direction));
            assert!(reading.contains(ctx, id, "visible"));
            assert_eq!(reading.source_parent(ctx, id).unwrap(), Some(popup));
            visible.set(false);
            assert!(reading.is_mounted(ctx, id));
            assert!(!reading.contains(ctx, id, "visible"));
            assert!(reading.contains(ctx, id, "ending-style"));
        }
        frames::idle(host.as_mut(), ctx, (540., 360.)).unwrap();
        assert!(!reading.is_mounted(ctx, up) && !reading.is_mounted(ctx, down));
        state.open.set(false);
        frames::idle(host.as_mut(), ctx, (540., 360.)).unwrap();
        assert!(reading.contains(ctx, popup, "closed"));
        assert!(reading.matches(ctx, popup, "side", "top"));
        assert!(reading.matches(ctx, popup, "align", "start"));
        assert!(!reading.contains(ctx, trigger, "popup-open"));
        assert!(!reading.contains(ctx, trigger, "popup-side"));
        assert!(!reading.contains(ctx, trigger, "pressed"));
    });
}
