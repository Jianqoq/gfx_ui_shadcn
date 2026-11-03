use super::*;
// Preserve the browser icon's two paint operations, including intersection antialiasing.
const PLUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="M12 5v14"/></svg>"#;
pub(super) fn media(
    root: &mut DataAttributes<ItemMedia>,
    ctx: &mut BuildContext,
    theme: &Theme,
    spec: &Value,
    source: &StateCell<ItemMediaVariant>,
) -> gfx_ui::errors::Result<()> {
    let variant = source.get_val();
    root.root.configure(
        ctx,
        theme,
        ItemMediaProps {
            variant,
            variant_source: Some(source),
        },
    )?;
    root.configure(
        ctx,
        &State::new(
            spec["mediaAttribute"]
                .as_str()
                .map_or_else(Attributes::default, |value| {
                    Attributes::default().with("variant", value)
                }),
        ),
    )?;
    root.automation_id("media");
    if variant == ItemMediaVariant::Image || spec["imageChild"] == true {
        root.root
            .root
            .handle()
            .push_with::<ItemImage, _>(move |image, ctx| {
                image.configure(
                    ctx,
                    &ImageBrush::new("tests/fixtures/item-cover.png"),
                    Some("Cover"),
                )?;
                image.automation_id("media-image");
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
    } else {
        let icon_size = spec["iconSize"].as_f64().map(|size| size as f32);
        root.root
            .root
            .handle()
            .push_with::<ItemIcon, _>(move |icon, ctx| {
                icon.configure(ctx, PLUS, ItemIconProps { size: icon_size })?;
                icon.automation_id("media-icon");
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
    }
    Ok(())
}
pub(super) fn description(
    slot: &mut DynSlot,
    theme: &Theme,
    show: bool,
    long: bool,
) -> gfx_ui::errors::Result<()> {
    // DynSlot is a retained native owner; fill the flex-column track of the source fragment.
    slot.width(pct(100.))
        .flex_direction(flex_column())
        .visible(show);
    if show {
        let theme = theme.clone();
        slot.handle().set_with::<Description, _>(move |part, ctx| {
            part.root.configure(ctx, &theme)?;
            part.root.automation_id("description");
            part.text.text(if long {
                "This long description tests the actual two line clamp and the ellipsis at the end of the second line. The remaining text must not increase the height of the item or escape its content area."
            } else {
                "An update is available."
            }.to_owned());
            Ok(())
        }).map_err(anyhow::Error::from)?;
    } else {
        slot.handle().clear().map_err(anyhow::Error::from)?;
    }
    Ok(())
}
pub(super) fn standalone(page: &mut Page, theme: &Theme) -> gfx_ui::errors::Result<()> {
    let palette = theme.clone();
    page.group
        .root
        .handle()
        .push_with::<Media, _>(move |part, ctx| {
            media(
                &mut part.root,
                ctx,
                &palette,
                &serde_json::json!({"media":"default"}),
                &StateCell::new(ItemMediaVariant::Default),
            )
        })
        .map_err(anyhow::Error::from)?;
    let palette = theme.clone();
    page.group
        .root
        .handle()
        .push_with::<Content, _>(move |part, ctx| {
            part.root.configure(ctx, &palette)?;
            part.root.automation_id("content");
            part.title.root.configure(ctx, &palette)?;
            part.title.root.automation_id("title");
            part.title.text.text("New message".to_owned());
            description(&mut part.description, &palette, true, false)?;
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    let palette = theme.clone();
    page.group
        .root
        .handle()
        .push_with::<Actions, _>(move |part, ctx| {
            part.root.configure(ctx, &palette)?;
            part.root.automation_id("actions");
            part.button.root.configure(
                ctx,
                &palette,
                ButtonProps {
                    label: "Open",
                    size: ButtonSize::Sm,
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    let palette = theme.clone();
    page.group
        .root
        .handle()
        .push_with::<Header, _>(move |part, ctx| {
            part.root.configure(ctx, &palette)?;
            part.root.automation_id("header");
            part.left.text("Header".to_owned());
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    let palette = theme.clone();
    page.group
        .root
        .handle()
        .push_with::<Footer, _>(move |part, ctx| {
            part.root.configure(ctx, &palette)?;
            part.root.automation_id("footer");
            part.left.text("Footer".to_owned());
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    Ok(())
}
