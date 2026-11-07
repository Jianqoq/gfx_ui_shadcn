//! Source text ranges on actual Badge children, sharing their native glyph buffers.
use gfx_ui_shadcn::{
    badge::{BadgeRender, BadgeRenderProps},
    gfx_ui::{
        build::Widget,
        elements::{
            DynChildren, Text, TextGroupSelection, TextSelectionGroup, TextSelectionMember,
            TextSelectionPoint, TextSelectionSeparator,
        },
        layout::StyleExt,
        lib::cosmic_text::Cursor,
        prelude::*,
        testing::{settled_semantic_snapshot, with_build_context},
    },
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

#[test]
fn badge_text_range_model_matches_the_pinned_browser_across_all_profiles() {
    let oracle: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/badge-selection-browser.json")).unwrap();
    assert_eq!(oracle["commit"], "24a16429815cc4d691f38b49d0f4ffc11a9daef4");
    for report in oracle["reports"].as_array().unwrap() {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let theme = Theme::new(
                if report["mode"] == "light" {
                    Mode::Light
                } else {
                    Mode::Dark
                },
                if report["style"] == "nova" {
                    Style::Nova
                } else {
                    Style::Vega
                },
            );
            let mut badge = BadgeRender::<DynChildren>::build(ctx).unwrap();
            badge
                .configure(ctx, &theme, BadgeRenderProps::default())
                .unwrap();
            badge
                .root
                .width(px(365.))
                .justify_content(justify_flex_start());
            let members = Rc::new(RefCell::new(Vec::new()));
            for source in report["members"].as_array().unwrap() {
                let key = source["id"].as_str().unwrap().to_owned();
                let text = source["text"].as_str().unwrap().to_owned();
                let separator = source["separatorBefore"].as_str().unwrap().to_owned();
                let separator = if source["separatorAfterText"].as_bool().unwrap() {
                    TextSelectionSeparator::AfterText(separator)
                } else {
                    TextSelectionSeparator::Literal(separator)
                };
                let members = members.clone();
                badge
                    .root
                    .handle()
                    .push_with::<Text, _>(move |leaf, _| {
                        leaf.text(text);
                        members.borrow_mut().push((
                            key,
                            TextSelectionMember::new(leaf.id(), leaf.selection_handle(), separator),
                        ));
                        Ok(())
                    })
                    .unwrap();
            }
            settled_semantic_snapshot(badge.as_mut(), ctx, (450., 80.)).unwrap();
            let members = members.borrow();
            let ids: HashMap<_, _> = members
                .iter()
                .map(|(key, m)| (key.as_str(), m.id))
                .collect();
            let group = TextSelectionGroup::default();
            group
                .replace_members(members.iter().map(|(_, m)| m.clone()).collect())
                .unwrap();
            let commands = group.commands();
            ctx.register_fallback_command(badge.id(), &commands.copy)
                .unwrap();
            ctx.register_fallback_command(badge.id(), &commands.select_all)
                .unwrap();
            assert!(!commands.copy.is_enabled() && commands.select_all.is_enabled());
            for case in report["cases"].as_array().unwrap() {
                let point = |key: &str| {
                    let p = &case[key];
                    TextSelectionPoint {
                        member: ids[p["member"].as_str().unwrap()],
                        cursor: Cursor::new(0, p["byte"].as_u64().unwrap() as usize),
                    }
                };
                group
                    .set_range(Some(TextGroupSelection {
                        anchor: point("anchor"),
                        active: point("active"),
                    }))
                    .unwrap();
                assert_eq!(
                    group.selected_text().as_deref().unwrap_or(""),
                    case["selected"].as_str().unwrap(),
                    "{} / {} / {}",
                    report["style"],
                    report["mode"],
                    case["id"]
                );
                let available = !case["selected"].as_str().unwrap().is_empty();
                assert_eq!(group.has_selection(), available);
                assert_eq!(commands.copy.is_enabled(), available);
                assert!(
                    members
                        .iter()
                        .all(|(_, m)| !ctx.tree.is_dirty(m.id).unwrap())
                );
            }
            group.clear();
            assert!(!commands.copy.is_enabled());
            assert!(
                members
                    .iter()
                    .all(|(_, m)| m.selection.selected_text().is_none())
            );
        });
    }
}
