//! Composable native parts from the official Base Pagination. Applications own navigation.
use crate::{
    bindings::Bindings,
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    style::Style,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Svg},
    interaction::ActivationKeys,
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    var::StateCell,
};

const LEFT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6"/></svg>"#;
const RIGHT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#;
const MORE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/></svg>"#;

#[component(hierarchy:root)]
pub struct Pagination {
    #[child]
    pub root: DynChildren,
}
impl Pagination {
    pub fn configure(&mut self, accessible_name: Option<&str>) {
        self.root
            .width(pct(100.0))
            .flex_direction(flex_row())
            .justify_content(justify_center())
            .semantic_role(SemanticRole::Navigation)
            .accessible_name(accessible_name.unwrap_or("pagination"));
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct PaginationContent {
    #[child]
    pub root: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl PaginationContent {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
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
        let rtl = rtl.cloned().unwrap_or_else(|| StateCell::new(false));
        self.root
            .flex_direction(&self.bindings.cell([rtl.dependency()], move || {
                if rtl.get_val() {
                    gfx_ui::lib::taffy::FlexDirection::RowReverse
                } else {
                    gfx_ui::lib::taffy::FlexDirection::Row
                }
            }));
    }
}
#[component(hierarchy:root)]
pub struct PaginationItem {
    #[child]
    pub root: DynChildren,
}
impl PaginationItem {
    pub fn configure(&mut self) {
        self.root.semantic_role(SemanticRole::ListItem);
    }
}

#[derive(Clone, Copy)]
pub struct PaginationLinkProps<'a> {
    pub label: &'a str,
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
            is_active: None,
            disabled: None,
            size: ButtonSize::Icon,
            accessible_name: None,
            leading_icon: None,
            trailing_icon: None,
        }
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct PaginationLink {
    #[child]
    pub root: Button,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    source_element: Option<crate::data::Provider>,
}
impl PaginationLink {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        // The source styles an anchor using Button. Publish the anchor on that same root.
        self.source_element = Some(crate::data::Provider::link(ctx, self.root.as_ref())?);
        Ok(())
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: PaginationLinkProps<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        let active = props
            .is_active
            .cloned()
            .unwrap_or_else(|| StateCell::new(false));
        let variant = StateCell::new(if active.get_val() {
            ButtonVariant::Outline
        } else {
            ButtonVariant::Ghost
        });
        self.root.configure(
            ctx,
            theme,
            ButtonProps {
                label: props.label,
                size: props.size,
                disabled: props.disabled,
                leading_icon: props.leading_icon,
                trailing_icon: props.trailing_icon,
                accessible_name: props.accessible_name,
                variant_source: Some(&variant),
                activation_keys: ActivationKeys::Enter,
                ..Default::default()
            },
            events,
        )?;
        self.bindings.clear();
        self.bindings.watch(&active, move |value| {
            variant.set_if_changed(if value {
                ButtonVariant::Outline
            } else {
                ButtonVariant::Ghost
            })
        });
        let declared_active = props.is_active.is_some();
        let source = active.clone();
        let attributes = self.bindings.value([source.dependency()], move || {
            let attributes = crate::data::Attributes::default().with("slot", "pagination-link");
            if declared_active {
                attributes.with("active", if source.get_val() { "true" } else { "false" })
            } else {
                attributes
            }
        });
        self.source_element
            .as_ref()
            .unwrap()
            .bind(ctx, attributes.as_state())?;
        self.root.root.semantic_current_page(&active);
        Ok(())
    }
}

#[derive(Clone, Copy, Default)]
pub struct PaginationDirectionProps<'a> {
    pub text: Option<&'a str>,
    pub is_active: Option<&'a StateCell<bool>>,
    pub disabled: Option<&'a StateCell<bool>>,
    pub size: ButtonSize,
    pub accessible_name: Option<&'a str>,
    /// Override the window's <640px compact-label breakpoint when embedding.
    pub compact: Option<&'a StateCell<bool>>,
    pub rtl: Option<&'a StateCell<bool>>,
}
macro_rules! direction_part {
    ($name:ident,$previous:expr) => {
        #[component(hierarchy:root,initialize:initialize)]
        pub struct $name {
            #[child]
            pub root: PaginationLink,
            #[default(Bindings::default())]
            bindings: Bindings,
        }
        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.bindings.attach(ctx, self.id())
            }
            pub fn configure(
                self: &mut Box<Self>,
                ctx: &mut BuildContext,
                theme: &Theme,
                props: PaginationDirectionProps<'_>,
                events: ButtonEvents,
            ) -> gfx_ui::errors::Result<()> {
                let text = props
                    .text
                    .unwrap_or(if $previous { "Previous" } else { "Next" });
                self.root.configure(
                    ctx,
                    theme,
                    PaginationLinkProps {
                        label: text,
                        size: props.size,
                        is_active: props.is_active,
                        disabled: props.disabled,
                        accessible_name: Some(props.accessible_name.unwrap_or(if $previous {
                            "Go to previous page"
                        } else {
                            "Go to next page"
                        })),
                        leading_icon: $previous.then_some(LEFT),
                        trailing_icon: (!$previous).then_some(RIGHT),
                    },
                    events,
                )?;
                self.bindings.clear();
                let compact = props
                    .compact
                    .cloned()
                    .unwrap_or_else(|| StateCell::new(false));
                let c = compact.clone();
                let nonempty = !text.is_empty();
                self.root.root.label.visible(
                    &self
                        .bindings
                        .cell([c.dependency()], move || !c.get_val() && nonempty),
                );
                if props.compact.is_none() {
                    self.root
                        .root
                        .root
                        .on_viewport_resize_before_layout(ctx, move |event| {
                            compact.set_if_changed(event.event.width < 640.0);
                            Ok(())
                        });
                }
                let style = theme.style.clone();
                let padding = self.bindings.cell([style.dependency()], move || {
                    gfx_ui::lib::taffy::LengthPercentage::length(
                        if style.get_val() == Style::Nova {
                            6.0
                        } else {
                            8.0
                        },
                    )
                });
                if $previous {
                    self.root.root.surface.pad_left(&padding);
                } else {
                    self.root.root.surface.pad_right(&padding);
                }
                let rtl = props.rtl.cloned().unwrap_or_else(|| StateCell::new(false));
                self.root.root.surface.flex_direction(&self.bindings.cell(
                    [rtl.dependency()],
                    move || {
                        if rtl.get_val() {
                            gfx_ui::lib::taffy::FlexDirection::RowReverse
                        } else {
                            gfx_ui::lib::taffy::FlexDirection::Row
                        }
                    },
                ));
                Ok(())
            }
        }
    };
}
direction_part!(PaginationPrevious, true);
direction_part!(PaginationNext, false);

#[component(hierarchy:root {icon},initialize:initialize)]
pub struct PaginationEllipsis {
    #[child]
    pub root: Rect,
    #[child]
    pub icon: Svg,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl PaginationEllipsis {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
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
        let tokens = theme.tokens.clone();
        self.icon
            .document(document)
            .width(px(16.0))
            .height(px(16.0))
            .current_color(
                &self
                    .bindings
                    .cell([tokens.dependency()], move || tokens.get_val().foreground),
            );
        Ok(())
    }
}
