use gfx_ui_shadcn::{
    avatar::*,
    gfx_ui::{
        build::Widget, elements::Text, layout::StyleExt, semantics::SemanticRole,
        testing::with_build_context, utils::brush::ImageBrush, var::StateCell,
    },
    theme::Theme,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
#[path = "support/frames.rs"]
mod frames;
#[path = "avatar/group_layout.rs"]
mod group_layout;
#[path = "avatar/render.rs"]
mod render;
#[path = "avatar/scope.rs"]
mod scope;
fn fallback(avatar: &Avatar, theme: &Theme, count: Rc<Cell<usize>>) {
    let context = avatar.context();
    let theme = theme.clone();
    avatar
        .handle()
        .push_with::<AvatarFallback, _>(move |v, ctx| {
            v.configure(
                ctx,
                &context,
                &theme,
                AvatarFallbackProps {
                    automation_id: Some("fallback"),
                    ..Default::default()
                },
                move |body, _| {
                    count.set(count.get() + 1);
                    body.handle()
                        .push_with::<Text, _>(|t, _| {
                            t.text("AL".to_owned()).automation_id("initials");
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                    Ok(())
                },
            )
        })
        .unwrap();
}
fn image(avatar: &Avatar, state: &AvatarImageState) {
    let context = avatar.context();
    let state = state.clone();
    avatar
        .handle()
        .push_with::<AvatarImage, _>(move |v, ctx| {
            v.configure(
                ctx,
                &context,
                &state,
                AvatarImageProps {
                    alt: Some("Profile picture"),
                    automation_id: Some("image"),
                },
                AvatarImageEvents::default(),
            )
        })
        .unwrap();
}
#[test]
fn image_and_fallback_retain_source_lifetimes_instead_of_hiding_old_content() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut avatar = Avatar::build(ctx).unwrap();
        avatar
            .configure(ctx, &theme, AvatarProps::default())
            .unwrap();
        let source = AvatarImageState::default();
        let context = avatar.context();
        image(&avatar, &source);
        let mounts = Rc::new(Cell::new(0));
        fallback(&avatar, &theme, mounts.clone());
        let a = frames::idle(avatar.as_mut(), ctx, (100.0, 100.0)).unwrap();
        let initials = a.unique_node_by_automation_id("initials").unwrap();
        assert_eq!(initials.role, SemanticRole::Label);
        assert_eq!(initials.name.as_deref(), Some("AL"));
        assert_eq!(context.loading_status().unwrap(), ImageLoadingStatus::Error);
        assert_eq!(mounts.get(), 1);
        source.source.set(AvatarImageSource::Loading);
        frames::idle(avatar.as_mut(), ctx, (100.0, 100.0)).unwrap();
        assert_eq!(mounts.get(), 1);
        let brush = ImageBrush::from_rgba8(1, 1, vec![255, 0, 0, 255]).unwrap();
        source.source.set(AvatarImageSource::Ready(brush.clone()));
        let b = frames::idle(avatar.as_mut(), ctx, (100.0, 100.0)).unwrap();
        assert!(b.unique_node_by_automation_id("initials").is_none());
        let first = b.unique_node_by_automation_id("image").unwrap();
        assert_eq!(first.role, SemanticRole::Image);
        assert_eq!(first.name.as_deref(), Some("Profile picture"));
        let image_id = first.id;
        avatar
            .configure(
                ctx,
                &theme,
                AvatarProps {
                    size: AvatarSize::Lg,
                    ..Default::default()
                },
            )
            .unwrap();
        let c = frames::idle(avatar.as_mut(), ctx, (100.0, 100.0)).unwrap();
        assert_eq!(
            c.unique_node_by_automation_id("image").unwrap().id,
            image_id
        );
        assert_eq!(
            c.unique_node_by_automation_id("image")
                .unwrap()
                .bounds
                .width,
            40.0
        );
        source.source.set(AvatarImageSource::Error);
        let d = frames::idle(avatar.as_mut(), ctx, (100.0, 100.0)).unwrap();
        assert!(d.unique_node_by_automation_id("image").is_none());
        assert_eq!(mounts.get(), 2);
        source.source.set(AvatarImageSource::Ready(brush));
        let e = frames::idle(avatar.as_mut(), ctx, (100.0, 100.0)).unwrap();
        assert_ne!(
            e.unique_node_by_automation_id("image").unwrap().id,
            image_id
        );
        assert!(e.nodes.iter().all(|n| !n.focusable && !n.invokable));
    });
}
#[test]
fn a_retained_avatar_provider_retires_when_its_whole_window_drops() {
    let avatar = with_build_context(|ctx| Avatar::build(ctx).unwrap());
    assert!(avatar.context().loading_status().is_err());
}
#[test]
fn loading_callback_observes_previous_provider_status_and_rebinding_does_not_replay_unchanged_status()
 {
    with_build_context(|ctx| {
        let avatar = Avatar::build(ctx).unwrap();
        let context = avatar.context();
        let state = AvatarImageState::default();
        let mut image = AvatarImage::build(ctx).unwrap();
        let seen = Rc::new(RefCell::new(Vec::new()));
        let out = seen.clone();
        let provider = context.clone();
        image
            .configure(
                ctx,
                &context,
                &state,
                AvatarImageProps::default(),
                AvatarImageEvents::new(move |s| {
                    out.borrow_mut().push((s, provider.loading_status()?));
                    Ok(())
                }),
            )
            .unwrap();
        frames::idle(image.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert_eq!(
            *seen.borrow(),
            vec![(ImageLoadingStatus::Error, ImageLoadingStatus::Idle)]
        );
        let next = AvatarImageState::default();
        image
            .configure(
                ctx,
                &context,
                &next,
                AvatarImageProps::default(),
                AvatarImageEvents::new(|_| panic!("unchanged status must not replay")),
            )
            .unwrap();
        frames::idle(image.as_mut(), ctx, (32.0, 32.0)).unwrap();
        state.source.set(AvatarImageSource::Loading);
        frames::idle(image.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert_eq!(image.loading_status(), ImageLoadingStatus::Error);
    });
}
#[test]
fn group_count_observes_hidden_small_descendants_and_live_size_replacement() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut group = AvatarGroup::build(ctx).unwrap();
        group.configure(ctx, &theme).unwrap();
        let size = StateCell::new(AvatarSize::Sm);
        let live = size.clone();
        let t = theme.clone();
        group
            .root
            .handle()
            .push_with::<Avatar, _>(move |v, ctx| {
                v.configure(
                    ctx,
                    &t,
                    AvatarProps {
                        size_source: Some(&live),
                        ..Default::default()
                    },
                )?;
                v.visible(false);
                Ok(())
            })
            .unwrap();
        let t = theme.clone();
        group
            .root
            .handle()
            .push_with::<AvatarGroupCount, _>(move |v, ctx| {
                v.configure(ctx, &t)?;
                v.automation_id("count");
                Ok(())
            })
            .unwrap();
        let a = frames::idle(group.as_mut(), ctx, (200.0, 100.0)).unwrap();
        assert_eq!(
            a.unique_node_by_automation_id("count")
                .unwrap()
                .bounds
                .width,
            24.0
        );
        size.set(AvatarSize::Lg);
        let b = frames::idle(group.as_mut(), ctx, (200.0, 100.0)).unwrap();
        assert_eq!(
            b.unique_node_by_automation_id("count")
                .unwrap()
                .bounds
                .width,
            40.0
        );
    });
}
#[test]
fn failed_foreign_provider_configuration_keeps_existing_image_source() {
    let foreign = with_build_context(|ctx| Avatar::build(ctx).unwrap());
    with_build_context(|ctx| {
        let avatar = Avatar::build(ctx).unwrap();
        let state = AvatarImageState::default();
        let mut image = AvatarImage::build(ctx).unwrap();
        image
            .configure(
                ctx,
                &avatar.context(),
                &state,
                AvatarImageProps::default(),
                AvatarImageEvents::default(),
            )
            .unwrap();
        assert!(
            image
                .configure(
                    ctx,
                    &foreign.context(),
                    &AvatarImageState::default(),
                    AvatarImageProps::default(),
                    AvatarImageEvents::default()
                )
                .is_err()
        );
        state.source.set(AvatarImageSource::Loading);
        frames::idle(image.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert_eq!(image.loading_status(), ImageLoadingStatus::Loading);
    });
}

#[test]
fn live_alt_and_automation_props_update_without_remounting_a_loaded_image() {
    with_build_context(|ctx| {
        let avatar = Avatar::build(ctx).unwrap();
        let context = avatar.context();
        let state = AvatarImageState::default();
        state.source.set(AvatarImageSource::Ready(
            ImageBrush::from_rgba8(1, 1, vec![0, 0, 0, 255]).unwrap(),
        ));
        let mut image = AvatarImage::build(ctx).unwrap();
        image
            .configure(
                ctx,
                &context,
                &state,
                AvatarImageProps {
                    alt: Some("First"),
                    automation_id: Some("first"),
                },
                AvatarImageEvents::default(),
            )
            .unwrap();
        let a = frames::idle(image.as_mut(), ctx, (32.0, 32.0)).unwrap();
        let original = a.unique_node_by_automation_id("first").unwrap().id;
        image
            .configure(
                ctx,
                &context,
                &state,
                AvatarImageProps {
                    alt: Some("Second"),
                    automation_id: Some("second"),
                },
                AvatarImageEvents::default(),
            )
            .unwrap();
        let b = frames::idle(image.as_mut(), ctx, (32.0, 32.0)).unwrap();
        let actual = b
            .unique_node_by_automation_id("second")
            .expect("live props must reach the actual loaded element");
        assert_eq!(actual.id, original);
        assert_eq!(actual.name.as_deref(), Some("Second"));
        assert!(b.unique_node_by_automation_id("first").is_none());
        image
            .configure(
                ctx,
                &context,
                &state,
                AvatarImageProps {
                    alt: Some(""),
                    automation_id: Some("decorative"),
                },
                AvatarImageEvents::default(),
            )
            .unwrap();
        let c = frames::idle(image.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert!(!c.nodes.iter().any(|n| n.role == SemanticRole::Image));
        image
            .configure(
                ctx,
                &context,
                &state,
                AvatarImageProps {
                    alt: Some("Restored"),
                    automation_id: Some("restored"),
                },
                AvatarImageEvents::default(),
            )
            .unwrap();
        let d = frames::idle(image.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert_eq!(
            d.unique_node_by_automation_id("restored").unwrap().id,
            original
        );
    });
}

#[test]
fn fallback_delay_changes_preserve_the_passed_latch_and_live_content() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut avatar = Avatar::build(ctx).unwrap();
        avatar
            .configure(ctx, &theme, AvatarProps::default())
            .unwrap();
        let context = avatar.context();
        let delay = StateCell::new(Some(std::time::Duration::from_secs(86400)));
        let source = delay.clone();
        let t = theme.clone();
        avatar
            .handle()
            .push_with::<AvatarFallback, _>(move |v, ctx| {
                v.configure(
                    ctx,
                    &context,
                    &t,
                    AvatarFallbackProps {
                        delay_source: Some(&source),
                        automation_id: Some("delayed"),
                        ..Default::default()
                    },
                    |body, _| {
                        body.handle()
                            .push_with::<Text, _>(|text, _| {
                                text.text("AL".to_owned());
                                Ok(())
                            })
                            .map_err(anyhow::Error::from)?;
                        Ok(())
                    },
                )
            })
            .unwrap();
        let a = frames::idle(avatar.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert!(a.unique_node_by_automation_id("delayed").is_none());
        delay.set(None);
        let b = frames::idle(avatar.as_mut(), ctx, (32.0, 32.0)).unwrap();
        let id = b.unique_node_by_automation_id("delayed").unwrap().id;
        delay.set(Some(std::time::Duration::from_secs(86400)));
        let c = frames::idle(avatar.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert_eq!(c.unique_node_by_automation_id("delayed").unwrap().id, id);
    });
}

#[test]
fn replacing_a_pending_zero_deadline_cancels_its_current_frame_callback() {
    use std::time::Duration;

    with_build_context(|ctx| {
        let avatar = Avatar::build(ctx).unwrap();
        let mut fallback = AvatarFallback::build(ctx).unwrap();
        let delay = StateCell::new(Some(Duration::ZERO));
        let next_delay = delay.clone();
        let replace_first = ctx
            .frame_callback(fallback.id(), move || {
                next_delay.set(Some(Duration::from_secs(86_400)));
                Ok(())
            })
            .unwrap();
        assert!(replace_first.request());
        fallback
            .configure(
                ctx,
                &avatar.context(),
                &Theme::default(),
                AvatarFallbackProps {
                    delay_source: Some(&delay),
                    automation_id: Some("avatar-fallback"),
                    ..Default::default()
                },
                |_, _| Ok(()),
            )
            .unwrap();
        let replaced = frames::idle(fallback.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert!(
            replaced
                .unique_node_by_automation_id("avatar-fallback")
                .is_none()
        );

        delay.set(None);
        let cleared = frames::idle(fallback.as_mut(), ctx, (32.0, 32.0)).unwrap();
        let id = cleared
            .unique_node_by_automation_id("avatar-fallback")
            .unwrap()
            .id;
        delay.set(Some(Duration::from_secs(86_400)));
        let shown = frames::idle(fallback.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert_eq!(
            shown
                .unique_node_by_automation_id("avatar-fallback")
                .unwrap()
                .id,
            id
        );
    });
}

#[test]
fn a_ready_image_publishes_its_current_status_to_a_replacement_avatar() {
    with_build_context(|ctx| {
        let first = Avatar::build(ctx).unwrap();
        let second = Avatar::build(ctx).unwrap();
        let mut image = AvatarImage::build(ctx).unwrap();
        let state = AvatarImageState::default();
        state.source.set(AvatarImageSource::Ready(
            ImageBrush::from_rgba8(1, 1, vec![255, 0, 0, 255]).unwrap(),
        ));
        let events = Rc::new(RefCell::new(Vec::new()));
        let output = events.clone();
        let handler = AvatarImageEvents::new(move |status| {
            output.borrow_mut().push(status);
            Ok(())
        });
        let props = AvatarImageProps {
            alt: Some("Portrait"),
            automation_id: Some("avatar-image"),
        };
        let old_context = first.context();
        let new_context = second.context();
        image
            .configure(ctx, &old_context, &state, props, handler.clone())
            .unwrap();
        let initial = frames::idle(image.as_mut(), ctx, (32.0, 32.0)).unwrap();
        let id = initial
            .unique_node_by_automation_id("avatar-image")
            .unwrap()
            .id;
        assert_eq!(
            old_context.loading_status().unwrap(),
            ImageLoadingStatus::Loaded
        );
        assert_eq!(
            new_context.loading_status().unwrap(),
            ImageLoadingStatus::Idle
        );
        image
            .configure(ctx, &new_context, &state, props, handler.clone())
            .unwrap();
        image
            .configure(ctx, &new_context, &state, props, handler)
            .unwrap();
        let moved = frames::idle(image.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert_eq!(
            old_context.loading_status().unwrap(),
            ImageLoadingStatus::Idle
        );
        assert_eq!(
            new_context.loading_status().unwrap(),
            ImageLoadingStatus::Loaded
        );
        assert_eq!(
            moved
                .unique_node_by_automation_id("avatar-image")
                .unwrap()
                .id,
            id
        );
        assert_eq!(*events.borrow(), vec![ImageLoadingStatus::Loaded]);
    });
}

#[test]
fn authored_image_exit_retains_the_surface_and_loading_reverses_it() {
    use gfx_ui_shadcn::gfx_ui::motion::{Ease, MotionProps, tween, visual};
    use std::time::Duration;

    with_build_context(|ctx| {
        let avatar = Avatar::build(ctx).unwrap();
        let context = avatar.context();
        let state = AvatarImageState::default();
        let mut image = AvatarImage::build(ctx).unwrap();
        image
            .set_motion(
                ctx,
                MotionProps::new()
                    .initial(visual().opacity(0.0))
                    .animate(visual().opacity(1.0))
                    .exit(visual().opacity(0.0))
                    .transition(tween(800.0).easing(Ease::Linear)),
            )
            .unwrap();
        image
            .configure(
                ctx,
                &context,
                &state,
                AvatarImageProps::default(),
                AvatarImageEvents::default(),
            )
            .unwrap();
        let first = ImageBrush::from_rgba8(1, 1, vec![255, 0, 0, 255]).unwrap();
        let second = ImageBrush::from_rgba8(1, 1, vec![0, 0, 255, 255]).unwrap();
        state.source.set(AvatarImageSource::Ready(first));
        frames::idle(image.as_mut(), ctx, (32.0, 32.0)).unwrap();
        let id = image.image_id().unwrap();
        let seek = |ctx: &mut gfx_ui_shadcn::gfx_ui::build::BuildContext<'_>, time| {
            // The real frame drains track replacement before its next sample.
            ctx.motion_manager.update_animations().unwrap();
            ctx.motion_manager
                .seek_component_animations(&id, Duration::from_millis(time))
                .unwrap_or_else(|error| panic!("seek at {time}ms failed: {error}"));
            ctx.motion_manager.update_animations().unwrap();
        };
        seek(ctx, 800);
        frames::idle(image.as_mut(), ctx, (32.0, 32.0)).unwrap();

        state.source.set(AvatarImageSource::Loading);
        frames::idle(image.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert_eq!(
            context.loading_status().unwrap(),
            ImageLoadingStatus::Loading
        );
        assert_eq!(image.image_id(), Some(id));
        seek(ctx, 300);
        state.source.set(AvatarImageSource::Ready(second));
        frames::idle(image.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert_eq!(image.image_id(), Some(id));
        assert_eq!(
            context.loading_status().unwrap(),
            ImageLoadingStatus::Loaded
        );
        seek(ctx, 299);
        assert!(ctx.motion_manager.has_running_animations());
        seek(ctx, 301);
        assert!(
            !ctx.motion_manager.has_running_animations(),
            "a 300ms interruption of the linear exit should reverse within 301ms"
        );
        frames::idle(image.as_mut(), ctx, (32.0, 32.0)).unwrap();

        image
            .set_motion(
                ctx,
                MotionProps::new()
                    .animate(visual().opacity(1.0))
                    .exit(visual().opacity(0.0))
                    .transition(tween(400.0).easing(Ease::Linear)),
            )
            .unwrap();
        frames::idle(image.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert_eq!(image.image_id(), Some(id));
        state.source.set(AvatarImageSource::Error);
        frames::idle(image.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert_eq!(image.image_id(), Some(id));
        seek(ctx, 400);
        frames::idle(image.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert_eq!(image.image_id(), None);
        assert!(!ctx.tree.has_node(id));
    });
}

#[test]
fn exiting_image_keeps_its_intrinsic_width_in_the_avatar_flex_row() {
    for size in [(8, 8), (16, 64), (64, 16), (64, 64), (96, 64), (64, 96)] {
        check_image_exit_layout(size);
    }
}

fn check_image_exit_layout((width, height): (u32, u32)) {
    use gfx_ui_shadcn::gfx_ui::motion::{Ease, MotionProps, tween, visual};
    use std::time::Duration;

    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut avatar = Avatar::build(ctx).unwrap();
        avatar
            .configure(ctx, &theme, AvatarProps::default())
            .unwrap();
        avatar.automation_id("avatar");
        let context = avatar.context();
        let state = AvatarImageState::default();
        state.source.set(AvatarImageSource::Ready(
            ImageBrush::from_rgba8(
                width,
                height,
                [255, 0, 0, 255].repeat((width * height) as usize),
            )
            .unwrap(),
        ));
        let input = state.clone();
        let image_host = Rc::new(Cell::new(None));
        let configured_host = image_host.clone();
        avatar
            .handle()
            .push_with::<AvatarImage, _>(move |image, ctx| {
                image.configure(
                    ctx,
                    &context,
                    &input,
                    AvatarImageProps {
                        alt: Some("Profile"),
                        automation_id: Some("portrait"),
                    },
                    AvatarImageEvents::default(),
                )?;
                image.set_motion(
                    ctx,
                    MotionProps::new()
                        .animate(visual().opacity(1.0))
                        .exit(visual().opacity(0.0))
                        .transition(tween(800.0).easing(Ease::Linear)),
                )?;
                configured_host.set(Some(image.id()));
                Ok(())
            })
            .unwrap();
        fallback(&avatar, &theme, Rc::new(Cell::new(0)));
        let ready = frames::idle(avatar.as_mut(), ctx, (100.0, 100.0)).unwrap();
        let ready_portrait = ready.unique_node_by_automation_id("portrait").unwrap();
        let children = ctx.tree.children(image_host.get().unwrap()).unwrap();
        let [portrait] = children.as_slice() else {
            panic!("the image host must have one loaded surface");
        };
        let portrait = *portrait;
        let avatar_width = ready
            .unique_node_by_automation_id("avatar")
            .unwrap()
            .bounds
            .width;
        assert_eq!(avatar_width, 32.0);

        state.source.set(AvatarImageSource::Loading);
        let exiting = frames::idle(avatar.as_mut(), ctx, (100.0, 100.0)).unwrap();
        let exiting_portrait = exiting
            .unique_node_by_automation_id("portrait")
            .expect("a portrait remains accessible while its exit is still painted");
        assert_eq!(exiting_portrait.id, ready_portrait.id);
        assert_eq!(exiting_portrait.name.as_deref(), Some("Profile"));
        assert!(!exiting_portrait.invokable && !exiting_portrait.focusable);
        assert!(
            (ctx.tree.layout(portrait).unwrap().size.width - avatar_width).abs() < 0.01,
            "the exiting {width}×{height} picture lost its content-based minimum width"
        );
        let avatar_x = exiting
            .unique_node_by_automation_id("avatar")
            .unwrap()
            .bounds
            .x;
        let fallback_x = exiting
            .unique_node_by_automation_id("fallback")
            .unwrap()
            .bounds
            .x;
        assert!((fallback_x - avatar_x - avatar_width).abs() < 0.01);

        ctx.motion_manager.update_animations().unwrap();
        ctx.motion_manager
            .seek_component_animations(&portrait, Duration::from_millis(800))
            .unwrap();
        ctx.motion_manager.update_animations().unwrap();
        let settled = frames::idle(avatar.as_mut(), ctx, (100.0, 100.0)).unwrap();
        let fallback = settled.unique_node_by_automation_id("fallback").unwrap();
        assert_eq!(
            (fallback.bounds.x, fallback.bounds.width),
            (avatar_x, avatar_width)
        );
        assert!(!ctx.tree.has_node(portrait));
        assert!(settled.unique_node_by_automation_id("portrait").is_none());
    });
}

#[test]
fn mounted_fallback_updates_children_without_replacing_retained_content() {
    use gfx_ui_shadcn::gfx_ui::{
        elements::{DynChildrenHandle, Rect},
        prelude::px,
        var::State,
    };

    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut avatar = Avatar::build(ctx).unwrap();
        avatar
            .configure(ctx, &theme, AvatarProps::default())
            .unwrap();
        let context = avatar.context();
        let initials = State::new("AL".to_owned());
        let source = initials.clone();
        let fallback_body = Rc::new(RefCell::new(None::<DynChildrenHandle>));
        let published = fallback_body.clone();
        avatar
            .handle()
            .push_with::<AvatarFallback, _>(move |fallback, ctx| {
                fallback.configure(
                    ctx,
                    &context,
                    &theme,
                    AvatarFallbackProps {
                        automation_id: Some("fallback"),
                        ..Default::default()
                    },
                    move |body, _| {
                        published.replace(Some(body.handle()));
                        let source = source.clone();
                        body.handle()
                            .push_with::<Text, _>(move |text, _| {
                                text.text(&source).automation_id("initials");
                                Ok(())
                            })
                            .map_err(anyhow::Error::from)?;
                        Ok(())
                    },
                )
            })
            .unwrap();
        let before = frames::idle(avatar.as_mut(), ctx, (100.0, 100.0)).unwrap();
        let fallback_id = before.unique_node_by_automation_id("fallback").unwrap().id;
        let label = before.unique_node_by_automation_id("initials").unwrap();
        assert_eq!(label.name.as_deref(), Some("AL"));

        initials.set("CD".to_owned());
        let body = fallback_body.borrow().clone().unwrap();
        let (detail, _) = body
            .push_with::<Rect, _>(|rect, _| {
                rect.width(px(2.0))
                    .height(px(2.0))
                    .automation_id("fallback-detail");
                rect.semantic_role(SemanticRole::Image);
                rect.semantics_handle().set_name("Status indicator");
                Ok(())
            })
            .unwrap();
        let updated = frames::idle(avatar.as_mut(), ctx, (100.0, 100.0)).unwrap();
        assert_eq!(
            updated.unique_node_by_automation_id("fallback").unwrap().id,
            fallback_id
        );
        let updated_label = updated.unique_node_by_automation_id("initials").unwrap();
        assert_eq!(updated_label.id, label.id);
        assert_eq!(updated_label.name.as_deref(), Some("CD"));
        assert_eq!(
            updated
                .unique_node_by_automation_id("fallback-detail")
                .unwrap()
                .name
                .as_deref(),
            Some("Status indicator"),
        );

        body.remove(detail).unwrap();
        let settled = frames::idle(avatar.as_mut(), ctx, (100.0, 100.0)).unwrap();
        assert_eq!(
            settled.unique_node_by_automation_id("fallback").unwrap().id,
            fallback_id
        );
        assert_eq!(
            settled.unique_node_by_automation_id("initials").unwrap().id,
            label.id
        );
        assert!(
            settled
                .unique_node_by_automation_id("fallback-detail")
                .is_none()
        );
    });
}

#[test]
fn reconfiguring_visible_fallback_updates_props_and_rebinds_palette_in_place() {
    use gfx_ui_shadcn::{
        gfx_ui::{Brush, build::BuildContext, semantics::AutomationSnapshot, text::TextStyleScope},
        style::Style,
        theme::Mode,
    };

    with_build_context(|ctx| {
        let avatar = Avatar::build(ctx).unwrap();
        let context = avatar.context();
        let original = Theme::new(Mode::Light, Style::Nova);
        let replacement = Theme::new(Mode::Dark, Style::Vega);
        let mut fallback = AvatarFallback::build(ctx).unwrap();
        let mounts = Rc::new(Cell::new(0));
        let text_id = Rc::new(Cell::new(None));
        let configure = |fallback: &mut AvatarFallback,
                         ctx: &BuildContext<'_>,
                         theme: &Theme,
                         automation_id| {
            let mounts = mounts.clone();
            let text_id = text_id.clone();
            fallback
                .configure(
                    ctx,
                    &context,
                    theme,
                    AvatarFallbackProps {
                        automation_id,
                        ..Default::default()
                    },
                    move |body, _| {
                        mounts.set(mounts.get() + 1);
                        let text_id = text_id.clone();
                        body.handle()
                            .push_with::<Text, _>(move |text, _| {
                                text_id.set(Some(text.id()));
                                text.text("AL".to_owned()).automation_id("initials");
                                Ok(())
                            })
                            .map_err(anyhow::Error::from)?;
                        Ok(())
                    },
                )
                .unwrap();
        };

        configure(&mut fallback, ctx, &original, Some("original-fallback"));
        let snapshot = frames::idle(fallback.as_mut(), ctx, (32.0, 32.0)).unwrap();
        let id = |snapshot: &AutomationSnapshot, name: &str| {
            snapshot
                .unique_node_by_automation_id(name)
                .map(|node| node.id)
        };
        let root = id(&snapshot, "original-fallback").unwrap();
        let initials = id(&snapshot, "initials").unwrap();
        let typography = ctx
            .text_style_reader(text_id.get().unwrap(), TextStyleScope::Ancestors)
            .unwrap();
        let check_color = |ctx: &BuildContext<'_>, theme: &Theme| {
            typography.prepare(ctx).unwrap();
            assert_eq!(
                typography.source().get_ref().color,
                Some(Brush::Solid(theme.tokens.get_val().muted_foreground))
            );
        };
        check_color(ctx, &original);

        configure(&mut fallback, ctx, &replacement, Some("updated-fallback"));
        let snapshot = frames::idle(fallback.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert_eq!(id(&snapshot, "original-fallback"), None);
        assert_eq!(id(&snapshot, "updated-fallback"), Some(root));
        assert_eq!(id(&snapshot, "initials"), Some(initials));
        check_color(ctx, &replacement);

        original.set_mode(Mode::Dark);
        original.set_mode(Mode::Light);
        frames::idle(fallback.as_mut(), ctx, (32.0, 32.0)).unwrap();
        check_color(ctx, &replacement);

        configure(&mut fallback, ctx, &replacement, None);
        replacement.set_mode(Mode::Light);
        let snapshot = frames::idle(fallback.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert_eq!(id(&snapshot, "updated-fallback"), None);
        assert_eq!(id(&snapshot, "initials"), Some(initials));
        check_color(ctx, &replacement);
        assert_eq!(mounts.get(), 1);
    });
}
#[test]
fn removing_one_image_resets_the_provider_even_if_another_image_remains_loaded() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut avatar = Avatar::build(ctx).unwrap();
        avatar
            .configure(ctx, &theme, AvatarProps::default())
            .unwrap();
        let context = avatar.context();
        let state = AvatarImageState::default();
        state.source.set(AvatarImageSource::Ready(
            ImageBrush::from_rgba8(1, 1, vec![0, 0, 0, 255]).unwrap(),
        ));
        image(&avatar, &state);
        let provider = context.clone();
        let next = state.clone();
        let (removed, _) = avatar
            .handle()
            .push_with::<AvatarImage, _>(move |image, ctx| {
                image.configure(
                    ctx,
                    &provider,
                    &next,
                    AvatarImageProps::default(),
                    AvatarImageEvents::default(),
                )
            })
            .unwrap();
        fallback(&avatar, &theme, Rc::new(Cell::new(0)));
        frames::idle(avatar.as_mut(), ctx, (64.0, 64.0)).unwrap();
        assert_eq!(
            context.loading_status().unwrap(),
            ImageLoadingStatus::Loaded
        );
        avatar.handle().remove(removed).unwrap();
        let snapshot = frames::idle(avatar.as_mut(), ctx, (64.0, 64.0)).unwrap();
        assert_eq!(context.loading_status().unwrap(), ImageLoadingStatus::Idle);
        assert!(snapshot.unique_node_by_automation_id("fallback").is_some());
    });
}
#[test]
fn unrepresentable_fallback_delay_is_rejected_before_replacing_existing_configuration() {
    with_build_context(|ctx| {
        let avatar = Avatar::build(ctx).unwrap();
        let provider = avatar.context();
        let mut fallback = AvatarFallback::build(ctx).unwrap();
        let theme = Theme::default();
        fallback
            .configure(
                ctx,
                &provider,
                &theme,
                AvatarFallbackProps {
                    automation_id: Some("kept"),
                    ..Default::default()
                },
                |_, _| Ok(()),
            )
            .unwrap();
        frames::idle(fallback.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert!(
            fallback
                .configure(
                    ctx,
                    &provider,
                    &theme,
                    AvatarFallbackProps {
                        delay: Some(std::time::Duration::MAX),
                        ..Default::default()
                    },
                    |_, _| panic!("rejected configuration must never mount")
                )
                .is_err()
        );
        let snapshot = frames::idle(fallback.as_mut(), ctx, (32.0, 32.0)).unwrap();
        assert!(snapshot.unique_node_by_automation_id("kept").is_some());
    });
}

#[test]
fn retained_image_and_fallback_release_application_callbacks_when_the_window_drops() {
    let image_token = Rc::new(());
    let image_weak = Rc::downgrade(&image_token);
    let fallback_token = Rc::new(());
    let fallback_weak = Rc::downgrade(&fallback_token);
    let (_image, _fallback) = with_build_context(move |ctx| {
        let avatar = Avatar::build(ctx).unwrap();
        let provider = avatar.context();
        let mut image = AvatarImage::build(ctx).unwrap();
        image
            .configure(
                ctx,
                &provider,
                &AvatarImageState::default(),
                AvatarImageProps::default(),
                AvatarImageEvents::new(move |_| {
                    let _ = Rc::strong_count(&image_token);
                    Ok(())
                }),
            )
            .unwrap();
        let mut fallback = AvatarFallback::build(ctx).unwrap();
        fallback
            .configure(
                ctx,
                &provider,
                &Theme::default(),
                AvatarFallbackProps::default(),
                move |_, _| {
                    let _ = Rc::strong_count(&fallback_token);
                    Ok(())
                },
            )
            .unwrap();
        (image, fallback)
    });
    assert!(
        image_weak.upgrade().is_none(),
        "a retained image kept the retired window's application callback"
    );
    assert!(
        fallback_weak.upgrade().is_none(),
        "a retained fallback kept its retired factory captures"
    );
}

#[test]
fn standard_svg_geometry_survives_global_window_pixel_alignment() {
    with_build_context(|ctx| {
        ctx.set_pixel_align(true);
        let mut icon = AvatarIcon::build(ctx).unwrap();
        assert!(icon.root.get_base().pixel_snap_enabled());
        icon.configure(ctx,r##"<svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 8h8M8 4v8"/></svg>"##).unwrap();
        assert!(
            !icon.root.get_base().pixel_snap_enabled(),
            "SVG auto rendering must retain its 2.5px stroke at 20px without affecting global alignment"
        );
    });
}
