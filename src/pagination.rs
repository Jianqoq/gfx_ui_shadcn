//! Composable native parts from the official Base Pagination. Applications own navigation.
mod authored;
mod direction;
use crate::{
    bindings::Bindings,
    button::{
        Button, ButtonEvents, ButtonProps, ButtonRenderLink, ButtonSize, ButtonStyleHandle,
        ButtonVariant,
    },
    data::{Attributes, Provider},
    layout_direction::{LayoutDirection, LayoutDirectionReading, use_layout_direction},
    source_whitespace::collapse_inline_literal,
    style::Style,
    theme::Theme,
};
pub use authored::{PaginationLinkRender, PaginationLinkRenderProps};
use direction::SidePadding;
pub use direction::{PaginationDirectionProps, PaginationNext, PaginationPrevious};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Svg},
    interaction::ActivationKeys,
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    text::{TextColorReading, TextColorScope},
    var::{State, StateCell},
};

const MORE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/></svg>"#;

#[component(hierarchy:root,initialize:initialize)]
pub struct Pagination {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    slot: Option<Provider>,
}
impl Pagination {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.slot = Some(Provider::slot(ctx, self.root.as_ref(), "pagination")?);
        // mx-auto centers the landmark itself when its width is constrained.
        // Install layout defaults once so renaming it leaves authored styles intact.
        self.root
            .width(pct(100.0))
            .margin_left(auto())
            .margin_right(auto())
            .flex_direction(flex_row())
            .justify_content(justify_center())
            .semantic_role(SemanticRole::Navigation);
        Ok(())
    }
    pub fn configure(&mut self, accessible_name: Option<&str>) {
        self.root
            .accessible_name(accessible_name.unwrap_or("pagination"));
    }
}
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct PaginationContent {
    #[child]
    pub root: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
    #[default(None)]
    slot: Option<Provider>,
}
impl PaginationContent {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        self.slot = Some(Provider::slot(
            ctx,
            self.root.as_ref(),
            "pagination-content",
        )?);
        self.bindings.attach(ctx, self.id())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)
    }

    pub fn configure(&mut self, theme: &Theme, rtl: Option<&StateCell<bool>>) {
        self.bindings.clear();
        let style = theme.style.clone();
        self.root
            .semantic_role(SemanticRole::List)
            .align_items(align_center())
            .gap(&self.bindings.cell([style.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                    2.0
                } else {
                    4.0
                })
            }));
        let flow = StateCell::default();
        bind_layout_flow(&self.bindings, self.direction.as_ref().unwrap(), rtl, &flow);
        self.root.flex_direction(flex_row()).layout_direction(&flow);
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct PaginationItem {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    slot: Option<Provider>,
}
impl PaginationItem {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.slot = Some(Provider::slot(ctx, self.root.as_ref(), "pagination-item")?);
        Ok(())
    }
    pub fn configure(&mut self) {
        self.root.semantic_role(SemanticRole::ListItem);
    }
}

/// How a pagination anchor obtains its destination.
#[derive(Clone, Copy, Default)]
pub enum PaginationDestination<'a> {
    /// The application handles page navigation in ButtonEvents.
    #[default]
    Application,
    /// An anchor without href: pointer clicks are delivered, Enter and Space do not click it.
    Placeholder,
    /// An authored href with a host-provided navigation default.
    Link(&'a ButtonRenderLink<'a>),
}
impl<'a> PaginationDestination<'a> {
    fn activation_keys(self) -> ActivationKeys {
        match self {
            Self::Placeholder => ActivationKeys::None,
            _ => ActivationKeys::Enter,
        }
    }

    fn link(self) -> Option<&'a ButtonRenderLink<'a>> {
        match self {
            Self::Link(link) => Some(link),
            _ => None,
        }
    }
}

struct LinkState {
    active: StateCell<bool>,
    declared: bool,
    variant: StateCell<ButtonVariant>,
}
impl LinkState {
    fn new(active: Option<&StateCell<bool>>) -> Self {
        let declared = active.is_some();
        let active = active.cloned().unwrap_or_default();
        let variant = StateCell::new(Self::variant(active.get_val()));
        Self {
            active,
            declared,
            variant,
        }
    }

