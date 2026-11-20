//! Independently composable parts from the pinned Base Breadcrumb. Navigation belongs to the host.
mod decoration;
mod link;
pub use crate::prose::{
    TextLinkEvents as BreadcrumbLinkEvents, TextLinkProps as BreadcrumbLinkProps,
};
use crate::{
    bindings::Bindings,
    layout_direction::{LayoutDirection, LayoutDirectionReading, use_layout_direction},
    style::Style,
    theme::Theme,
};
pub use decoration::{BreadcrumbEllipsis, BreadcrumbSeparator};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text},
    layout::{LayoutTreeScope, StyleExt},
    lib::taffy::{Display, FlexWrap},
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    text::{TextAlignDirection, TextStyle, TextWeight, TextWrap},
    var::{State, StateCell},
};
pub use link::{BreadcrumbLink, BreadcrumbLinkRenderProps};

fn bind_layout_direction(
    root: &mut impl StyleExt,
    direction: &LayoutDirectionReading,
    bindings: &Bindings,
) {
    let flow = direction.source();
    root.layout_direction(&bindings.cell([flow.dependency()], move || {
        flow.get_val().unwrap_or_default()
    }));
}
fn validate_owner(
    ctx: &BuildContext,
    owner: gfx_ui::ids::ElementId,
    scope: &Option<LayoutTreeScope>,
) -> anyhow::Result<()> {
    anyhow::ensure!(
        scope.as_ref() == Some(ctx.tree.scope()) && ctx.tree.has_node(owner),
        "Breadcrumb part belongs to another window or has retired"
    );
    Ok(())
}

#[component(hierarchy:root)]
pub struct Breadcrumb<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: W,
}
impl<W: Widget + StyleExt + 'static> Breadcrumb<W> {
    pub fn configure(&mut self, accessible_name: Option<&str>) {
        self.root
            .display(Display::Block)
            .semantic_role(SemanticRole::Navigation)
            .accessible_name(accessible_name.unwrap_or("breadcrumb"));
    }
}

#[component(hierarchy:root, initialize:initialize, prepare:prepare)]
pub struct BreadcrumbList<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: W,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(StateCell::new(0.0))]
    viewport: StateCell<f32>,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
    #[default(None)]
    window: Option<LayoutTreeScope>,
}
impl<W: Widget + StyleExt + 'static> BreadcrumbList<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.window = Some(ctx.tree.scope().clone());
        self.bindings.attach(ctx, self.id())?;
        self.direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        let viewport = self.viewport.clone();
        self.root.on_viewport_resize_before_layout(ctx, move |e| {
            viewport.set_if_changed(e.window_size()?.0);
            Ok(())
        });
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if let Some(size) = ctx.viewport_size() {
            self.viewport.set_if_changed(size.0);
        }
        self.direction.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        validate_owner(ctx, self.id(), &self.window)?;
        self.bindings.clear();
        let direction = self.direction.as_ref().unwrap();
        bind_layout_direction(self.root.as_mut(), direction, &self.bindings);
        let (style, viewport) = (theme.style.clone(), self.viewport.clone());
        self.root
            .display(Display::Flex)
            .flex_direction(flex_row())
            .flex_wrap(FlexWrap::Wrap)
            .align_items(align_center())
            .semantic_role(SemanticRole::List)
            .gap(
                &self
                    .bindings
                    .cell([style.dependency(), viewport.dependency()], move || {
                        gfx_ui::lib::taffy::LengthPercentage::length(
                            if style.get_val() == Style::Vega && viewport.get_val() >= 640.0 {
                                10.0
                            } else {
                                6.0
                            },
                        )
                    }),
            );
        let tokens = theme.tokens.clone();
        let flow = direction.source();
        ctx.provide_default_text_style(
            self.id(),
            self.bindings
                .value([tokens.dependency(), flow.dependency()], move || {
                    TextStyle {
                        font_size: Some(14.0),
                        line_height: Some(20.0.into()),
                        // CSS overflow-wrap: break-word keeps whole-word min-content sizing.
                        wrap: Some(TextWrap::BreakWord),
                        align_direction: flow.get_val().map(|direction| match direction {
                            LayoutDirection::Ltr => TextAlignDirection::Ltr,
                            LayoutDirection::Rtl => TextAlignDirection::Rtl,
                        }),
                        color: Some(Brush::Solid(tokens.get_val().muted_foreground)),
                        ..Default::default()
                    }
                }),
        )?;
        Ok(())
    }
}

#[component(hierarchy:root, initialize:initialize, prepare:prepare)]
pub struct BreadcrumbItem<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: W,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
}
impl<W: Widget + StyleExt + 'static> BreadcrumbItem<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)
    }

    pub fn configure(&mut self, theme: &Theme) {
        self.bindings.clear();
        bind_layout_direction(
            self.root.as_mut(),
            self.direction.as_ref().unwrap(),
            &self.bindings,
        );
        let style = theme.style.clone();
        self.root
            .flex_direction(flex_row())
            .align_items(align_center())
            .semantic_role(SemanticRole::ListItem)
            .gap(&self.bindings.cell([style.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                    4.0
                } else {
                    6.0
                })
            }));
    }
}

#[derive(Clone, Copy, Default)]
pub struct BreadcrumbPageProps<'a> {
    pub label: &'a str,
    pub label_source: Option<&'a State<String>>,
    pub accessible_name: Option<&'a str>,
}
#[component(hierarchy:root {content}, initialize:initialize)]
pub struct BreadcrumbPage<W: Widget + StyleExt + 'static = Text> {
    #[child]
    pub root: Rect,
    #[child]
    pub content: W,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    window: Option<LayoutTreeScope>,
}
impl<W: Widget + StyleExt + 'static> BreadcrumbPage<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.window = Some(ctx.tree.scope().clone());
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure_custom(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        accessible_name: impl Into<gfx_ui::semantics::SemanticText>,
    ) -> gfx_ui::errors::Result<()> {
        validate_owner(ctx, self.id(), &self.window)?;
        self.bindings.clear();
        self.root
            .flex_direction(flex_row())
            .semantic_role(SemanticRole::Link)
            .semantic_current_page(true)
            .accessible_name(accessible_name);
        self.root.semantics_handle().set_disabled(true);
        let tokens = theme.tokens.clone();
        ctx.provide_default_text_style(
            self.id(),
            self.bindings
                .value([tokens.dependency()], move || TextStyle {
                    weight: Some(TextWeight::NORMAL),
                    color: Some(Brush::Solid(tokens.get_val().foreground)),
                    ..Default::default()
                }),
        )?;
        Ok(())
    }
}
impl BreadcrumbPage<Text> {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: BreadcrumbPageProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        // Raw native Text is paint, not an implicit DOM text node. Keep its current-page name
        // and visible label on the same source instead of leaving an unnamed disabled Link.
        let label = props
            .label_source
            .cloned()
            .unwrap_or_else(|| State::new(props.label.to_owned()));
        if let Some(name) = props.accessible_name {
            self.configure_custom(ctx, theme, name)?;
        } else {
            self.configure_custom(ctx, theme, &label)?;
        }
        // Give the native text the current-page element's assigned inline width.
        self.content.min_width(px(0.0)).text(&label);
        Ok(())
    }
}
