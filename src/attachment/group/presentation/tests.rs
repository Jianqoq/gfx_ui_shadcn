use super::super::*;
use crate::{
    data::{Attributes, DataAttributes},
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
};
use gfx_ui::{
    elements::Rect as Surface, lib::taffy::LengthPercentageAuto, testing::with_build_context,
};

#[component(hierarchy:root {group})]
struct Scene {
    #[child]
    root: LayoutDirectionProvider<Surface>,
    #[child]
    group: AttachmentGroup,
}

#[test]
fn translated_and_scaled_focus_boxes_reveal_in_both_inline_directions() {
    for rtl in [false, true] {
        with_build_context(|ctx| {
            let mut scene = Scene::build(ctx).unwrap();
            scene
                .root
                .configure(
                    ctx,
                    if rtl {
                        LayoutDirection::Rtl
                    } else {
                        LayoutDirection::Ltr
                    },
                )
                .unwrap();
            scene
                .root
                .root
                .width(px(500.))
                .height(px(120.))
                .align_items(align_start());
            scene.group.configure(ctx).unwrap();
            scene.group.width(px(220.));
            let offset = if rtl { -230. } else { 230. };
            let host = scene.group.inner.content.handle();
            for index in 0..3 {
                host.push_with::<DataAttributes<DynChildren>, _>(move |item, ctx| {
                    item.configure(
                        ctx,
                        &State::new(Attributes::default().with("slot", "attachment")),
                    )?;
                    item.root.width(px(200.)).height(px(42.));
                    if index == 0 {
                        item.root
                            .handle()
                            .push_with::<Surface, _>(move |button, _| {
                                button
                                    .width(px(40.))
                                    .height(px(24.))
                                    .position(absolute())
                                    .inset_top(px(6.));
                                let absent = LengthPercentageAuto::auto();
                                let present = LengthPercentageAuto::length(20.);
                                let (left, right) = if rtl {
                                    (absent, present)
                                } else {
                                    (present, absent)
                                };
                                button.inset_left(left).inset_right(right);
                                // Scale at the center of the same local border box as the CSS transform.
                                let transform = Affine::translate((offset, 0.))
                                    * Affine::translate((20., 12.))
                                    * Affine::scale_non_uniform(1.5, 1.)
                                    * Affine::translate((-20., -12.));
                                button.translate(transform);
                                Ok(())
                            })
                            .map_err(anyhow::Error::from)?;
                    }
                    Ok(())
                })
                .unwrap();
            }
            crate::test_frames::idle(scene.as_mut(), ctx, (500., 120.)).unwrap();
            let content = scene.group.inner.content.id();
            let first = ctx.tree.children(content).unwrap()[0];
            let target = ctx.tree.children(first).unwrap()[0];
            let group = &scene.group;
            let space = InlineSpace {
                origin: ctx.tree.layout(group.inner.frame.id()).unwrap().location.x
                    + ctx.tree.layout(content).unwrap().location.x,
                left: 0.,
                right: 220.,
                rtl,
            };
            assert_eq!(group.max_scroll_offset(), 404.);
            assert_eq!(group.scroll_offset(), 0.);
            let bounds = group
                .presentation
                .borrow()
                .border_bounds_in(target, content)
                .unwrap();
            let (start, end) = space.span(bounds).unwrap();
            assert_eq!((start, end), (240., 300.));
            assert!(group.scroll.reveal_focus(start, end, space.width()));
            assert_eq!(group.scroll_offset(), 208.);
            crate::test_frames::idle(scene.as_mut(), ctx, (500., 120.)).unwrap();
            let new = scene
                .group
                .presentation
                .borrow()
                .border_bounds_in(target, content)
                .unwrap();
            assert_eq!(space.span(new), Some((240., 300.)));
        });
    }
}

#[test]
fn transformed_items_contribute_snap_positions_and_unclipped_scroll_overflow() {
    with_build_context(|ctx| {
        let mut group = AttachmentGroup::build(ctx).unwrap();
        group.configure(ctx).unwrap();
        group.width(px(220.));
        for (index, dx) in [230., 0., 120.].into_iter().enumerate() {
            group
                .inner
                .content
                .handle()
                .push_with::<DataAttributes<Surface>, _>(move |item, ctx| {
                    item.configure(
                        ctx,
                        &State::new(Attributes::default().with("slot", "attachment")),
                    )?;
                    item.root.width(px(200.)).height(px(42.));
                    if index != 1 {
                        item.root.translate(Affine::translate((dx, 0.)));
                    }
                    Ok(())
                })
                .unwrap();
        }
        crate::test_frames::idle(group.as_mut(), ctx, (500., 120.)).unwrap();
        assert_eq!(group.max_scroll_offset(), 524.);
        assert_eq!(group.scroll_offset(), 208.);
        group.scroll_to(900.).unwrap();
        assert_eq!(group.scroll_offset(), 524.);
    });
}
