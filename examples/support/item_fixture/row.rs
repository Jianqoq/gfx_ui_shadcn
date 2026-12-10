use super::*;
impl Row {
    pub(super) fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        spec: &Value,
        command_owner: gfx_ui::ids::ElementId,
        count: &State<String>,
    ) -> gfx_ui::errors::Result<()> {
        let small = StateCell::new(size(spec["size"].as_str()));
        let initial = small.get_val();
        let has_description = StateCell::new(spec["description"] != false);
        let counter = count.clone();
        let element = spec["element"].as_str();
        let href = (element == Some("link")).then_some("#item");
        self.root.configure(
            ctx,
            theme,
            ItemProps {
                size_source: Some(&small),
                variant: match spec["variant"].as_str() {
                    Some("outline") => ItemVariant::Outline,
                    Some("muted") => ItemVariant::Muted,
                    _ => ItemVariant::Default,
                },
                render: if element.is_some() {
                    ItemRender::Anchor { href }
                } else {
                    ItemRender::Div
                },
                accessible_name: element.map(|_| "Open item"),
                ..Default::default()
            },
            ItemEvents {
                on_navigate: href.map(|_| {
                    std::rc::Rc::new(
                        move |_: &str,
                              _: &mut gfx_ui::scene::event_ctx::EventCtx<
                            gfx_ui::interaction::component_event::Activated,
                        >| {
                            increment(&counter)?;
                            Ok(())
                        },
                    ) as ItemNavigateHandler
                }),
            },
        )?;
        self.root.automation_id("item");
        self.header.root.configure(ctx, theme)?;
        self.header
            .root
            .automation_id("header")
            .visible(spec["header"] == true);
        self.header
            .left
            .text("Details".to_owned())
            .automation_id("header-first");
        self.header
            .right
            .text("Today".to_owned())
            .automation_id("header-last");
        let media_variant = StateCell::new(media_variant(spec["media"].as_str()));
        media(&mut self.media.root, ctx, theme, spec, &media_variant)?;
        self.content.root.configure(ctx, theme)?;
        self.content.root.automation_id("content");
        self.content.title.root.configure(ctx, theme)?;
        self.content.title.root.automation_id("title");
        self.content.title.text.text(
            if spec["longTitle"] == true {
                "This is a very long title which needs to be limited to a single line"
            } else {
                "New message"
            }
            .to_owned(),
        );
        description(
            &mut self.content.description,
            theme,
            has_description.get_val(),
            spec["longDescription"] == true,
        )?;
        if spec["hiddenDescription"] == true {
            self.content.description.visible(false);
        }
        self.secondary.configure(ctx, theme)?;
        self.secondary
            .automation_id("secondary")
            .visible(spec["secondContent"] == true);
        self.secondary_text.text("Updated".to_owned());
        self.actions.root.configure(ctx, theme)?;
        self.actions
            .root
            .automation_id("actions")
            .visible(spec["actions"] != false);
        if spec["actions"] != false {
            let count = count.clone();
            self.actions.button.root.configure(
                ctx,
                theme,
                ButtonProps {
                    label: "Open",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    ..Default::default()
                },
                ButtonEvents::new(move |_| {
                    increment(&count)?;
                    Ok(())
                }),
            )?;
            self.actions.button.automation_id("action");
            self.actions.button.configure(
                ctx,
                &State::new(
                    spec["buttonSizeAttribute"]
                        .as_str()
                        .map_or_else(Attributes::default, |size| {
                            Attributes::default().with("size", size)
                        }),
                ),
            )?;
        }
        self.footer.root.configure(ctx, theme)?;
        self.footer
            .root
            .automation_id("footer")
            .visible(spec["footer"] == true);
        self.footer
            .left
            .text("More information".to_owned())
            .automation_id("footer-first");
        self.footer
            .right
            .text("Now".to_owned())
            .automation_id("footer-last");
        if spec["dynamicMedia"] == true {
            let change = gfx_ui::Command::new("items.media", "Change media variant", move |_| {
                media_variant.set(if media_variant.get_val() == ItemMediaVariant::Image {
                    ItemMediaVariant::Default
                } else {
                    ItemMediaVariant::Image
                });
                Ok(())
            });
            self.root.on_mounted(ctx, move |event| {
                event
                    .build_context()?
                    .register_command(command_owner, &change)?;
                Ok(())
            });
        }
        if spec["dynamic"] == true {
            let sz = small.clone();
            let change_size = gfx_ui::Command::new("items.size", "Change Item size", move |_| {
                sz.set(if sz.get_val() == ItemSize::Xs {
                    initial
                } else {
                    ItemSize::Xs
                });
                Ok(())
            });
            let handle = self.content.description.handle();
            let visible = StateCell::new(has_description.get_val());
            self.content.description.visible(&visible);
            let theme = theme.clone();
            let change_description = gfx_ui::Command::new(
                "items.description",
                "Mount/unmount ItemDescription",
                move |_| {
                    let show = !has_description.get_val();
                    has_description.set(show);
                    visible.set(show);
                    if show {
                        let theme = theme.clone();
                        handle
                            .set_with::<Description, _>(move |part, ctx| {
                                part.root.configure(ctx, &theme)?;
                                part.root.automation_id("description");
                                part.text.text("An update is available.".to_owned());
                                Ok(())
                            })
                            .map_err(anyhow::Error::from)?;
                    } else {
                        handle.clear()?;
                    }
                    Ok(())
                },
            );
            self.root.on_mounted(ctx, move |event| {
                let mut ctx = event.build_context()?;
                ctx.register_command(command_owner, &change_size)?;
                ctx.register_command(command_owner, &change_description)?;
                Ok(())
            });
        }
        Ok(())
    }
}
