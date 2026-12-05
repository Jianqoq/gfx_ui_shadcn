//! Direct authored children on the Button's painted flex surface.
use super::{Appearance, ButtonEvents, ButtonProps, ButtonSize, ButtonStyle, ButtonVariant, skin};
use crate::{
    button_group::{ButtonGroupItem, ButtonGroupMember},
    data,
    layout_direction::{LayoutDirectionReading, paragraph_direction, use_layout_direction},
    part_index::{Entries, Family, Part},
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Opacitable, Widget},
    elements::{DynChildren, Rect, SvgDescendantDefaults, SvgDescendantStyle},
    ids::ElementId,
    interaction::{PointerEvents, component_event::Activated},
    layout::StyleExt,
    macros::component,
    scene::event_ctx::EventCtx,
    text::{TextStyle, TextStyleReading, TextStyleScope, TextUnderlinePaint, TextWeight, TextWrap},
    var::StateCell,
};
use std::{collections::HashMap, rc::Rc};

/// Exposes the Rect that paints the authored content root.
pub trait ButtonContentSurface: Widget + StyleExt + Opacitable + 'static {
    fn button_surface_mut(&mut self) -> &mut Rect;
}
impl ButtonContentSurface for DynChildren {
    fn button_surface_mut(&mut self) -> &mut Rect {
        self.surface_mut()
    }
}
impl ButtonContentSurface for Rect {
    fn button_surface_mut(&mut self) -> &mut Rect {
        self
    }
}

/// Appearance and destination of a native link styled by the buttonVariants recipe.
#[derive(Clone, Copy, Default)]
pub struct ButtonLinkProps<'a> {
    pub href: &'a str,
    pub label: &'a str,
    pub accessible_name: Option<&'a str>,
    pub variant: ButtonVariant,
    pub variant_source: Option<&'a StateCell<ButtonVariant>>,
    pub size: ButtonSize,
}

/// A Button whose painted surface contains caller-authored native children.
#[component(hierarchy:root {content ring}, initialize:initialize, prepare:prepare)]
pub struct ButtonContent<W: ButtonContentSurface = DynChildren> {
    #[child]
    pub root: Rect,
    #[child]
    #[opacity]
    pub content: W,
    #[child]
    #[overlay]
    ring: Rect,
    #[default(None)]
    skin: Option<skin::Skin>,
    #[default(None)]
    authored: Option<Authored>,
    #[default(None)]
    group: Option<ButtonGroupItem>,
}

impl<W: ButtonContentSurface> ButtonContent<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let id = self.content.id();
        if self.content.button_surface_mut().id() != id {
            return Err(anyhow::anyhow!("Button content surface must be its native root").into());
        }
        let mut skin = skin::Skin::new(ctx, &self.root, &mut self.ring)?;
        skin.control
            .observe_descendant_pointer(ctx, self.root.as_ref())?;
        self.skin = Some(skin);
        self.authored = Some(Authored::new(
            ctx,
            self.root.as_ref(),
            self.content.as_ref(),
        )?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.skin.as_mut().unwrap().prepare(ctx)?;
        self.authored.as_mut().unwrap().prepare(ctx, self.root.id())
    }

    /// Configure the button. Use `accessible_name` or `label` to name the authored content.
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ButtonProps<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_appearance(
            ctx,
            theme,
            props,
            skin::Action::Button(events),
            Appearance::Recipe,
        )
    }

    pub fn configure_with_style(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ButtonProps<'_>,
        events: ButtonEvents,
        style: impl ButtonStyle,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_appearance(
            ctx,
            theme,
            props,
            skin::Action::Button(events),
            Appearance::Custom(Rc::new(style)),
        )
    }

    /// Style a real native link with the buttonVariants recipe. The navigation
    /// callback receives the authored destination on Enter and completed clicks.
    pub fn configure_link(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ButtonLinkProps<'_>,
        navigate: impl Fn(&str, &mut EventCtx<Activated>) -> anyhow::Result<()> + 'static,
    ) -> gfx_ui::errors::Result<()> {
        let destination = props.href.to_owned();
        self.configure_appearance(
            ctx,
            theme,
            ButtonProps {
                label: props.label,
                accessible_name: props.accessible_name,
                variant: props.variant,
                variant_source: props.variant_source,
                size: props.size,
                native_button: false,
                ..Default::default()
            },
            skin::Action::Link {
                href: props.href,
                events: ButtonEvents::new(move |event| navigate(&destination, event)),
            },
            Appearance::Recipe,
        )
    }

    fn configure_appearance(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ButtonProps<'_>,
        action: skin::Action<'_>,
        appearance: Appearance,
    ) -> gfx_ui::errors::Result<()> {
        if props.leading_icon.is_some() || props.trailing_icon.is_some() {
            return Err(anyhow::anyhow!("ButtonContent takes icons as native children").into());
        }
        let group = match &action {
            skin::Action::Button(_) => self.group.as_ref(),
            skin::Action::Link { .. } | skin::Action::RenderLink { .. } => None,
        };
        let skin = self.skin.as_mut().unwrap();
        let authored = self.authored.as_mut().unwrap();
        let applied = skin.configure(
            ctx,
            skin::Surfaces {
                root: &mut self.root,
                body: Some(self.content.button_surface_mut()),
                ring: &mut self.ring,
            },
            theme,
            skin::Setup {
                props,
                appearance,
                group,
                authored: Some(authored.icon_edges()),
            },
            action,
        )?;
        self.root
            .interaction_handle()
            .set_descendant_click_activation(true);
        authored.apply(
            ctx,
            self.root.id(),
            self.content.as_mut(),
            &skin.bindings,
            applied,
        )
    }
}