    fn variant(active: bool) -> ButtonVariant {
        if active {
            ButtonVariant::Outline
        } else {
            ButtonVariant::Ghost
        }
    }

    fn bind(
        &self,
        ctx: &BuildContext,
        scope: &Bindings,
        provider: &Provider,
        authored: Option<&State<Attributes>>,
    ) -> gfx_ui::errors::Result<()> {
        let variant = self.variant.clone();
        scope.watch(&self.active, move |value| {
            variant.set_if_changed(Self::variant(value))
        });
        let active = self.active.clone();
        let declared = self.declared;
        let authored = authored.cloned();
        let dependencies = [active.dependency()]
            .into_iter()
            .chain(authored.iter().map(State::dependency))
            .collect::<Vec<_>>();
        let attributes = scope.value(dependencies, move || {
            let mut attributes = Attributes::default().with("slot", "pagination-link");
            if declared {
                attributes =
                    attributes.with("active", if active.get_val() { "true" } else { "false" });
            }
            if let Some(authored) = &authored {
                attributes.overlay(&authored.get_ref());
            }
            attributes
        });
        provider.bind(ctx, attributes.as_state())?;
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub struct PaginationLinkProps<'a> {
    pub label: &'a str,
    pub destination: PaginationDestination<'a>,
    pub is_active: Option<&'a StateCell<bool>>,
    pub disabled: Option<&'a StateCell<bool>>,
    pub size: ButtonSize,
    pub accessible_name: Option<&'a str>,
    pub leading_icon: Option<&'a str>,
    pub trailing_icon: Option<&'a str>,
}
impl Default for PaginationLinkProps<'_> {
    fn default() -> Self {
        Self {
            label: "",
            destination: PaginationDestination::Application,
            is_active: None,
            disabled: None,
            size: ButtonSize::Icon,
            accessible_name: None,
            leading_icon: None,
            trailing_icon: None,
        }
    }
}
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct PaginationLink {
    #[child]
    pub root: Button,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    source_element: Option<crate::data::Provider>,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
}
impl PaginationLink {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        // The source styles an anchor using Button. Publish the anchor on that same root.
        self.source_element = Some(crate::data::Provider::link(ctx, self.root.as_ref())?);
        self.direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)
    }

    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: PaginationLinkProps<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_inner(ctx, theme, props, events, None)
    }

    fn configure_inner(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: PaginationLinkProps<'_>,
        events: ButtonEvents,
        sides: Option<SidePadding>,
    ) -> gfx_ui::errors::Result<()> {
        let state = LinkState::new(props.is_active);
        let flow = sides.as_ref().map(|sides| sides.flow.clone());
        let style = sides.map(ButtonStyleHandle::new);
        // Plain page text and directional captions share the source's whitespace
        // rules. Button derives both intrinsic width and the fallback name here.
        let label = collapse_inline_literal(props.label);
        let button = ButtonProps {
            label: &label,
            style: style.as_ref(),
            size: props.size,
            disabled: props.disabled,
            leading_icon: props.leading_icon,
            trailing_icon: props.trailing_icon,
            accessible_name: props.accessible_name,
            variant_source: Some(&state.variant),
            activation_keys: props.destination.activation_keys(),
            ..Default::default()
        };
        // The styled anchor has a Button accessibility role, but is neither a native form
        // button nor a label target. Its href, if present, is an independent default action.
        self.root
            .configure_anchor(ctx, theme, button, props.destination.link(), events)?;
        self.bindings.clear();
        let flow = flow.unwrap_or_else(|| {
            let flow = StateCell::default();
            bind_layout_flow(
                &self.bindings,
                self.direction.as_ref().unwrap(),
                None,
                &flow,
            );
            flow
        });
        self.root.surface.layout_direction(&flow);
        state.bind(
            ctx,
            &self.bindings,
            self.source_element.as_ref().unwrap(),
            None,
        )?;
        self.root.root.semantic_current_page(&state.active);
        Ok(())
    }
}

