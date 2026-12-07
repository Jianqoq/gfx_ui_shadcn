use super::*;
use gfx_ui_shadcn::gfx_ui::{
    self,
    elements::{DynChildren, Rect},
    interaction::ActivationKeys,
    macros::component,
};

#[component(hierarchy: host)]
struct AuthoredRoot {
    #[child]
    host: DynChildren,
}

impl AvatarContainer for AuthoredRoot {
    fn avatar_children(&self) -> &DynChildren {
        &self.host
    }

    fn avatar_children_mut(&mut self) -> &mut DynChildren {
        &mut self.host
    }
}

impl AvatarImageSurface for AuthoredRoot {
    fn avatar_image_surface_mut(&mut self) -> &mut Rect {
        self.host.surface_mut()
    }
}

#[component(hierarchy: parent { child })]
struct WrongHost {
    #[child]
    parent: Rect,
    #[child]
    child: DynChildren,
}

impl AvatarContainer for WrongHost {
    fn avatar_children(&self) -> &DynChildren {
        &self.child
    }

    fn avatar_children_mut(&mut self) -> &mut DynChildren {
        &mut self.child
    }
}

#[test]
fn avatar_render_rejects_a_child_host_on_a_different_native_element() {
    with_build_context(|ctx| {
        let error = AvatarRender::<WrongHost>::build(ctx).err().unwrap();
        assert!(error.to_string().contains("host on the authored root"));
    });
}

#[component(hierarchy: avatar { fallback image })]
struct MediaCandidate {
    #[child]
    avatar: Avatar,
    #[child]
    fallback: AvatarFallbackRender<AuthoredRoot>,
    #[child]
    image: AvatarImageRender<AuthoredRoot>,
}

#[test]
fn a_rejected_image_factory_can_be_replaced_for_the_same_ready_source() {
    with_build_context(|ctx| {
        let mut scene = MediaCandidate::build(ctx).unwrap();
        scene
            .avatar
            .configure(ctx, &Theme::default(), AvatarProps::default())
            .unwrap();
        let context = scene.avatar.context();
        let source = AvatarImageState::default();
        source.source.set(AvatarImageSource::Ready(
            ImageBrush::from_rgba8(1, 1, vec![255, 0, 0, 255]).unwrap(),
        ));
        let props = AvatarImageProps {
            automation_id: Some("image"),
            ..Default::default()
        };
        scene
            .image
            .configure_render(
                ctx,
                &context,
                &source,
                props,
                AvatarImageEvents::default(),
                |_, _| Err(anyhow::anyhow!("authored surface rejected").into()),
            )
            .unwrap();
        let error = frames::idle(scene.as_mut(), ctx, (100., 100.))
            .err()
            .unwrap();
        assert!(
            error.to_string().contains("authored surface rejected"),
            "{error}"
        );
        assert!(scene.image.image_id().is_none());

        scene
            .image
            .configure_render(
                ctx,
                &context,
                &source,
                props,
                AvatarImageEvents::default(),
                |_, _| Ok(()),
            )
            .unwrap();
        let frame = frames::idle(scene.as_mut(), ctx, (100., 100.)).unwrap();
        assert!(frame.unique_node_by_automation_id("image").is_some());
        assert_eq!(
            context.loading_status().unwrap(),
            ImageLoadingStatus::Loaded
        );
    });
}

#[test]
fn a_rejected_fallback_factory_can_be_replaced_while_the_source_is_pending() {
    with_build_context(|ctx| {
        let mut scene = MediaCandidate::build(ctx).unwrap();
        let theme = Theme::default();
        scene
            .avatar
            .configure(ctx, &theme, AvatarProps::default())
            .unwrap();
        let context = scene.avatar.context();
        let props = AvatarFallbackProps {
            automation_id: Some("fallback"),
            ..Default::default()
        };
        scene
            .fallback
            .configure(ctx, &context, &theme, props, |_, _| {
                Err(anyhow::anyhow!("authored fallback rejected").into())
            })
            .unwrap();
        let error = frames::idle(scene.as_mut(), ctx, (100., 100.))
            .err()
            .unwrap();
        assert!(
            error.to_string().contains("authored fallback rejected"),
            "{error}"
        );
        assert!(scene.fallback.inner.is_empty());

        scene
            .fallback
            .configure(ctx, &context, &theme, props, |_, _| Ok(()))
            .unwrap();
        let frame = frames::idle(scene.as_mut(), ctx, (100., 100.)).unwrap();
        assert!(frame.unique_node_by_automation_id("fallback").is_some());
    });
}

