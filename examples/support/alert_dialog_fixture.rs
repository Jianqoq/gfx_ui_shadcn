//! Same authored confirmation body as reference/alert-dialogs.tsx, built statically before focus.
use gfx_ui_shadcn::{
    alert_dialog::*,
    button::{ButtonEvents, ButtonProps},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{Rect, Svg},
        errors::Result,
        macros::component,
        var::{State, StateCell},
    },
    prose::{InlineContent, InlineLink, InlineNode, InlineText, TextLinkEvents},
    theme::Theme,
};
const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><path d="M10 11v6M14 11v6"/></svg>"#;
macro_rules! form {
    ($name:ident, $title:ty, $description:ty, $configure:ident, $($media:ident $icon:ident)?) => {
        #[component(hierarchy:root {header {$($media {$icon})? title description} footer {cancel action}})]
        pub struct $name {
            #[child] pub root: Rect,
            #[child] pub header: AlertDialogHeader,
            $(#[child] pub $media: AlertDialogMedia,
              #[child] pub $icon: Svg,)?
            #[child] pub title: $title,
            #[child] pub description: $description,
            #[child] pub footer: AlertDialogFooter,
            #[child] pub cancel: AlertDialogCancel,
            #[child] pub action: AlertDialogAction,
        }
        impl $name {
            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                context: &AlertDialogContext,
                phase: &State<String>,
                actions: &StateCell<u32>,
            ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
                let theme = context.theme()?;
                context.popup_semantics().unwrap().set_automation_id("content".to_owned());
                self.root.automation_id("phase").semantic_value(phase);
                self.header.configure(ctx, &theme, AlertDialogPartProps::default())?;
                self.header.automation_id("header");
                $(
                    self.$media.configure(ctx, &theme, AlertDialogPartProps::default())?;
                    self.$media.automation_id("media");
                    self.$icon.data(ICON)?;
                    self.$icon.automation_id("icon");
                )?
                $configure(&mut self.title, &mut self.description, ctx, &theme, context, phase)?;
                self.title.automation_id("title");
                self.description.automation_id("description");
                self.footer.configure(ctx, &theme, AlertDialogPartProps::default())?;
                self.footer.automation_id("footer");
                self.cancel.configure(
                    ctx, &theme, context, AlertDialogCancelProps::new("Cancel"),
                    AlertDialogActionEvents::default(),
                )?;
                self.cancel.automation_id("cancel");
                let count = actions.clone();
                let output = phase.clone();
                self.action.configure(
                    ctx, &theme, ButtonProps { label: "Continue", ..Default::default() },
                    ButtonEvents::new(move |_| {
                        let next = count.get_val() + 1;
                        count.set(next);
                        output.set(format!("action:{next}"));
                        Ok(())
                    }),
                )?;
                self.action.automation_id("action");
                Ok(())
            }
        }
    };
}
form!(
    Plain,
    AlertDialogTitle,
    AlertDialogDescription,
    configure_plain,
);
form!(Media, AlertDialogTitle, AlertDialogDescription, configure_plain, media icon);
form!(
    Rich,
    AlertDialogTitle<InlineText>,
    AlertDialogDescription<InlineText>,
    configure_rich,
);

const TITLE: &str = "Are you absolutely sure?";

fn configure_plain(
    title: &mut AlertDialogTitle,
    description: &mut AlertDialogDescription,
    ctx: &mut BuildContext,
    theme: &Theme,
    context: &AlertDialogContext,
    _: &State<String>,
) -> Result<()> {
    title.configure_in(ctx, theme, TITLE, context)?;
    description.configure_in(
        ctx,
        theme,
        "This action cannot be undone. This will permanently delete your account and remove your data from our servers.",
        context,
    )
}

fn configure_rich(
    title: &mut AlertDialogTitle<InlineText>,
    description: &mut AlertDialogDescription<InlineText>,
    ctx: &mut BuildContext,
    theme: &Theme,
    context: &AlertDialogContext,
    phase: &State<String>,
) -> Result<()> {
    title.configure_content_in(ctx, theme, TITLE, context)?;
    title.root.configure(
        ctx,
        theme,
        None,
        InlineContent::new([InlineNode::text(TITLE)])?,
        TextLinkEvents::default(),
    )?;
    let content = InlineContent::new([
        InlineNode::text("Read the "),
        InlineNode::Link(InlineLink {
            id: "policy".into(),
            href: Some("#removal-policy".into()),
            accessible_name: None,
            children: vec![InlineNode::text("removal policy")],
        }),
        InlineNode::text(" before you continue."),
    ])?;
    description.configure_content_in(ctx, theme, content.text(), context)?;
    let output = phase.clone();
    description.root.configure(
        ctx,
        theme,
        None,
        content,
        TextLinkEvents::new(move |href, _| {
            output.set(format!("link:{href}"));
            Ok(())
        }),
    )?;
    Ok(())
}
