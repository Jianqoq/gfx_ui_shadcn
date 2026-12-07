use super::{frames, *};
use gfx_ui_shadcn::gfx_ui::{
    build::BuildContext,
    elements::{DynChildren, Svg},
    errors::Result,
    prelude::px,
    semantics::AutomationSnapshot,
};

const ICON: &str = r#"<svg width="16" height="16" viewBox="0 0 16 16"><path d="M4 8h8M8 4v8" stroke="currentColor" stroke-width="2"/></svg>"#;

fn width(snapshot: &AutomationSnapshot, name: &str) -> Option<f32> {
    snapshot
        .unique_node_by_automation_id(name)
        .map(|node| node.bounds.width)
}

fn badge_content(badge: &mut AvatarBadge, ctx: &mut BuildContext<'_>, wrap: bool) -> Result<()> {
    badge.configure(ctx, &Theme::default())?;
    badge.automation_id("badge");
    if wrap {
        badge
            .root
            .handle()
            .push_with::<DynChildren, _>(|wrapper, _| mount_icon(wrapper))
            .map_err(anyhow::Error::from)?;
    } else {
        mount_icon(&badge.root)?;
    }
    Ok(())
}

fn mount_icon(parent: &DynChildren) -> Result<()> {
    parent
        .handle()
        .push_with::<Svg, _>(|svg, _| {
            svg.data(ICON)?;
            svg.automation_id("icon");
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    Ok(())
}

#[test]
fn a_detached_badge_sizes_to_its_own_native_svg() {
    for wrap in [false, true] {
        with_build_context(|ctx| {
            let mut root = DynChildren::build(ctx).unwrap();
            root.width(px(80.0)).height(px(80.0));
            root.handle()
                .push_with::<AvatarBadge, _>(move |badge, ctx| badge_content(badge, ctx, wrap))
                .unwrap();
            let scene = frames::idle(root.as_mut(), ctx, (80.0, 80.0)).unwrap();
            assert_eq!(width(&scene, "badge"), Some(16.0));
            assert_eq!(width(&scene, "icon"), Some(16.0));
        });
    }
}

#[test]
fn nested_avatars_apply_all_matching_badge_selectors_to_direct_svg_only() {
    use AvatarSize::{Default, Lg, Sm};
    for wrap in [false, true] {
        with_build_context(|ctx| {
            let mut outer = Avatar::build(ctx).unwrap();
            let outer_size = StateCell::new(Default);
            let inner_size = StateCell::new(Default);
            let live = inner_size.clone();
            outer
                .configure(
                    ctx,
                    &Theme::default(),
                    AvatarProps {
                        size_source: Some(&outer_size),
                        ..AvatarProps::default()
                    },
                )
                .unwrap();
            outer
                .handle()
                .push_with::<Avatar, _>(move |inner, ctx| {
                    inner.configure(
                        ctx,
                        &Theme::default(),
                        AvatarProps {
                            size_source: Some(&live),
                            ..AvatarProps::default()
                        },
                    )?;
                    inner
                        .handle()
                        .push_with::<AvatarBadge, _>(move |badge, ctx| {
                            badge_content(badge, ctx, wrap)
                        })
                        .map_err(anyhow::Error::from)?;
                    Ok(())
                })
                .unwrap();
            let mut icon_id = None;
            for (outside, inside, badge_width) in [
                (Default, Default, 10.0),
                (Default, Sm, 8.0),
                (Default, Lg, 12.0),
                (Sm, Default, 8.0),
                (Sm, Sm, 8.0),
                (Sm, Lg, 8.0),
                (Lg, Default, 12.0),
                (Lg, Sm, 8.0),
                (Lg, Lg, 12.0),
            ] {
                outer_size.set(outside);
                inner_size.set(inside);
                let scene = frames::idle(outer.as_mut(), ctx, (80.0, 80.0)).unwrap();
                assert_eq!(
                    width(&scene, "badge"),
                    Some(badge_width),
                    "{outside:?}/{inside:?}"
                );
                let expected = if wrap {
                    Some(16.0)
                } else {
                    (badge_width != 8.0).then_some(8.0)
                };
                assert_eq!(width(&scene, "icon"), expected, "{outside:?}/{inside:?}");
                if let Some(icon) = scene.unique_node_by_automation_id("icon") {
                    assert_eq!(*icon_id.get_or_insert(icon.id), icon.id);
                }
            }
        });
    }
}

#[test]
fn group_count_sizes_native_svg_children_without_resizing_wrapped_content() {
    for wrap in [false, true] {
        with_build_context(|ctx| {
            let mut group = AvatarGroup::build(ctx).unwrap();
            group.configure(ctx, &Theme::default()).unwrap();
            let size = StateCell::new(AvatarSize::Default);
            let live = size.clone();
            group
                .root
                .handle()
                .push_with::<Avatar, _>(move |avatar, ctx| {
                    avatar.configure(
                        ctx,
                        &Theme::default(),
                        AvatarProps {
                            size_source: Some(&live),
                            ..AvatarProps::default()
                        },
                    )
                })
                .unwrap();
            group
                .root
                .handle()
                .push_with::<AvatarGroupCount, _>(move |count, ctx| {
                    count.configure(ctx, &Theme::default())?;
                    count.automation_id("count");
                    if wrap {
                        count
                            .root
                            .handle()
                            .push_with::<DynChildren, _>(|wrapper, _| mount_icon(wrapper))
                            .map_err(anyhow::Error::from)?;
                    } else {
                        mount_icon(&count.root)?;
                    }
                    Ok(())
                })
                .unwrap();
            for (next, icon) in [
                (AvatarSize::Default, 16.0),
                (AvatarSize::Sm, 12.0),
                (AvatarSize::Lg, 20.0),
            ] {
                size.set(next);
                let scene = frames::idle(group.as_mut(), ctx, (100.0, 100.0)).unwrap();
                assert_eq!(width(&scene, "count"), Some(next.pixels()));
                assert_eq!(width(&scene, "icon"), Some(if wrap { 16.0 } else { icon }));
            }
        });
    }
}
