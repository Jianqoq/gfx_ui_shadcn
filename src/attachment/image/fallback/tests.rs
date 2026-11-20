use super::*;
use crate::layout_direction::{LayoutDirection, LayoutDirectionProvider};
use gfx_ui::{
    testing::{semantic_snapshot, with_build_context},
    text::Family,
    var::StateCell,
};

#[component(hierarchy:host {fallback})]
struct Fixture {
    #[child]
    host: LayoutDirectionProvider<Rect>,
    #[child]
    fallback: ImageFallback,
}

#[test]
fn mounted_text_flows_below_the_marker_when_direction_or_alt_changes() {
    with_build_context(|ctx| {
        ctx.font_system
            .db_mut()
            .load_font_data(include_bytes!("../../../../assets/Inter.ttf").to_vec());
        let mut fixture = Fixture::build(ctx).unwrap();
        let direction = StateCell::new(LayoutDirection::Ltr);
        fixture.host.configure(ctx, &direction).unwrap();
        fixture.host.root.width(px(102.));
        fixture
            .fallback
            .label
            .family(Family::Name("Inter"))
            .font_size(14.)
            .line_height(20.);
        fixture.fallback.set_cover(true);
        fixture.fallback.set_alt(Some("Blue   attachment"));
        fixture.fallback.visible(true);
        let id = fixture.fallback.id();
        let marker = fixture.fallback.marker.id();
        let outline = fixture.fallback.outline.id();
        for flow in [
            LayoutDirection::Ltr,
            LayoutDirection::Rtl,
            LayoutDirection::Ltr,
        ] {
            direction.set(flow);
            semantic_snapshot(fixture.as_mut(), ctx, (150., 130.)).unwrap();
            let box_layout = *ctx.tree.layout(marker).unwrap();
            assert_eq!([box_layout.size.width, box_layout.size.height], [16., 16.]);
            assert_eq!(box_layout.location.x, if flow.is_rtl() { 86. } else { 0. });
            assert_eq!(box_layout.location.y, 0.);
            assert!(!fixture.fallback.outline.is_visible());
            let actual = fixture
                .fallback
                .label
                .with_prepared_layout(|view| {
                    view.runs()
                        .map(|run| {
                            let left = run
                                .glyphs
                                .iter()
                                .map(|glyph| glyph.x)
                                .fold(f32::INFINITY, f32::min);
                            let right = run
                                .glyphs
                                .iter()
                                .map(|glyph| glyph.x + glyph.w)
                                .fold(f32::NEG_INFINITY, f32::max);
                            (left, right, run.line_top)
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap();
            assert_eq!(actual.len(), 2, "{actual:?}");
            assert_eq!([actual[0].2, actual[1].2], [0., 20.]);
            if flow.is_rtl() {
                assert!((actual[0].1 - 86.).abs() < 0.01);
                assert!((actual[1].1 - 102.).abs() < 0.01);
            } else {
                assert_eq!([actual[0].0, actual[1].0], [16., 0.]);
            }
            assert_eq!(fixture.fallback.id(), id);
        }

        for alt in [Some(""), None] {
            fixture.fallback.set_alt(alt);
            semantic_snapshot(fixture.as_mut(), ctx, (150., 130.)).unwrap();
            assert!(fixture.fallback.outline.is_visible());
            assert!(!fixture.fallback.label.is_visible());
            let box_layout = *ctx.tree.layout(marker).unwrap();
            assert_eq!([box_layout.location.x, box_layout.location.y], [2., 2.]);
            let panel = ctx.tree.layout(outline).unwrap();
            assert_eq!([panel.size.width, panel.size.height], [102., 20.]);
        }
        fixture.fallback.set_cover(false);
        fixture.fallback.set_alt(Some(""));
        semantic_snapshot(fixture.as_mut(), ctx, (150., 130.)).unwrap();
        assert!(!fixture.fallback.marker.is_visible());
        assert!(!fixture.fallback.outline.is_visible());
    });
}
