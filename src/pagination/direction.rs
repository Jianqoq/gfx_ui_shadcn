//! Directional links share Button's recipes and model both shadcn install styles.
use super::{PaginationDestination, PaginationLink, PaginationLinkProps, bind_layout_flow};
use crate::{
    bindings::Bindings,
    button::{ButtonEvents, ButtonLayout, ButtonSize, ButtonStyle},
    layout_direction::{LayoutDirection, LayoutDirectionReading, use_rtl_variant},
    source_whitespace::collapse_inline_literal,
    style::Style,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{Svg, SvgDocument},
    layout::StyleExt,
    macros::component,
    var::{Dependency, StateCell},
};

const LEFT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6"/></svg>"#;
const RIGHT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#;

#[derive(Clone, Copy, Default)]
pub struct PaginationDirectionProps<'a> {
    pub text: Option<&'a str>,
    pub destination: PaginationDestination<'a>,
    pub is_active: Option<&'a StateCell<bool>>,
    pub disabled: Option<&'a StateCell<bool>>,
    pub size: ButtonSize,
    pub accessible_name: Option<&'a str>,
    /// Override the window's <640px compact-label breakpoint when embedding.
    pub compact: Option<&'a StateCell<bool>>,
    /// An explicit inline direction. With no override, the link inherits its layout scope.
    pub rtl: Option<&'a StateCell<bool>>,
}

pub(super) struct SidePadding {
    pub(super) flow: StateCell<LayoutDirection>,
    style: StateCell<Style>,
    previous: bool,
    logical: bool,
}

impl ButtonStyle for SidePadding {
    fn metrics_dependencies(&self) -> Vec<Dependency> {
        if self.logical {
            vec![self.style.dependency(), self.flow.dependency()]
        } else {
            vec![self.style.dependency()]
        }
    }

    fn metrics(&self, _: ButtonSize, mut layout: ButtonLayout) -> ButtonLayout {
        let padding = if self.style.get_val() == Style::Nova {
            6.0
        } else {
            8.0
        };
        if self.previous {
            layout.padding_left = padding;
        } else {
            layout.padding_right = padding;
        }
        if self.logical && self.flow.get_val() == LayoutDirection::Rtl {
            std::mem::swap(&mut layout.padding_left, &mut layout.padding_right);
        }
        layout
    }
}

struct Chevron {
    rtl_variant: LayoutDirectionReading,
    explicit_rtl: Option<StateCell<bool>>,
    documents: [SvgDocument; 2],
    rotated: bool,
}

impl Chevron {
    fn new(
        ctx: &mut BuildContext,
        icon: &Svg,
        previous: bool,
        explicit_rtl: Option<&StateCell<bool>>,
    ) -> gfx_ui::errors::Result<Self> {
        // The two paths differ by a 180 degree rotation about their viewBox center.
        let paths = if previous {
            [LEFT, RIGHT]
        } else {
            [RIGHT, LEFT]
        };
        Ok(Self {
            rtl_variant: use_rtl_variant(ctx, icon)?,
            explicit_rtl: explicit_rtl.cloned(),
            documents: [
                SvgDocument::parse(paths[0], gfx_ui::Color::BLACK)?,
                SvgDocument::parse(paths[1], gfx_ui::Color::BLACK)?,
            ],
            rotated: false,
        })
    }

    fn prepare(&mut self, ctx: &BuildContext, icon: &mut Svg) -> gfx_ui::errors::Result<()> {
        self.rtl_variant.prepare(ctx)?;
        let rotated = self.explicit_rtl.as_ref().is_some_and(StateCell::get_val)
            || self.rtl_variant.source().get_val() == Some(LayoutDirection::Rtl);
        if rotated != self.rotated {
            self.rotated = rotated;
            icon.document(self.documents[usize::from(rotated)].clone());
        }
        Ok(())
    }
}

macro_rules! direction_part {
    ($name:ident, $icon:ident, $previous:expr, $text:literal, $accessible_name:literal) => {
        #[component(hierarchy:root,initialize:initialize,prepare:prepare)]
        pub struct $name {
            #[child]
            pub root: PaginationLink,
            #[default(Bindings::default())]
            bindings: Bindings,
            #[default(StateCell::default())]
            viewport_compact: StateCell<bool>,
            #[default(None)]
            chevron: Option<Chevron>,
        }

        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.bindings.attach(ctx, self.id())
            }

            fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                // The window viewport may not be available during initial configuration.
                // Resolve the responsive label before the first real layout as well as on resize.
                if let Some(size) = ctx.viewport_size() {
                    self.viewport_compact.set_if_changed(size.0 < 640.0);
                }
                if let Some(chevron) = &mut self.chevron {
                    chevron.prepare(ctx, self.root.root.$icon.as_mut())?;
                }
                Ok(())
            }

            pub fn configure(
                self: &mut Box<Self>,
                ctx: &mut BuildContext,
                theme: &Theme,
                props: PaginationDirectionProps<'_>,
                events: ButtonEvents,
            ) -> gfx_ui::errors::Result<()> {
                self.configure_side(ctx, theme, props, events, false)
            }

            /// Use the logical spacing and icon rotation of a shadcn RTL installation.
            pub fn configure_with_logical_sides(
                self: &mut Box<Self>,
                ctx: &mut BuildContext,
                theme: &Theme,
                props: PaginationDirectionProps<'_>,
                events: ButtonEvents,
            ) -> gfx_ui::errors::Result<()> {
                self.configure_side(ctx, theme, props, events, true)
            }

            fn configure_side(
                self: &mut Box<Self>,
                ctx: &mut BuildContext,
                theme: &Theme,
                props: PaginationDirectionProps<'_>,
                events: ButtonEvents,
                logical: bool,
            ) -> gfx_ui::errors::Result<()> {
                let custom_text = props.text.map(collapse_inline_literal);
                let text = custom_text.as_deref().unwrap_or($text);
                let chevron = if logical {
                    Some(Chevron::new(
                        ctx,
                        self.root.root.$icon.as_ref(),
                        $previous,
                        props.rtl,
                    )?)
                } else {
                    None
                };
                let flow = StateCell::default();
                let style = SidePadding {
                    flow: flow.clone(),
                    style: theme.style.clone(),
                    previous: $previous,
                    logical,
                };
                self.root.configure_inner(
                    ctx,
                    theme,
                    PaginationLinkProps {
                        label: text,
                        destination: props.destination,
                        size: props.size,
                        is_active: props.is_active,
                        disabled: props.disabled,
                        accessible_name: Some(props.accessible_name.unwrap_or($accessible_name)),
                        leading_icon: $previous.then_some(LEFT),
                        trailing_icon: (!$previous).then_some(RIGHT),
                    },
                    events,
                    Some(style),
                )?;
                self.bindings.clear();
                bind_layout_flow(
                    &self.bindings,
                    self.root.direction.as_ref().unwrap(),
                    props.rtl,
                    &flow,
                );
                self.chevron = chevron;
                let compact = props
                    .compact
                    .cloned()
                    .unwrap_or_else(|| self.viewport_compact.clone());
                // The source's span takes part in flex layout above the breakpoint,
                // even when its text collapses entirely. Keep its icon gap in that case.
                let visible = compact.clone();
                self.root.root.label.visible(
                    &self
                        .bindings
                        .cell([visible.dependency()], move || !visible.get_val()),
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
                Ok(())
            }
        }
    };
}

direction_part!(
    PaginationPrevious,
    leading,
    true,
    "Previous",
    "Go to previous page"
);
direction_part!(PaginationNext, trailing, false, "Next", "Go to next page");
