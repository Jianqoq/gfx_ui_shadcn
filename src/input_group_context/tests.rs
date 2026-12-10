use super::*;
use crate::data::{Attributes, Provider};
use gfx_ui::{
    build::Widget,
    elements::Rect,
    testing::with_build_context,
    var::{State, StateCell},
};
#[test]
fn descendant_state_and_exact_control_slot_update_all_containing_groups() {
    with_build_context(|ctx| {
        let outer = Rect::build(ctx).unwrap();
        let inner = Rect::build(ctx).unwrap();
        let control = Rect::build(ctx).unwrap();
        let a = Part::new(ctx, outer.as_ref(), Kind::Group).unwrap();
        let b = Part::new(ctx, inner.as_ref(), Kind::Group).unwrap();
        let input = Part::new(ctx, control.as_ref(), Kind::Control).unwrap();
        let state = StateCell::new(Scope {
            focused: true,
            invalid: true,
            ..Default::default()
        });
        input.bind_scope_source(&state);
        let provider = Provider::new(ctx, control.as_ref()).unwrap();
        let attrs = State::new(Attributes::default().with("slot", "input-group-control"));
        provider.bind(ctx, &attrs).unwrap();
        ctx.tree.set_children(outer.id(), &[inner.id()]).unwrap();
        ctx.tree.set_children(inner.id(), &[control.id()]).unwrap();
        a.prepare(ctx).unwrap();
        assert!(a.facts().get_val().focused && b.facts().get_val().focused);
        assert!(a.facts().get_val().invalid && b.facts().get_val().invalid);
        // Plain Input and arbitrary caller slots still contribute invalid state, but only the
        // exact grouped-control slot contributes the group's focus-visible selector.
        attrs.set(Attributes::default().with("slot", "input"));
        a.prepare(ctx).unwrap();
        assert!(!a.facts().get_val().focused);
        assert!(a.facts().get_val().invalid);
        attrs.set(Attributes::default().with("slot", ""));
        a.prepare(ctx).unwrap();
        assert!(a.facts().get_val().invalid, "an empty data-slot is present");
        attrs.set(Attributes::default());
        a.prepare(ctx).unwrap();
        assert!(!a.facts().get_val().invalid);
        state.set(Scope {
            disabled: true,
            ..Default::default()
        });
        a.prepare(ctx).unwrap();
        assert!(a.facts().get_val().disabled && b.facts().get_val().disabled);
        ctx.tree.set_children(inner.id(), &[]).unwrap();
        a.prepare(ctx).unwrap();
        assert!(!a.facts().get_val().disabled && !b.facts().get_val().disabled);
    });
}
#[test]
fn authored_group_disabled_is_distinct_from_a_disabled_child_and_immediate_children_drive_layout() {
    with_build_context(|ctx| {
        let group = Rect::build(ctx).unwrap();
        let addon = Rect::build(ctx).unwrap();
        let button = Rect::build(ctx).unwrap();
        let wrapper = Rect::build(ctx).unwrap();
        let g = Part::new(ctx, group.as_ref(), Kind::Group).unwrap();
        let a = Part::new(ctx, addon.as_ref(), Kind::Addon).unwrap();
        let b = Part::new(ctx, button.as_ref(), Kind::Button).unwrap();
        let source = Provider::button(ctx, button.as_ref()).unwrap();
        b.bind_scope_source(&StateCell::new(Scope {
            disabled: true,
            ..Default::default()
        }));
        let group_attrs = Provider::new(ctx, group.as_ref()).unwrap();
        let authored = State::new(Attributes::default());
        group_attrs.bind(ctx, &authored).unwrap();
        let addon_attrs = Provider::new(ctx, addon.as_ref()).unwrap();
        addon_attrs
            .bind(
                ctx,
                &State::new(Attributes::default().with("align", "block-end")),
            )
            .unwrap();
        ctx.tree.set_children(group.id(), &[addon.id()]).unwrap();
        ctx.tree.set_children(addon.id(), &[button.id()]).unwrap();
        g.prepare(ctx).unwrap();
        assert!(g.facts().get_val().disabled);
        assert!(g.facts().get_val().block_end);
        assert!(a.facts().get_val().direct_button);
        source.set_source_element(Some(crate::data::SourceElement::Link));
        g.prepare(ctx).unwrap();
        assert!(
            !a.facts().get_val().direct_button,
            "an anchor must leave the add-on margin unchanged"
        );
        source.set_source_element(Some(crate::data::SourceElement::Button));
        g.prepare(ctx).unwrap();
        assert!(a.facts().get_val().direct_button);
        assert!(!a.facts().get_val().group_disabled);
        authored.set(Attributes::default().with("disabled", "true"));
        g.prepare(ctx).unwrap();
        assert!(a.facts().get_val().group_disabled);
        ctx.tree.set_children(group.id(), &[wrapper.id()]).unwrap();
        ctx.tree.set_children(wrapper.id(), &[addon.id()]).unwrap();
        g.prepare(ctx).unwrap();
        assert!(
            !g.facts().get_val().block_end,
            "block layout uses direct addons, not all descendants"
        );
        assert!(
            g.facts().get_val().disabled,
            "disabled aggregation uses all descendants"
        );
    });
}

