#[path = "../examples/support/card_inline_widgets.rs"]
mod fixture;

use fixture::InlineCard;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        layout::StyleExt,
        prelude::px,
        testing::{settled_semantic_snapshot, with_build_context},
    },
    layout_direction::LayoutDirection,
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};

#[test]
fn card_objects_take_their_natural_widths_and_reflow_without_replacing_widgets() {
    for style in [Style::Nova, Style::Vega] {
        for direction in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
            with_build_context(|ctx| {
                ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
                let mut card = InlineCard::build(ctx).unwrap();
                card.configure(ctx, &Theme::new(Mode::Light, style), direction, false)
                    .unwrap();
                card.root.width(px(308.));
                let wide = settled_semantic_snapshot(card.as_mut(), ctx, (350., 320.)).unwrap();
                card.root.width(px(170.));
                let narrow = settled_semantic_snapshot(card.as_mut(), ctx, (350., 320.)).unwrap();

                for id in ["badge", "apply"] {
                    let former = wide.unique_node_by_automation_id(id).unwrap();
                    let later = narrow.unique_node_by_automation_id(id).unwrap();
                    assert_eq!(former.id, later.id);
                    assert_eq!(former.bounds.width, later.bounds.width);
                    assert!(former.bounds.width > 25.);
                    assert!(
                        later.bounds.y > former.bounds.y,
                        "{style:?}/{direction:?} {id} {:?} -> {:?}",
                        former.bounds,
                        later.bounds
                    );
                    if id == "apply" {
                        assert!(later.focusable && later.invokable && later.visible);
                    }
                }
                let heading = |snapshot: &gfx_ui_shadcn::gfx_ui::semantics::AutomationSnapshot| {
                    snapshot
                        .unique_node_by_automation_id("title")
                        .unwrap()
                        .bounds
                        .height
                };
                assert!(heading(&narrow) > heading(&wide));
            });
        }
    }
}