#[test]
fn authored_media_roots_keep_their_lifetimes_inside_an_authored_avatar() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut avatar = AvatarRender::<AuthoredRoot>::build(ctx).unwrap();
        avatar
            .configure(ctx, &theme, AvatarProps::default())
            .unwrap();
        let host = avatar.root.avatar_children_mut();
        host.automation_id("profile")
            .semantic_role(SemanticRole::Button)
            .accessible_name("Open profile");
        host.interaction_handle().set_focus_target(true);
        host.interaction_handle()
            .set_activation_keys(ActivationKeys::EnterAndSpace);
        host.on_activated(ctx, |_| Ok(()));
        let root_id = host.id();
        assert_eq!(avatar.id(), root_id);

        let image_mounts = Rc::new(Cell::new(0));
        let fallback_mounts = Rc::new(Cell::new(0));
        let source = AvatarImageState::default();
        let context = avatar.context();
        let attached_source = source.clone();
        let mounts = image_mounts.clone();
        avatar
            .handle()
            .push_with::<AvatarImageRender<AuthoredRoot>, _>(move |image, ctx| {
                image.configure_render(
                    ctx,
                    &context,
                    &attached_source,
                    AvatarImageProps {
                        alt: Some("Profile portrait"),
                        automation_id: Some("authored-image"),
                    },
                    AvatarImageEvents::default(),
                    move |root, _| {
                        mounts.set(mounts.get() + 1);
                        root.host.semantic_url("/profiles/portrait");
                        Ok(())
                    },
                )
            })
            .unwrap();

        let context = avatar.context();
        let attached_theme = theme.clone();
        let mounts = fallback_mounts.clone();
        avatar
            .handle()
            .push_with::<AvatarFallbackRender<AuthoredRoot>, _>(move |fallback, ctx| {
                fallback.configure(
                    ctx,
                    &context,
                    &attached_theme,
                    AvatarFallbackProps {
                        automation_id: Some("authored-fallback"),
                        ..Default::default()
                    },
                    move |root, _| {
                        mounts.set(mounts.get() + 1);
                        root.host.accessible_name("Profile initials");
                        root.host
                            .handle()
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

        let first = frames::idle(avatar.as_mut(), ctx, (100., 100.)).unwrap();
        let profile = first.unique_node_by_automation_id("profile").unwrap();
        assert!(profile.focusable && profile.invokable);
        assert_eq!(profile.role, SemanticRole::Button);
        let profile_id = profile.id;
        let fallback = first
            .unique_node_by_automation_id("authored-fallback")
            .unwrap();
        assert_eq!(fallback.name.as_deref(), Some("Profile initials"));
        let fallback_id = fallback.id;
        assert_eq!(fallback_mounts.get(), 1);
        assert_eq!(image_mounts.get(), 0);

        let brush = ImageBrush::from_rgba8(1, 1, vec![255, 0, 0, 255]).unwrap();
        source.source.set(AvatarImageSource::Ready(brush.clone()));
        let loaded = frames::idle(avatar.as_mut(), ctx, (100., 100.)).unwrap();
        let image = loaded
            .unique_node_by_automation_id("authored-image")
            .unwrap();
        assert_eq!(image.name.as_deref(), Some("Profile portrait"));
        assert_eq!(image.url.as_deref(), Some("/profiles/portrait"));
        assert_eq!(image.role, SemanticRole::Image);
        assert_eq!(image.bounds.width, 32.0);
        let image_id = image.id;
        assert!(
            loaded
                .unique_node_by_automation_id("authored-fallback")
                .is_none()
        );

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
        let resized = frames::idle(avatar.as_mut(), ctx, (100., 100.)).unwrap();
        let image = resized
            .unique_node_by_automation_id("authored-image")
            .unwrap();
        assert_eq!(image.id, image_id);
        assert_eq!(image.bounds.width, 40.0);
        assert_eq!(image_mounts.get(), 1);

        source.source.set(AvatarImageSource::Error);
        let failed = frames::idle(avatar.as_mut(), ctx, (100., 100.)).unwrap();
        assert!(
            failed
                .unique_node_by_automation_id("authored-image")
                .is_none()
        );
        let profile = failed.unique_node_by_automation_id("profile").unwrap();
        assert_eq!(profile.id, profile_id);
        assert!(profile.focusable && profile.invokable);
        let fallback = failed
            .unique_node_by_automation_id("authored-fallback")
            .unwrap();
        assert_ne!(fallback.id, fallback_id);
        assert_eq!(fallback.bounds.width, 40.0);
        assert_eq!(fallback_mounts.get(), 2);

        source.source.set(AvatarImageSource::Ready(brush));
        let recovered = frames::idle(avatar.as_mut(), ctx, (100., 100.)).unwrap();
        assert_ne!(
            recovered
                .unique_node_by_automation_id("authored-image")
                .unwrap()
                .id,
            image_id
        );
        assert_eq!(image_mounts.get(), 2);
    });
}
