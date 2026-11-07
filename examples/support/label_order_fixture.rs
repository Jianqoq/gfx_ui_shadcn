//! Actual retained label controls, reordered through the native dynamic-child API.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        Command,
        build::{BuildContext, Widget},
        elements::{DynChildrenHandle, Rect},
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::StateCell,
    },
    label::{Label, LabelProps},
    theme::Theme,
};
#[component(hierarchy:root {label})]
pub struct Scene {
    #[child]
    pub root: Rect,
    #[child]
    pub label: Label,
}
pub fn add(
    content: &DynChildrenHandle,
    link: gfx_ui_shadcn::label::LabelLink,
    theme: Theme,
    name: &'static str,
    first: bool,
    disabled: StateCell<bool>,
) -> anyhow::Result<gfx_ui_shadcn::gfx_ui::elements::DynChildId> {
    let setup = move |button: &mut Box<Button>, ctx: &mut BuildContext| {
        button.configure(
            ctx,
            &theme,
            ButtonProps {
                label: name,
                disabled: Some(&disabled),
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        button.automation_id(name);
        link.connect(ctx, button.as_mut())?;
        Ok(())
    };
    Ok(if first {
        content.insert_with::<Button, _>(0, setup)?
    } else {
        content.push_with::<Button, _>(setup)?
    }
    .0)
}
impl Scene {
    pub fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> anyhow::Result<()> {
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .color(theme.tokens.get_val().background)
            .flex_direction(flex_column());
        self.label.configure(
            ctx,
            theme,
            LabelProps {
                text: "Choices",
                has_custom_content: true,
                ..Default::default()
            },
        )?;
        self.label.automation_id("label");
        self.label.text.automation_id("caption");
        let disabled = StateCell::new(false);
        let content = self.label.content.handle();
        let first = add(
            &content,
            self.label.link(),
            theme.clone(),
            "First",
            false,
            disabled.clone(),
        )?;
        let second = add(
            &content,
            self.label.link(),
            theme.clone(),
            "Second",
            false,
            StateCell::new(false),
        )?;
        let reorder = content.clone();
        ctx.register_command(
            self.id(),
            &Command::new("label.reorder", "Move second control first", move |_| {
                reorder.move_child(second, 0).map_err(anyhow::Error::new)?;
                Ok(())
            }),
        )?;
        let reorder = content.clone();
        ctx.register_command(
            self.id(),
            &Command::new(
                "label.restore",
                "Move original first control first",
                move |_| {
                    reorder.move_child(first, 0).map_err(anyhow::Error::new)?;
                    Ok(())
                },
            ),
        )?;
        ctx.register_command(
            self.id(),
            &Command::new("label.disable", "Disable first control", move |_| {
                disabled.set_if_changed(true);
                Ok(())
            }),
        )?;
        let inserted = StateCell::new(None);
        let added = inserted.clone();
        let link = self.label.link();
        let theme = theme.clone();
        let create = content.clone();
        ctx.register_command(
            self.id(),
            &Command::new("label.insert", "Insert a new first control", move |_| {
                let id = add(
                    &create,
                    link.clone(),
                    theme.clone(),
                    "Inserted",
                    true,
                    StateCell::new(false),
                )?;
                added.set(Some(id));
                Ok(())
            }),
        )?;
        ctx.register_command(
            self.id(),
            &Command::new("label.remove", "Remove inserted control", move |_| {
                if let Some(id) = inserted.get_val() {
                    content.remove(id).map_err(anyhow::Error::new)?;
                    inserted.set(None);
                }
                Ok(())
            }),
        )?;
        Ok(())
    }
}