#[test]
fn direct_key_uses_physical_source_tag_and_skips_native_only_assembly_hosts() {
    with_build_context(|ctx| {
        let addon = Rect::build(ctx).unwrap();
        let host = Rect::build(ctx).unwrap();
        let key = Rect::build(ctx).unwrap();
        let addon_part = Part::new(ctx, addon.as_ref(), Kind::Addon).unwrap();
        addon_part.bind_scope_source(&StateCell::new(Scope {
            addon_key_radius: Some(5.0),
            ..Default::default()
        }));
        let key_part = Part::new(ctx, key.as_ref(), Kind::Kbd).unwrap();
        let _assembly = Provider::children_host(ctx, host.as_ref()).unwrap();
        let source = Provider::new(ctx, key.as_ref()).unwrap();
        source
            .bind(ctx, &State::new(Attributes::default().with("slot", "kbd")))
            .unwrap();
        ctx.tree.set_children(addon.id(), &[host.id()]).unwrap();
        ctx.tree.set_children(host.id(), &[key.id()]).unwrap();
        addon_part.prepare(ctx).unwrap();
        assert!(!addon_part.facts().get_val().direct_kbd);
        assert_eq!(key_part.facts().get_val().key_radius, None);

        source.set_source_tag(Some(SourceTag::Kbd));
        addon_part.prepare(ctx).unwrap();
        assert!(addon_part.facts().get_val().direct_kbd);
        assert_eq!(key_part.facts().get_val().key_radius, Some(5.0));
        let alias = Provider::new(ctx, key.as_ref()).unwrap();
        alias.set_source_element(Some(SourceElement::Other));
        addon_part.prepare(ctx).unwrap();
        assert!(!addon_part.facts().get_val().direct_kbd);
        assert_eq!(key_part.facts().get_val().key_radius, None);
        drop(alias);

        let wrapper = Provider::new(ctx, host.as_ref()).unwrap();
        addon_part.prepare(ctx).unwrap();
        assert!(!addon_part.facts().get_val().direct_kbd);
        assert_eq!(key_part.facts().get_val().key_radius, None);

        drop(wrapper);
        let _portal = crate::data::source::Portal::new(ctx, host.as_ref(), key.as_ref()).unwrap();
        addon_part.prepare(ctx).unwrap();
        assert!(!addon_part.facts().get_val().direct_kbd);
        assert_eq!(key_part.facts().get_val().key_radius, None);
    });
}

#[test]
fn button_focus_contributes_focus_within_but_does_not_acquire_the_grouped_input_ring() {
    with_build_context(|ctx| {
        let parent = Rect::build(ctx).unwrap();
        let group = Rect::build(ctx).unwrap();
        let button = Rect::build(ctx).unwrap();
        let g = Part::new(ctx, group.as_ref(), Kind::Group).unwrap();
        let b = Part::new(ctx, button.as_ref(), Kind::Button).unwrap();
        let focused = StateCell::new(Scope {
            focused: true,
            ..Default::default()
        });
        b.bind_scope_source(&focused);
        let attrs = Provider::new(ctx, parent.as_ref()).unwrap();
        attrs
            .bind(
                ctx,
                &State::new(Attributes::default().with("slot", "combobox-content")),
            )
            .unwrap();
        let slot = Provider::new(ctx, button.as_ref()).unwrap();
        slot.bind(
            ctx,
            &State::new(Attributes::default().with("slot", "button")),
        )
        .unwrap();
        ctx.tree.set_children(parent.id(), &[group.id()]).unwrap();
        ctx.tree.set_children(group.id(), &[button.id()]).unwrap();
        g.prepare(ctx).unwrap();
        let f = g.facts().get_val();
        assert!(f.combobox && f.focus_within);
        assert!(!f.focused);
        focused.set(Scope::default());
        g.prepare(ctx).unwrap();
        assert!(!g.facts().get_val().focus_within);
    });
}

