//! Apply the pinned Content style to the actual native render root.
use super::{
    context::{Kind, Part},
    skin,
};
use crate::{
    data::{self, SourceElement},
    dialog::DialogButton,
    interaction::VisualObservers,
    prose::TextLink,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text},
    layout::StyleExt,
    macros::component,
    text::{TextColorReading, TextColorScope},
    var::State,
};

pub type BubbleContent = BubbleContentRender<DynChildren>;

/// Source declarations for the content component and its authored replacement element.
#[derive(Clone, Copy)]
pub struct BubbleContentRenderProps<'a> {
    pub element: SourceElement,
    pub attributes: Option<&'a State<data::Attributes>>,
    pub render_attributes: Option<&'a State<data::Attributes>>,
}

impl Default for BubbleContentRenderProps<'_> {
    fn default() -> Self {
        Self {
            element: SourceElement::Other,
            attributes: None,
            render_attributes: None,
        }
    }
}

/// A custom native part whose paintable surface owns its actual layout identity.
pub trait BubbleContentSurface: Widget + StyleExt + 'static {
    fn bubble_surface_mut(&mut self) -> &mut Rect;

    fn bubble_caption_mut(&mut self) -> Option<&mut Text> {
        None
    }

    fn bubble_focus_style(&mut self, _enabled: bool) {}
}

impl BubbleContentSurface for Rect {
    fn bubble_surface_mut(&mut self) -> &mut Rect {
        self
    }
}
impl BubbleContentSurface for DynChildren {
    fn bubble_surface_mut(&mut self) -> &mut Rect {
        self.surface_mut()
    }
}
impl BubbleContentSurface for DialogButton {
    fn bubble_surface_mut(&mut self) -> &mut Rect {
        self.root.as_mut()
    }

    fn bubble_caption_mut(&mut self) -> Option<&mut Text> {
        Some(self.label.as_mut())
    }

    fn bubble_focus_style(&mut self, enabled: bool) {
        self.use_external_outline(enabled);
    }
}
impl BubbleContentSurface for TextLink {
    fn bubble_surface_mut(&mut self) -> &mut Rect {
        self.root.as_mut()
    }

    fn bubble_caption_mut(&mut self) -> Option<&mut Text> {
        Some(self.label.as_mut())
    }

    fn bubble_focus_style(&mut self, enabled: bool) {
        self.use_external_outline(enabled);
    }
}

/// The BubbleContent recipe on a caller-owned native button, anchor or generic surface.
#[component(hierarchy:root, initialize:initialize, prepare:prepare)]
pub struct BubbleContentRender<W: BubbleContentSurface = DynChildren> {
    #[child]
    pub root: W,
    #[default(None)]
    pub(super) part: Option<Part>,
    #[default(None)]
    data: Option<data::Provider>,
    #[default(VisualObservers::default())]
    observers: VisualObservers,
    #[default(false)]
    render: bool,
    #[default(false)]
    action_policy: bool,
    #[default(None)]
    inherited: Option<TextColorReading>,
}

impl BubbleContent {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        self.bind(ctx, theme, None)
    }
}

impl<W: BubbleContentSurface> BubbleContentRender<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let owner = self.root.id();
        if self.root.bubble_surface_mut().id() != owner {
            return Err(anyhow::anyhow!("BubbleContent surface must own the render root").into());
        }
        let mut part = Part::new(ctx, self.root.as_ref(), Kind::Content)?;
        part.verify_layout_inputs(ctx)?;
        self.part = Some(part);
        self.data = Some(data::Provider::new(ctx, self.root.as_ref())?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.prepare(ctx)?;
        if self.render {
            self.inherited.as_ref().unwrap().prepare(ctx)?;
            let action = is_action(part.facts().get_val().content_element);
            self.set_action_policy(action);
            if action {
                self.observers.prepare(ctx, self.root.as_mut())?;
            }
        }
        Ok(())
    }

    fn set_action_policy(&mut self, enabled: bool) {
        if self.action_policy != enabled {
            self.root
                .interaction_handle()
                .set_hover_when_disabled(enabled);
            self.root.bubble_focus_style(enabled);
            self.action_policy = enabled;
        }
    }

    /// Apply the source tag's styles after setting up the native render root.
    pub fn configure_render(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        element: SourceElement,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_render_with(
            ctx,
            theme,
            BubbleContentRenderProps {
                element,
                ..Default::default()
            },
        )
    }

    /// Apply authored render attributes after the content caller's attributes, key by key.
    /// A render declaration can remove a key through Attributes::without.
    pub fn configure_render_with(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: BubbleContentRenderProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.bind(ctx, theme, Some(props))
    }

    fn bind(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: Option<BubbleContentRenderProps<'_>>,
    ) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().validate(ctx)?;
        let element = props.map(|props| props.element);
        self.set_action_policy(is_action(element));
        let part = self.part.as_ref().unwrap();
        let scope = &part.bindings;
        scope.clear();
        let data = self.data.as_ref().unwrap();
        data.set_source_element(Some(element.unwrap_or(SourceElement::Other)));
        let base = data::Attributes::default().with("slot", "bubble-content");
        let props = props.unwrap_or_default();
        let caller = props.attributes.cloned();
        let rendered = props.render_attributes.cloned();
        let inputs = [
            caller.as_ref().map(|source| source.dependency()),
            rendered.as_ref().map(|source| source.dependency()),
        ];
        if inputs.iter().any(Option::is_some) {
            let attributes = scope.value(inputs.into_iter().flatten(), move || {
                let mut actual = base.clone();
                if let Some(caller) = &caller {
                    actual.overlay(&caller.get_ref());
                }
                if let Some(rendered) = &rendered {
                    actual.overlay(&rendered.get_ref());
                }
                actual
            });
            data.bind(ctx, attributes.as_state())?;
        } else {
            data.bind(ctx, &State::new(base))?;
        }
        if self.render && element.is_none() {
            self.root.bubble_surface_mut().clear_ring();
        }
        self.render = element.is_some();
        let paint = if self.render {
            if self
                .inherited
                .as_ref()
                .is_none_or(|reader| !reader.is_alive())
            {
                self.inherited =
                    Some(ctx.text_color_reader(self.root.id(), TextColorScope::Ancestors)?);
            }
            let inherited = self.inherited.as_ref().unwrap();
            inherited.prepare(ctx)?;
            if is_action(element) {
                // An authored control may have reinstalled its own handlers.
                self.observers.prepare(ctx, self.root.as_mut())?;
            }
            Some((&self.observers, inherited))
        } else {
            None
        };
        skin::content(ctx, self.root.as_mut(), part, theme, paint)
    }
}

