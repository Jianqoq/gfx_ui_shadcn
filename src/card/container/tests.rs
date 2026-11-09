//! Test published container widths independently of native window layout callbacks.
use super::*;
use crate::dialog::DialogPortal;
use gfx_ui::{elements::Rect, macros::component, testing::with_build_context};
#[component(hierarchy:root {owner {surface}})]
struct Host {
    #[child]
    root: Rect,
    #[child]
    owner: Rect,
    #[child]
    surface: DialogPortal<Rect>,
}
#[test]
fn published_named_container_widths_stop_at_physical_portals_but_inner_containers_win() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        let outer = HeaderContainer::new(ctx, host.root.as_mut()).unwrap();
        outer.0.value().set(InlineSize(Some(320_f32.to_bits())));
        let outside = use_card_header_inline_size(ctx, host.owner.as_ref()).unwrap();
        let inside = use_card_header_inline_size(ctx, host.surface.content.as_ref()).unwrap();
        assert_eq!(outside.source().get_val(), Some(320.));
        assert_eq!(inside.source().get_val(), None);
        let inner = HeaderContainer::new(ctx, host.surface.surface.as_mut()).unwrap();
        inner.0.value().set(InlineSize(Some(160_f32.to_bits())));
        inside.prepare(ctx).unwrap();
        assert_eq!(inside.source().get_val(), Some(160.));
        outer.0.value().set(InlineSize(Some(480_f32.to_bits())));
        assert_eq!(outside.source().get_val(), Some(480.));
        assert_eq!(inside.source().get_val(), Some(160.));
        drop(inner);
        inside.prepare(ctx).unwrap();
        assert_eq!(inside.source().get_val(), None);
    });
}