impl<W: ButtonContentSurface> ButtonGroupMember for ButtonContent<W> {
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        self.group = Some(item);
    }
    fn manages_group_focus() -> bool {
        true
    }
}

pub(super) struct Authored {
    icons: Part<IconHosts>,
    _body: Option<data::Provider>,
    inherited: TextStyleReading,
    direction: LayoutDirectionReading,
    metrics: Option<StateCell<super::ButtonLayout>>,
    applied_icon_size: Option<f32>,
}
impl Authored {
    pub fn icon_edges(&self) -> StateCell<skin::IconEdges> {
        self.icons.facts()
    }

    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        body: &impl Widget,
    ) -> gfx_ui::errors::Result<Self> {
        let id = root.id();
        ctx.provide_svg_descendant_style(
            id,
            SvgDescendantStyle {
                inherit_current_color: true,
                ..Default::default()
            },
        )?;
        Ok(Self {
            icons: Part::new(ctx, body, ())?,
            _body: (id != body.id())
                .then(|| data::Provider::children_host(ctx, body))
                .transpose()?,
            inherited: ctx.text_style_reader(id, TextStyleScope::Ancestors)?,
            direction: use_layout_direction(ctx, root)?,
            metrics: None,
            applied_icon_size: None,
        })
    }

    pub fn apply(
        &mut self,
        ctx: &mut BuildContext,
        owner: ElementId,
        surface: &mut impl StyleExt,
        scope: &crate::bindings::Bindings,
        applied: skin::Applied,
    ) -> gfx_ui::errors::Result<()> {
        let direction = self.direction.source();
        let flow = scope.cell([direction.dependency()], move || {
            direction.get_val().unwrap_or_default()
        });
        surface.layout_direction(&flow);
        let parent = self.inherited.source();
        let ink = applied.ink.clone();
        let metrics = applied.metrics.clone();
        let text = scope.value(
            [
                parent.dependency(),
                flow.dependency(),
                ink.dependency(),
                metrics.dependency(),
            ],
            move || {
                let metrics = metrics.get_val();
                TextStyle {
                    family: parent.get_ref().family.or(Some(FONT_FAMILY)),
                    direction: Some(paragraph_direction(flow.get_val())),
                    font_size: Some(metrics.font),
                    line_height: Some(metrics.line.into()),
                    weight: Some(TextWeight::MEDIUM),
                    color: Some(Brush::Solid(ink.get_val())),
                    wrap: Some(TextWrap::None),
                    ..Default::default()
                }
            },
        );
        ctx.provide_default_text_style(owner, &text)?;
        let ink = applied.ink;
        let underline = applied.underline;
        let underline_paint = scope.cell([ink.dependency(), underline.dependency()], move || {
            underline.get_val().map(|underline| TextUnderlinePaint {
                underline,
                color: ink.get_val(),
            })
        });
        ctx.provide_text_underline(owner, underline_paint.as_state())?;
        self.metrics = Some(applied.metrics);
        Ok(())
    }

    pub fn prepare(
        &mut self,
        ctx: &mut BuildContext,
        owner: ElementId,
    ) -> gfx_ui::errors::Result<()> {
        self.icons.prepare(ctx)?;
        self.inherited.prepare(ctx)?;
        self.direction.prepare(ctx)?;
        if let Some(metrics) = &self.metrics {
            let size = metrics.get_val().icon;
            if self.applied_icon_size != Some(size) {
                ctx.provide_svg_descendant_defaults(
                    owner,
                    SvgDescendantDefaults {
                        size: Some([size; 2]),
                        flex_shrink: Some(0.0),
                        pointer_events: Some(PointerEvents::None),
                    },
                )?;
                self.applied_icon_size = Some(size);
            }
        }
        Ok(())
    }
}

struct IconHosts;
impl Family for IconHosts {
    const NAME: &'static str = "Button content";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = ();
    type Scope = ();
    type Facts = skin::IconEdges;

    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Self::Facts>> {
        let mut facts = HashMap::with_capacity(live.len());
        for &id in live.keys() {
            let size = ctx.tree.node(id)?.size();
            facts.insert(
                id,
                skin::IconEdges {
                    laid_out: size.0 > 0.0 && size.1 > 0.0,
                    ..Default::default()
                },
            );
        }
        for (id, edge) in data.matching_values(ctx, "icon", &["inline-start", "inline-end"]) {
            for ancestor in data.source_ancestors(ctx, id)?.skip(1) {
                if let Some(markers) = facts.get_mut(&ancestor) {
                    markers.start |= edge == "inline-start";
                    markers.end |= edge == "inline-end";
                }
            }
        }
        Ok(facts)
    }
}
