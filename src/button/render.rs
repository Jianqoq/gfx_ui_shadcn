//! The caller's widget is the logical, semantic and painted Button root.
use super::{
    Appearance, ButtonContentSurface, ButtonEvents, ButtonFormProps, ButtonProps, ButtonStyle,
    content::Authored, skin,
};
use crate::{
    button_group::{ButtonGroupItem, ButtonGroupMember},
    data::{Attributes, Provider},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    interaction::component_event::Activated,
    macros::component,
    scene::event_ctx::EventCtx,
    var::State,
};
use std::rc::Rc;

type Navigate = dyn Fn(&str, &mut EventCtx<Activated>) -> anyhow::Result<()>;

/// Destination and native default action for an authored anchor root.
pub struct ButtonRenderLink<'a> {
    pub(super) href: &'a str,
    pub(super) navigate: Rc<Navigate>,
}

impl<'a> ButtonRenderLink<'a> {
    pub fn new(
        href: &'a str,
        navigate: impl Fn(&str, &mut EventCtx<Activated>) -> anyhow::Result<()> + 'static,
    ) -> Self {
        Self {
            href,
            navigate: Rc::new(navigate),
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct ButtonRenderProps<'a> {
    pub button: ButtonProps<'a>,
    /// Author-supplied form fields, including the native type, take precedence.
    pub authored_form: Option<ButtonFormProps<'a>>,
    /// Attributes from the authored element override matching recipe attributes.
    pub attributes: Option<&'a State<Attributes>>,
    /// Applies the Button recipe to an anchor and supplies its navigation default.
    pub link: Option<&'a ButtonRenderLink<'a>>,
}

#[component(hierarchy:root {ring}, initialize:initialize, prepare:prepare)]
pub struct ButtonRender<W: ButtonContentSurface = DynChildren> {
    #[child]
    #[opacity]
    pub root: W,
    #[child]
    #[overlay]
    ring: Rect,
    #[default(None)]
    skin: Option<skin::Skin>,
    #[default(None)]
    authored: Option<Authored>,
    #[default(None)]
    attributes: Option<Provider>,
    #[default(None)]
    group: Option<ButtonGroupItem>,
}

impl<W: ButtonContentSurface> ButtonRender<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let root = self.root.as_mut();
        let id = root.id();
        let surface = root.button_surface_mut();
        if surface.id() != id {
            return Err(
                anyhow::anyhow!("ButtonRender requires a surface on the authored root").into(),
            );
        }
        let mut skin = skin::Skin::new(ctx, surface, &mut self.ring)?;
        skin.control.observe_descendant_pointer(ctx, root)?;
        self.skin = Some(skin);
        self.authored = Some(Authored::new(ctx, root, root)?);
        self.attributes = Some(Provider::new(ctx, root)?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.skin.as_mut().unwrap().prepare(ctx)?;
        self.authored.as_mut().unwrap().prepare(ctx, self.root.id())
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ButtonRenderProps<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_appearance(ctx, theme, props, events, Appearance::Recipe)
    }

    pub fn configure_with_style(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ButtonRenderProps<'_>,
        events: ButtonEvents,
        style: impl ButtonStyle,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_appearance(
            ctx,
            theme,
            props,
            events,
            Appearance::Custom(Rc::new(style)),
        )
    }

    fn configure_appearance(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ButtonRenderProps<'_>,
        events: ButtonEvents,
        appearance: Appearance,
    ) -> gfx_ui::errors::Result<()> {
        let mut button = props.button;
        if button.leading_icon.is_some() || button.trailing_icon.is_some() {
            return Err(anyhow::anyhow!("ButtonRender takes icons as native children").into());
        }
        let action = if let Some(link) = props.link {
            button.native_button = false;
            skin::Action::RenderLink { link, events }
        } else {
            if let Some(form) = props.authored_form {
                button.form = form;
            }
            skin::Action::Button(events)
        };
        let skin = self.skin.as_mut().unwrap();
        let authored = self.authored.as_mut().unwrap();
        let attributes = self.attributes.as_ref().unwrap();
        attributes.validate(ctx)?;
        let id = self.root.id();
        let surface = self.root.button_surface_mut();
        let applied = skin.configure(
            ctx,
            skin::Surfaces {
                root: surface,
                body: None,
                ring: &mut self.ring,
            },
            theme,
            skin::Setup {
                props: button,
                appearance,
                group: self.group.as_ref(),
                authored: Some(authored.icon_edges()),
            },
            action,
        )?;
        surface
            .interaction_handle()
            .set_descendant_click_activation(true);
        let default_attributes = State::new(Attributes::default());
        attributes.bind(ctx, props.attributes.unwrap_or(&default_attributes))?;
        authored.apply(ctx, id, self.root.as_mut(), &skin.bindings, applied)
    }
}

impl<W: ButtonContentSurface> ButtonGroupMember for ButtonRender<W> {
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        self.group = Some(item);
    }
    fn manages_group_focus() -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Reading;
    use gfx_ui::testing::{settled_semantic_snapshot, with_build_context};
    use std::rc::Weak;

    #[test]
    fn authored_attributes_override_the_recipe_on_the_retained_root() {
        with_build_context(|ctx| {
            let mut render = ButtonRender::<DynChildren>::build(ctx).unwrap();
            let id = render.root.id();
            let attributes = State::new(Attributes::default().with("slot", "authored-slot"));
            render
                .configure(
                    ctx,
                    &Theme::default(),
                    ButtonRenderProps {
                        button: ButtonProps {
                            accessible_name: Some("Archive"),
                            ..Default::default()
                        },
                        attributes: Some(&attributes),
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )
                .unwrap();
            settled_semantic_snapshot(render.as_mut(), ctx, (300.0, 100.0)).unwrap();
            let data = Reading::new(ctx, Weak::new());
            assert_eq!(render.id(), id);
            assert_eq!(
                data.value(ctx, id, "slot").as_deref(),
                Some("authored-slot")
            );
            attributes.set(Attributes::default().without("slot"));
            assert!(!data.contains(ctx, id, "slot"));
            attributes.set(Attributes::default());
            assert_eq!(data.value(ctx, id, "slot").as_deref(), Some("button"));
        });
    }
}
