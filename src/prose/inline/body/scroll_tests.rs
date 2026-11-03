//! Scroll expectations come from the actual pinned browser, not the native reveal algorithm.
use super::*;
use crate::{
    item::ItemDescription,
    prose::{InlineLink, InlineNode},
    theme::FONT_INTER,
};
use gfx_ui::{
    macros::component,
    testing::{settled_semantic_snapshot, with_build_context},
    text::{TextSpanStyle, TextStyle, TextWeight, TextWrap},
};
use serde_json::Value;
use sha2::{Digest, Sha256};
#[component(hierarchy:root {description {body}})]
struct Page {
    #[child]
    #[view_transform]
    root: Rect,
    #[child]
    description: ItemDescription,
    #[child]
    body: InlineBody,
}
fn configure(page: &mut Page, ctx: &mut BuildContext, spec: &Value) {
    let theme = Theme::default();
    ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
    page.root
        .width(px(760.))
        .height(px(540.))
        .flex_direction(flex_column());
    theme.provide_text_style(ctx, page.root.id()).unwrap();
    page.description.configure(ctx, &theme).unwrap();
    page.description
        .width(px(spec["width"].as_f64().unwrap() as f32));
    if let Some(h) = spec["height"].as_f64() {
        page.description.height(px(h as f32));
    }
    if spec["whiteSpace"] == "nowrap" {
        ctx.provide_text_style(
            page.body.id(),
            TextStyle {
                wrap: Some(TextWrap::None),
                ..Default::default()
            },
        )
        .unwrap();
    }
    let nodes = spec["runs"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(|(index, run)| {
            if run["break"] == true {
                return InlineNode::Break;
            }
            let size = run["size"].as_f64().map(|v| v as f32);
            let mut node = InlineNode::styled(
                run["text"].as_str().unwrap(),
                TextSpanStyle {
                    font_size: size,
                    line_height: size.map(|v| v * 1.5),
                    weight: run["weight"].as_u64().map(|v| TextWeight(v as u16)),
                    ..Default::default()
                },
            );
            if let Some(href) = run["link"].as_str() {
                node = InlineNode::Link(InlineLink {
                    id: index.to_string(),
                    href: Some(href.to_owned()),
                    accessible_name: None,
                    children: vec![node],
                });
                if run["nested"] == true {
                    node = InlineNode::Group(vec![node]);
                }
            }
            node
        });
    page.body
        .configure(
            ctx,
            &theme,
            Some(page.description.prose_context()),
            InlineContent::new(nodes).unwrap(),
            TextLinkEvents::new(|_, _| Ok(())),
            page.body.id(),
        )
        .unwrap();
}
#[test]
fn focusing_clipped_links_matches_the_browser_and_reuses_prepared_glyphs() {
    let source: Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/inline-description-cases.json"
    ))
    .unwrap();
    let expected: Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/inline-focus-browser.json"
    ))
    .unwrap();
    assert_eq!(
        expected["case_sha256"].as_str().unwrap(),
        format!(
            "{:x}",
            Sha256::digest(include_bytes!(
                "../../../../tests/fixtures/inline-description-cases.json"
            ))
        )
    );
    let mut failures = Vec::new();
    for case in expected["reports"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["scale"] == 1)
    {
        with_build_context(|ctx| {
            let spec = source
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["name"] == case["name"])
                .unwrap();
            let mut page = Page::build(ctx).unwrap();
            configure(&mut page, ctx, spec);
            settled_semantic_snapshot(page.as_mut(), ctx, (760., 540.)).unwrap();
            let pointers: Vec<_> = page
                .body
                .text
                .get_buffer()
                .layout_runs()
                .map(|r| r.glyphs.as_ptr())
                .collect();
            page.body.text.get_buffer_mut().set_redraw(false);
            for (index, phase) in case["phases"]
                .as_array()
                .unwrap()
                .iter()
                .skip(1)
                .enumerate()
            {
                focus(&page, index);
                settled_semantic_snapshot(page.as_mut(), ctx, (760., 540.)).unwrap();
                let actual = page.description.get_base().world_transform().as_coeffs()[5]
                    - page.body.text.get_base().world_transform().as_coeffs()[5];
                let wanted = phase["state"]["scroll"].as_f64().unwrap();
                if (actual - wanted).abs() > 0.03 {
                    failures.push(format!(
                        "{} tab{index}: native {actual}, browser {wanted}",
                        case["name"]
                    ));
                }
                assert_eq!(
                    pointers,
                    page.body
                        .text
                        .get_buffer()
                        .layout_runs()
                        .map(|r| r.glyphs.as_ptr())
                        .collect::<Vec<_>>()
                );
                assert!(!page.body.text.get_buffer().redraw());
            }
        });
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn focus(page: &Page, index: usize) {
    page.body.owner.as_ref().unwrap().focused(
        page.body.anchors[index].spec.as_ref().unwrap().metadata,
        gfx_ui::interaction::component_event::FocusOrigin::KeyboardNavigation { reverse: false },
    );
    for (n, anchor) in page.body.anchors.iter().enumerate() {
        let mut state = anchor.control.state.get_val();
        state.focused = n == index;
        anchor.control.state.set(state);
    }
}
fn links_case() -> Value {
    let cases: Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/inline-description-cases.json"
    ))
    .unwrap();
    cases
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "links")
        .unwrap()
        .clone()
}
#[test]
fn a_larger_explicit_viewport_clears_old_scroll_without_reshaping() {
    with_build_context(|ctx| {
        let mut page = Page::build(ctx).unwrap();
        configure(&mut page, ctx, &links_case());
        settled_semantic_snapshot(page.as_mut(), ctx, (760., 540.)).unwrap();
        focus(&page, 2);
        settled_semantic_snapshot(page.as_mut(), ctx, (760., 540.)).unwrap();
        assert!(page.body.scroll.transform.get_val() != Affine::IDENTITY);
        let pointers: Vec<_> = page
            .body
            .text
            .get_buffer()
            .layout_runs()
            .map(|r| r.glyphs.as_ptr())
            .collect();
        page.body.text.get_buffer_mut().set_redraw(false);
        page.description.height(px(120.)).pad_bottom(px(10.));
        settled_semantic_snapshot(page.as_mut(), ctx, (760., 540.)).unwrap();
        assert_eq!(page.body.scroll.transform.get_val(), Affine::IDENTITY);
        assert_eq!(
            pointers,
            page.body
                .text
                .get_buffer()
                .layout_runs()
                .map(|r| r.glyphs.as_ptr())
                .collect::<Vec<_>>()
        );
        assert!(!page.body.text.get_buffer().redraw());
    });
}
#[test]
fn reveal_follows_the_viewport_axis_through_rotated_content_and_settles_without_drift() {
    with_build_context(|ctx| {
        let mut page = Page::build(ctx).unwrap();
        configure(&mut page, ctx, &links_case());
        page.root
            .translate(Affine::translate((30., 40.)) * Affine::rotate(0.1) * Affine::scale(1.25));
        page.body.root.translate(Affine::rotate(0.2));
        settled_semantic_snapshot(page.as_mut(), ctx, (760., 540.)).unwrap();
        let origin = gfx_ui::lib::peniko::kurbo::Point::ORIGIN;
        let before = page.body.text.get_base().world_transform() * origin;
        let owner = page.description.get_base().world_transform();
        focus(&page, 2);
        settled_semantic_snapshot(page.as_mut(), ctx, (760., 540.)).unwrap();
        let after = page.body.text.get_base().world_transform() * origin;
        let local = owner.inverse() * after - owner.inverse() * before;
        assert!(local.x.abs() < 0.001);
        assert!(local.y < 0.);
        let transform = page.body.scroll.transform.get_val();
        for _ in 0..6 {
            settled_semantic_snapshot(page.as_mut(), ctx, (760., 540.)).unwrap();
            assert_eq!(page.body.scroll.transform.get_val(), transform);
        }
    });
}

