use super::{frames, *};
use gfx_ui_shadcn::{
    data::{Attributes, DataAttributes},
    gfx_ui::{
        elements::{DynChildren, Rect},
        lib::taffy::LengthPercentageAuto,
        prelude::px,
        var::State,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
};

#[test]
fn source_children_overlap_toward_the_inline_end_in_both_directions() {
    with_build_context(|ctx| {
        let mut view = LayoutDirectionProvider::<DynChildren>::build(ctx).unwrap();
        let direction = StateCell::new(LayoutDirection::Ltr);
        let wrapper_direction = StateCell::new(LayoutDirection::Ltr);
        view.configure(ctx, &direction).unwrap();
        view.root.width(px(140.)).height(px(48.));
        let flow = wrapper_direction.clone();
        view.root
            .handle()
            .push_with::<AvatarGroup, _>(move |group, ctx| {
                group.configure(ctx, &Theme::default())?;
                group.width(px(140.)).height(px(48.));
                let children = group.root.handle();
                children
                    .push_with::<Avatar, _>(|avatar, ctx| {
                        avatar.configure(ctx, &Theme::default(), AvatarProps::default())?;
                        avatar.automation_id("first");
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                children
                    .push_with::<LayoutDirectionProvider<DynChildren>, _>(move |wrapper, ctx| {
                        wrapper.configure(ctx, &flow)?;
                        wrapper.automation_id("wrapper");
                        wrapper
                            .root
                            .handle()
                            .push_with::<Avatar, _>(|avatar, ctx| {
                                avatar.configure(ctx, &Theme::default(), AvatarProps::default())
                            })
                            .map_err(anyhow::Error::from)?;
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                children
                    .push_with::<AvatarGroupCount, _>(|count, ctx| {
                        count.configure(ctx, &Theme::default())?;
                        count.automation_id("count");
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            })
            .unwrap();

        // Official Base source: each non-last element contributes -8px, including
        // the ordinary wrapper. A local direction changes the physical side on that child.
        let mut mounted = None;
        for (flow, local_flow, expected) in [
            (LayoutDirection::Ltr, LayoutDirection::Ltr, [0., 24., 48.]),
            (LayoutDirection::Rtl, LayoutDirection::Rtl, [108., 84., 60.]),
            (LayoutDirection::Rtl, LayoutDirection::Ltr, [108., 92., 60.]),
            (LayoutDirection::Ltr, LayoutDirection::Ltr, [0., 24., 48.]),
        ] {
            direction.set(flow);
            wrapper_direction.set(local_flow);
            let snapshot = frames::idle(view.as_mut(), ctx, (140., 48.)).unwrap();
            let nodes = ["first", "wrapper", "count"]
                .map(|name| snapshot.unique_node_by_automation_id(name).unwrap());
            assert_eq!(
                nodes.map(|node| node.bounds.x),
                expected,
                "{flow:?}/{local_flow:?}"
            );
            let ids = nodes.map(|node| node.id);
            assert_eq!(*mounted.get_or_insert(ids), ids);
        }
    });
}

#[test]
fn hidden_last_child_still_participates_until_removed_and_explicit_zero_wins() {
    with_build_context(|ctx| {
        let mut group = AvatarGroup::build(ctx).unwrap();
        group.configure(ctx, &Theme::default()).unwrap();
        group.width(px(140.)).height(px(48.));
        let children = group.root.handle();
        children
            .push_with::<Rect, _>(|child, _| {
                child.width(px(32.)).margin_right(px(0.));
                Ok(())
            })
            .unwrap();
        let mounted = Rc::new(Cell::new(None));
        let output = mounted.clone();
        children
            .push_with::<Rect, _>(move |child, _| {
                child.width(px(32.)).automation_id("middle");
                output.set(Some(child.id()));
                Ok(())
            })
            .unwrap();
        let (hidden, _) = children
            .push_with::<Rect, _>(|child, _| {
                child.width(px(32.)).visible(false);
                Ok(())
            })
            .unwrap();
        let snapshot = frames::idle(group.as_mut(), ctx, (140., 48.)).unwrap();
        let id = mounted.get().unwrap();
        let middle = snapshot.unique_node_by_automation_id("middle").unwrap();
        assert_eq!(middle.bounds.x, 32.);
        assert_eq!(
            ctx.tree.taffy_style(id).unwrap().margin.right,
            LengthPercentageAuto::length(-8.)
        );
        children.remove(hidden).unwrap();
        frames::idle(group.as_mut(), ctx, (140., 48.)).unwrap();
        assert_eq!(
            ctx.tree.taffy_style(id).unwrap().margin.right,
            LengthPercentageAuto::length(0.)
        );
    });
}

#[test]
fn group_count_matches_live_size_attributes_on_ordinary_descendants() {
    with_build_context(|ctx| {
        let mut group = AvatarGroup::build(ctx).unwrap();
        group.configure(ctx, &Theme::default()).unwrap();
        let size = State::new(Attributes::default().with("size", "lg"));
        let input = size.clone();
        group
            .root
            .handle()
            .push_with::<DataAttributes<DynChildren>, _>(move |wrapper, ctx| {
                wrapper.configure(ctx, &input)?;
                wrapper
                    .root
                    .handle()
                    .push_with::<Avatar, _>(|avatar, ctx| {
                        avatar.configure(ctx, &Theme::default(), AvatarProps::default())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            })
            .unwrap();
        group
            .root
            .handle()
            .push_with::<AvatarGroupCount, _>(|count, ctx| {
                count.configure(ctx, &Theme::default())?;
                count.automation_id("count");
                Ok(())
            })
            .unwrap();

        for (attribute, expected) in [("lg", 40.), ("sm", 24.), ("default", 32.)] {
            size.set(Attributes::default().with("size", attribute));
            let snapshot = frames::idle(group.as_mut(), ctx, (140., 48.)).unwrap();
            let count = snapshot.unique_node_by_automation_id("count").unwrap();
            assert_eq!(count.bounds.width, expected, "{attribute}");
        }
    });
}

#[test]
fn authored_avatar_size_overrides_and_removal_reach_count_and_avatar() {
    with_build_context(|ctx| {
        let mut group = AvatarGroup::build(ctx).unwrap();
        group.configure(ctx, &Theme::default()).unwrap();
        let size = State::new(Attributes::default().with("size", "sm"));
        let input = size.clone();
        let children = group.root.handle();
        children
            .push_with::<DataAttributes<Avatar>, _>(move |avatar, ctx| {
                avatar.root.configure(
                    ctx,
                    &Theme::default(),
                    AvatarProps {
                        size: AvatarSize::Lg,
                        ..AvatarProps::default()
                    },
                )?;
                avatar.automation_id("avatar");
                avatar.configure(ctx, &input)?;
                Ok(())
            })
            .unwrap();
        children
            .push_with::<AvatarGroupCount, _>(|count, ctx| {
                count.configure(ctx, &Theme::default())?;
                count.automation_id("count");
                Ok(())
            })
            .unwrap();
        for (attribute, expected) in [
            (Attributes::default().with("size", "sm"), 24.),
            (Attributes::default().without("size"), 32.),
            (Attributes::default(), 40.),
        ] {
            size.set(attribute);
            let snapshot = frames::idle(group.as_mut(), ctx, (140., 48.)).unwrap();
            for part in ["avatar", "count"] {
                let node = snapshot.unique_node_by_automation_id(part).unwrap();
                assert_eq!(node.bounds.width, expected, "{part}");
            }
        }
    });
}