pub(super) fn is_action(element: Option<SourceElement>) -> bool {
    matches!(element, Some(SourceElement::Button | SourceElement::Link))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        bubble::{Bubble, BubbleProps, BubbleVariant},
        button::ButtonEvents,
        dialog::{DialogAction, DialogActionState, DialogButtonProps},
        prose::{TextLinkEvents, TextLinkProps},
    };
    use gfx_ui::{
        motion::MotionPolicy,
        semantics::SemanticRole,
        testing::{settled_semantic_snapshot, with_build_context},
        var::StateCell,
    };

    #[component(hierarchy: bubble { button link placeholder disabled })]
    struct Host {
        #[child]
        bubble: Bubble,
        #[child]
        button: BubbleContentRender<DialogButton>,
        #[child]
        link: BubbleContentRender<TextLink>,
        #[child]
        placeholder: BubbleContentRender<TextLink>,
        #[child]
        disabled: BubbleContentRender<DialogButton>,
    }

    #[test]
    fn render_uses_the_retained_native_controls_and_one_focus_ring() {
        with_build_context(|ctx| {
            let mut host = Host::build(ctx).unwrap();
            let theme = Theme::default();
            theme.motion.set(MotionPolicy::Instant);
            host.bubble
                .configure(
                    ctx,
                    BubbleProps {
                        variant: BubbleVariant::Muted,
                        ..Default::default()
                    },
                )
                .unwrap();

            for (button, id, disabled) in [
                (&mut host.button, "action", false),
                (&mut host.disabled, "disabled", true),
            ] {
                button
                    .root
                    .configure_action(
                        ctx,
                        &theme,
                        DialogButtonProps {
                            label: id,
                            ..Default::default()
                        },
                        DialogActionState {
                            disabled: &StateCell::new(disabled),
                            expanded: None,
                            has_popup: false,
                        },
                        ButtonEvents::default(),
                    )
                    .unwrap();
                button.root.root.automation_id(id);
                button
                    .configure_render(ctx, &theme, SourceElement::Button)
                    .unwrap();
                assert_eq!(button.id(), button.root.root.id());
            }

            for (link, id, href) in [
                (&mut host.link, "link", Some("#destination")),
                (&mut host.placeholder, "placeholder", None),
            ] {
                link.root
                    .configure(
                        ctx,
                        &theme,
                        None,
                        TextLinkProps {
                            label: id,
                            href,
                            ..Default::default()
                        },
                        href.map(|_| TextLinkEvents::new(|_, _| Ok(())))
                            .unwrap_or_default(),
                    )
                    .unwrap();
                link.root.root.automation_id(id);
                link.configure_render(ctx, &theme, SourceElement::Link)
                    .unwrap();
                assert_eq!(link.id(), link.root.root.id());
            }

            let snap = settled_semantic_snapshot(host.as_mut(), ctx, (400., 300.)).unwrap();
            for (id, role, enabled) in [
                ("action", SemanticRole::Button, true),
                ("disabled", SemanticRole::Button, false),
                ("link", SemanticRole::Link, true),
                ("placeholder", SemanticRole::Label, false),
            ] {
                let node = snap.unique_node_by_automation_id(id).unwrap();
                assert_eq!(node.role, role, "{id}");
                assert_eq!(node.focusable, enabled, "{id}");
                assert_eq!(node.invokable, enabled, "{id}");
            }

            assert_eq!(host.button.root.root.get_ring_width(), Some(0.));
            assert_eq!(host.link.root.root.get_ring_width(), Some(0.));
            host.button.observers.focused.set(true);
            host.link.observers.focused.set(true);
            assert_eq!(host.button.root.root.get_ring_width(), Some(3.));
            assert_eq!(host.link.root.root.get_ring_width(), Some(3.));
            assert!(host.button.root.root.get_outlines().is_empty());
            // The adapter retires only the platform-provided outline. Authored paint stays live.
            host.button
                .root
                .root
                .outlines(vec![gfx_ui::props::RectOutlineLayer::new(
                    1.0,
                    gfx_ui::Color::BLACK,
                )]);
            host.button
                .configure_render(ctx, &theme, SourceElement::Button)
                .unwrap();
            assert_eq!(host.button.root.root.get_outlines().len(), 1);
            assert_eq!(host.button.root.root.get_ring_width(), Some(3.));
            let link_id = host.link.id();
            host.link
                .configure_render(ctx, &theme, SourceElement::Other)
                .unwrap();
            settled_semantic_snapshot(host.as_mut(), ctx, (400., 300.)).unwrap();
            assert_eq!(host.link.id(), link_id);
            assert_eq!(host.link.root.root.get_ring_width(), Some(0.));
        });
    }
}