#[test]
fn programmatic_focus_without_a_keyboard_affordance_reveals_the_same_prepared_source() {
    let cases: Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/inline-description-cases.json"
    ))
    .unwrap();
    let oracle: Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/inline-modality-browser.json"
    ))
    .unwrap();
    assert_eq!(
        oracle["case_sha256"].as_str().unwrap(),
        format!(
            "{:x}",
            Sha256::digest(include_bytes!(
                "../../../../tests/fixtures/inline-description-cases.json"
            ))
        )
    );
    for observation in oracle["reports"].as_array().unwrap().iter().filter(|r| {
        r["style"] == "nova" && r["mode"] == "light" && r["action"] == "programmatic-hidden"
    }) {
        with_build_context(|ctx| {
            let mut page = Page::build(ctx).unwrap();
            let spec = cases
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["name"] == observation["name"])
                .unwrap();
            configure(&mut page, ctx, spec);
            settled_semantic_snapshot(page.as_mut(), ctx, (760., 540.)).unwrap();
            let pointers: Vec<_> = page
                .body
                .text
                .get_buffer()
                .layout_runs()
                .map(|r| r.glyphs.as_ptr())
                .collect();
            page.body.text.get_buffer_mut().set_redraw(false);
            let index = observation["index"].as_u64().unwrap() as usize;
            let metadata = page.body.anchors[index].spec.as_ref().unwrap().metadata;
            page.body.owner.as_ref().unwrap().focused(
                metadata,
                gfx_ui::interaction::component_event::FocusOrigin::Programmatic,
            );
            settled_semantic_snapshot(page.as_mut(), ctx, (760., 540.)).unwrap();
            let scroll = page.description.get_base().world_transform().as_coeffs()[5]
                - page.body.text.get_base().world_transform().as_coeffs()[5];
            assert!(
                (scroll
                    - observation["phases"][1]["state"]["scroll"]
                        .as_f64()
                        .unwrap())
                .abs()
                    < 0.03,
                "{}",
                observation["name"]
            );
            assert!(
                page.body
                    .anchors
                    .iter()
                    .all(|a| !a.control.state.get_val().focused)
            );
            assert_eq!(
                pointers,
                page.body
                    .text
                    .get_buffer()
                    .layout_runs()
                    .map(|r| r.glyphs.as_ptr())
                    .collect::<Vec<_>>()
            );
            assert!(!page.body.text.get_buffer().redraw());
        });
    }
}
#[test]
fn focus_reveal_tracks_native_origin_and_does_not_let_a_stale_blur_clear_the_new_owner() {
    use gfx_ui::interaction::component_event::FocusOrigin;
    with_build_context(|ctx| {
        let mut page = Page::build(ctx).unwrap();
        configure(&mut page, ctx, &links_case());
        let owner = page.body.owner.as_ref().unwrap();
        let clone = owner.clone();
        for origin in [
            FocusOrigin::Programmatic,
            FocusOrigin::ScopeEntry,
            FocusOrigin::Restoration,
            FocusOrigin::KeyboardNavigation { reverse: true },
        ] {
            owner.focused(1, origin);
            assert_eq!(clone.reveal_target(), Some(1));
            clone.focused(2, origin);
            assert!(!owner.blurred(1));
            assert_eq!(owner.reveal_target(), Some(2));
            assert!(owner.blurred(2));
            assert_eq!(clone.reveal_target(), None);
        }
        owner.focused(1, FocusOrigin::Programmatic);
        assert!(clone.focused(2, FocusOrigin::Pointer));
        assert_eq!(owner.reveal_target(), None);
    });
}