fn bind_layout_flow(
    bindings: &Bindings,
    direction: &LayoutDirectionReading,
    explicit: Option<&StateCell<bool>>,
    flow: &StateCell<LayoutDirection>,
) {
    let flow = flow.clone();
    if let Some(explicit) = explicit {
        bindings.watch(explicit, move |rtl| {
            flow.set_if_changed(if rtl {
                LayoutDirection::Rtl
            } else {
                LayoutDirection::Ltr
            });
        });
    } else {
        bindings.watch(&direction.source(), move |direction| {
            flow.set_if_changed(direction.unwrap_or_default());
        });
    }
}

#[component(hierarchy:root {icon},initialize:initialize,prepare:prepare)]
pub struct PaginationEllipsis {
    #[child]
    pub root: Rect,
    #[child]
    pub icon: Svg,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    slot: Option<Provider>,
    #[default(None)]
    foreground: Option<TextColorReading>,
}
impl PaginationEllipsis {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.slot = Some(Provider::slot(
            ctx,
            self.root.as_ref(),
            "pagination-ellipsis",
        )?);
        self.foreground =
            Some(ctx.text_color_reader(self.icon.id(), TextColorScope::SelfAndAncestors)?);
        self.bindings.attach(ctx, self.id())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.foreground.as_ref().unwrap().prepare(ctx)?;
        Ok(())
    }
    pub fn configure(&mut self, theme: &Theme) -> gfx_ui::errors::Result<()> {
        let document =
            gfx_ui::elements::SvgDocument::parse(MORE, theme.tokens.get_val().foreground)?;
        self.bindings.clear();
        let style = theme.style.clone();
        let side = self.bindings.cell([style.dependency()], move || {
            gfx_ui::lib::taffy::Dimension::length(if style.get_val() == Style::Nova {
                32.0
            } else {
                36.0
            })
        });
        self.root
            .width(&side)
            .height(&side)
            .flex_shrink(0.0)
            .align_items(align_center())
            .justify_content(justify_center());
        self.root.semantics_handle().set_excluded(true);
        // Lucide paints the dots with currentColor. Observe the local text cascade and
        // use the theme token when the standalone component has no solid declaration.
        let foreground = self.foreground.as_ref().unwrap().source();
        let tokens = theme.tokens.clone();
        let color = self
            .bindings
            .cell(
                [foreground.dependency(), tokens.dependency()],
                move || match foreground.get_ref().as_ref() {
                    Some(Brush::Solid(color)) => *color,
                    _ => tokens.get_val().foreground,
                },
            );
        self.icon
            .document(document)
            .width(px(16.0))
            .height(px(16.0))
            .current_color(&color);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{DataAttributes, Reading};
    use gfx_ui::testing::with_build_context;
    use std::rc::Rc;

    #[test]
    fn source_slots_live_on_the_actual_structural_roots() {
        with_build_context(|ctx| {
            let nav = DataAttributes::<Pagination>::build(ctx).unwrap();
            let list = PaginationContent::build(ctx).unwrap();
            let item = PaginationItem::build(ctx).unwrap();
            let ellipsis = PaginationEllipsis::build(ctx).unwrap();
            let redraw = nav.get_base().get_redraw_signal();
            let reader = Reading::new(ctx, Rc::downgrade(&redraw));
            for (id, expected) in [
                (nav.id(), "pagination"),
                (list.id(), "pagination-content"),
                (item.id(), "pagination-item"),
                (ellipsis.id(), "pagination-ellipsis"),
            ] {
                assert_eq!(
                    reader.read(ctx, id, "slot", str::to_owned).as_deref(),
                    Some(expected)
                );
            }
            let authored = State::new(Attributes::default().with("slot", "custom"));
            nav.configure(ctx, &authored).unwrap();
            assert_eq!(
                reader.read(ctx, nav.id(), "slot", str::to_owned).as_deref(),
                Some("custom")
            );
            authored.set(Attributes::default());
            assert_eq!(
                reader.read(ctx, nav.id(), "slot", str::to_owned).as_deref(),
                Some("pagination")
            );
        });
    }
}
