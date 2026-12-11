use super::*;
use crate::{
    data::{Attributes, DataAttributes, Reading},
    select::{SelectGroup, SelectLabel, SelectSelection, SelectSeparator, SelectSize},
};
use gfx_ui::ids::ElementId;
use gfx_ui::var::State;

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
        host.trigger.width(px(180.)).height(px(28.));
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
                    align_item_with_trigger: false,
                    ..Default::default()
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
        assert!(reading.matches(ctx, popup, "align-trigger", "false"));
        assert!(reading.matches(ctx, sep, "orientation", "horizontal"));
        assert!(reading.contains(ctx, trigger, "placeholder"));
        assert!(reading.contains(ctx, value, "placeholder"));
        assert!(reading.contains(ctx, popup, "closed"));
        assert!(!reading.contains(ctx, trigger, "popup-open"));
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
        assert!(!reading.contains(ctx, popup, "closed"));
        assert!(!reading.contains(ctx, trigger, "disabled"));
        assert!(!reading.contains(ctx, trigger, "readonly"));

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
            assert!(!reading.is_mounted(ctx, id));
            assert!(!reading.contains(ctx, id, "slot"));
        }
        state.open.set(false);
        frames::idle(host.as_mut(), ctx, (540., 360.)).unwrap();
        assert!(reading.contains(ctx, popup, "closed"));
        assert!(!reading.contains(ctx, trigger, "popup-open"));
        assert!(!reading.contains(ctx, trigger, "pressed"));
    });
}
