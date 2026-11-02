//! Same authored native parts in release semantics tests and the real acceptance window.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{DynChildId, Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::StateCell,
    },
    tabs::*,
    theme::Theme,
};
#[component(hierarchy:root {list account_panel password_panel locked_panel billing_panel})]
pub struct Group {
    #[child]
    pub root: Tabs<String>,
    #[child]
    pub list: TabsList<String>,
    #[default(None)]
    pub password: Option<DynChildId>,
    #[child]
    pub account_panel: TabsContent<String>,
    #[child]
    pub password_panel: TabsContent<String>,
    #[child]
    pub locked_panel: TabsContent<String>,
    #[child]
    pub billing_panel: TabsContent<String>,
}
#[component(hierarchy:root {label action})]
pub struct Panel {
    #[child]
    pub root: Rect,
    #[child]
    pub label: Text,
    #[child]
    pub action: Button,
}
impl Panel {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        label: &str,
        id: &str,
    ) -> gfx_ui::errors::Result<()> {
        self.root.flex_direction(flex_column()).gap(px(8.0));
        self.label.text(format!("{label} details."));
        self.action.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Continue",
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.action
            .align_self(Some(align_start()))
            .automation_id(id);
        Ok(())
    }
}
pub struct GroupProps<'a> {
    pub disabled: &'a StateCell<bool>,
    pub prefix: &'a str,
    pub keep_mounted: bool,
    pub all_disabled: bool,
}
impl Group {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &TabsState<String>,
        list: &TabsListState,
        events: TabsEvents<String>,
        props: GroupProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let GroupProps {
            disabled,
            prefix,
            keep_mounted: keep,
            all_disabled,
        } = props;
        self.root.configure(ctx, state, events)?;
        self.root
            .width(px(520.0))
            .automation_id(format!("{prefix}-root"));
        let root = self.root.context();
        self.list.configure(ctx, theme, &root, list, Some(prefix))?;
        self.list.automation_id(format!("{prefix}-list"));
        let list = self.list.context()?;
        let handle = self.list.root.handle();
        handle.clear().map_err(anyhow::Error::new)?;
        for (key, label) in [
            ("account", "Account"),
            ("password", "Password"),
            ("locked", "Disabled"),
            ("billing", "Billing"),
        ] {
            let disabled = if all_disabled {
                StateCell::new(true)
            } else if key == "account" {
                disabled.clone()
            } else {
                StateCell::new(key == "locked")
            };
            let theme = theme.clone();
            let list = list.clone();
            let id = format!("{prefix}-{key}");
            let (child, _) = handle
                .push_with::<TabsTrigger<String>, _>(move |tab, ctx| {
                    tab.configure(
                        ctx,
                        &theme,
                        &list,
                        TabsTriggerProps {
                            value: key.to_owned(),
                            label,
                            accessible_name: None,
                            disabled: Some(&disabled),
                        },
                    )?;
                    tab.automation_id(&id);
                    Ok(())
                })
                .map_err(anyhow::Error::new)?;
            if key == "password" {
                self.password = Some(child);
            }
        }
        for (panel, key, label) in [
            (&mut self.account_panel, "account", "Account"),
            (&mut self.password_panel, "password", "Password"),
            (&mut self.locked_panel, "locked", "Locked"),
            (&mut self.billing_panel, "billing", "Billing"),
        ] {
            let theme = theme.clone();
            let id = format!("{prefix}-action-{key}");
            panel.configure::<Panel, _>(
                ctx,
                &root,
                TabsContentProps {
                    value: key.to_owned(),
                    keep_mounted: keep,
                    keep_mounted_source: None,
                },
                move |body, ctx| body.configure(ctx, &theme, label, &id),
            )?;
            panel.automation_id(format!("{prefix}-panel-{key}"));
        }
        Ok(())
    }
}
