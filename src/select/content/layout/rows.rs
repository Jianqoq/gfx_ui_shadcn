//! Scroll geometry uses intrinsic layout offsets, independent of popup paint and viewport transforms.
use crate::select::scroll::Row;
use gfx_ui::{ids::ElementId, layout::LayoutTree};

pub(super) fn measure(
    tree: &LayoutTree,
    body: ElementId,
    item: ElementId,
) -> anyhow::Result<Option<Row>> {
    let item_node = tree.node(item)?;
    let height = f64::from(item_node.layout().size.height);
    let mut top = 0.;
    for node in item_node.ancestors() {
        if node.id() == body {
            return Ok(Some(Row {
                id: item,
                top,
                height,
            }));
        }
        top += f64::from(node.layout().location.y);
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::{
        build::Widget,
        elements::Rect,
        layout::StyleExt,
        lib::peniko::kurbo::Affine,
        macros::component,
        prelude::*,
        testing::{semantic_snapshot, with_build_context},
        var::StateCell,
    };
    #[component(hierarchy:root {body {group {item}} sibling})]
    struct Host {
        #[child]
        root: Rect,
        #[child]
        #[view_transform]
        body: Rect,
        #[child]
        group: Rect,
        #[child]
        item: Rect,
        #[child]
        sibling: Rect,
    }
    #[test]
    fn row_offsets_and_height_do_not_inherit_popup_zoom_or_scrolling() {
        with_build_context(|ctx| {
            let mut host = Host::build(ctx).unwrap();
            host.width(px(500.)).height(px(500.));
            host.body
                .position(absolute())
                .inset_top(px(100.))
                .width(px(220.))
                .height(px(200.))
                .flex_direction(flex_column());
            host.group.pad_top(px(28.)).flex_direction(flex_column());
            host.item.height(px(28.)).flex_shrink(0.);
            let transform = StateCell::new(Affine::IDENTITY);
            host.body.translate(&transform);
            for matrix in [
                Affine::IDENTITY,
                Affine::scale(0.95),
                Affine::translate((0., -1437.)) * Affine::scale(1.25),
            ] {
                transform.set(matrix);
                semantic_snapshot(host.as_mut(), ctx, (500., 500.)).unwrap();
                let row = measure(ctx.tree, host.body.id(), host.item.id())
                    .unwrap()
                    .unwrap();
                assert_eq!((row.id, row.top, row.height), (host.item.id(), 28., 28.));
            }
            assert!(
                measure(ctx.tree, host.body.id(), host.sibling.id())
                    .unwrap()
                    .is_none()
            );
            assert!(measure(ctx.tree, host.body.id(), ElementId::new(999)).is_err());
        });
    }
}