#[test]
fn named_group_data_selectors_match_any_ancestor_not_only_the_nearest_group() {
    let source: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/input-group-focus-browser.json"
    ))
    .unwrap();
    assert!(
        source["reports"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["nestedAddonOpacity"] == "0.5")
    );
    with_build_context(|ctx| {
        let outer = Rect::build(ctx).unwrap();
        let inner = Rect::build(ctx).unwrap();
        let addon = Rect::build(ctx).unwrap();
        let a = Part::new(ctx, outer.as_ref(), Kind::Group).unwrap();
        let _b = Part::new(ctx, inner.as_ref(), Kind::Group).unwrap();
        let child = Part::new(ctx, addon.as_ref(), Kind::Addon).unwrap();
        let outer_attrs = Provider::new(ctx, outer.as_ref()).unwrap();
        outer_attrs
            .bind(
                ctx,
                &State::new(Attributes::default().with("disabled", "true")),
            )
            .unwrap();
        let inner_attrs = Provider::new(ctx, inner.as_ref()).unwrap();
        inner_attrs
            .bind(
                ctx,
                &State::new(Attributes::default().with("disabled", "false")),
            )
            .unwrap();
        ctx.tree.set_children(outer.id(), &[inner.id()]).unwrap();
        ctx.tree.set_children(inner.id(), &[addon.id()]).unwrap();
        a.prepare(ctx).unwrap();
        assert!(
            child.facts().get_val().group_disabled,
            "a named CSS group variant can match an outer group through another named group"
        );
    });
}

#[test]
fn combobox_popup_direct_child_rules_respect_authored_wrappers_and_slot_overrides() {
    with_build_context(|ctx| {
        let content = Rect::build(ctx).unwrap();
        let host = Rect::build(ctx).unwrap();
        let group = Rect::build(ctx).unwrap();
        let part = Part::new(ctx, group.as_ref(), Kind::Group).unwrap();
        let content_data = Provider::new(ctx, content.as_ref()).unwrap();
        content_data
            .bind(
                ctx,
                &State::new(Attributes::default().with("slot", "combobox-content")),
            )
            .unwrap();
        let group_data = Provider::new(ctx, group.as_ref()).unwrap();
        let slot = State::new(Attributes::default().with("slot", "input-group"));
        group_data.bind(ctx, &slot).unwrap();
        let _assembly = Provider::children_host(ctx, host.as_ref()).unwrap();
        ctx.tree.set_children(content.id(), &[host.id()]).unwrap();
        ctx.tree.set_children(host.id(), &[group.id()]).unwrap();
        part.prepare(ctx).unwrap();
        assert!(part.facts().get_val().combobox_direct);
        let authored = Provider::new(ctx, host.as_ref()).unwrap();
        part.prepare(ctx).unwrap();
        assert!(
            !part.facts().get_val().combobox_direct,
            "an authored wrapper, even without attributes, prevents a direct-child match"
        );
        assert!(
            part.facts().get_val().combobox,
            "the independent ancestor focus selector still applies"
        );
        drop(authored);
        part.prepare(ctx).unwrap();
        assert!(part.facts().get_val().combobox_direct);
        slot.set(Attributes::default().with("slot", "custom-group"));
        part.prepare(ctx).unwrap();
        assert!(
            !part.facts().get_val().combobox_direct,
            "caller data-slot overrides participate in the selector"
        );
        slot.set(Attributes::default().with("slot", "input-group"));
        part.prepare(ctx).unwrap();
        assert!(part.facts().get_val().combobox_direct);
        drop(content_data);
        part.prepare(ctx).unwrap();
        assert!(!part.facts().get_val().combobox_direct);
    });
}
