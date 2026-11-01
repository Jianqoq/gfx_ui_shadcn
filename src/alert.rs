//! The four independently composable parts of the pinned Base Alert.
mod action;
mod context;
mod text;
use crate::{
    bindings::Bindings,
    style::Style,
    theme::{Theme, alpha},
};
pub use action::AlertAction;
pub use context::AlertContext;
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{Rect, Svg, SvgDocument},
    layout::StyleExt,
    lib::taffy::{self, GridPlacement, GridTemplateComponent, Line},
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::SemanticRole,
    var::StateCell,
};
pub use text::{AlertDescription, AlertTextProps, AlertTitle};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertVariant {
    #[default]
    Default,
    Destructive,
}
#[derive(Clone, Default)]
pub struct AlertState {
    pub variant: StateCell<AlertVariant>,
}
#[derive(Clone, Copy)]
pub struct AlertProps<'a> {
    /// A direct SVG child; it occupies two grid rows exactly as in the official recipe.
    pub icon: Option<&'a str>,
    pub icon_size: f32,
    pub accessible_name: Option<&'a str>,
}
impl Default for AlertProps<'_> {
    fn default() -> Self {
        Self {
            icon: None,
            icon_size: 16.0,
            accessible_name: None,
        }
    }
}
#[component(hierarchy:root {icon},initialize:initialize)]
pub struct Alert {
    #[child]
    pub root: Rect,
    #[child]
    pub icon: Svg,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(AlertContext::default())]
    context: AlertContext,
}
impl Alert {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.context.set_owner(self.id());
        self.icon.visible(false);
        self.bindings.attach(ctx, self.id())
    }
    pub fn context(&self) -> &AlertContext {
        &self.context
    }
    pub fn configure(
        &mut self,
        theme: &Theme,
        state: &AlertState,
        props: AlertProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        if !props.icon_size.is_finite() || props.icon_size < 0.0 {
            return Err(anyhow::anyhow!("Alert icon size must be finite and nonnegative").into());
        }
        // Parse before retiring any live model: a failed SVG replacement is atomic.
        let document = props
            .icon
            .map(|s| SvgDocument::parse(s, theme.tokens.get_val().card_foreground))
            .transpose()?;
        self.bindings.clear();
        let tokens = theme.tokens.clone();
        let variant = state.variant.clone();
        let palette = self
            .bindings
            .cell([tokens.dependency(), variant.dependency()], move || {
                let t = tokens.get_val();
                let destructive = variant.get_val() == AlertVariant::Destructive;
                (
                    if destructive {
                        t.destructive
                    } else {
                        t.card_foreground
                    },
                    if destructive {
                        alpha(t.destructive, 0.9)
                    } else {
                        t.muted_foreground
                    },
                    t.muted_foreground,
                )
            });
        let scope = self.context.clone();
        self.bindings.watch(
            palette.as_state(),
            move |(foreground, description, muted)| {
                scope.set_colors(foreground, description, muted)
            },
        );
        let scope = self.context.clone();
        self.bindings
            .watch(&theme.style, move |style| scope.set_style(style));
        self.context.set_icon(props.icon.is_some());
        self.root
            .display(grid())
            .width(pct(100.0))
            .gap_height(px(2.0))
            .border_widths(BorderWidths::all(1.0))
            .semantic_role(SemanticRole::Alert)
            .accessible_name(props.accessible_name.unwrap_or(""));
        let t = theme.tokens.clone();
        self.root.color(
            self.bindings
                .value([t.dependency()], move || Brush::Solid(t.get_val().card)),
        );
        let t = theme.tokens.clone();
        self.root.border_color(
            self.bindings
                .value([t.dependency()], move || Brush::Solid(t.get_val().border)),
        );
        let t = theme.tokens.clone();
        self.root
            .border_radius(&self.bindings.cell([t.dependency()], move || {
                BorderRadius::all(t.get_val().radius)
            }));
        let style = self.context.style();
        self.root
            .pad_left(&self.bindings.cell([style.dependency()], move || {
                taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                    10.0
                } else {
                    16.0
                })
            }));
        let style = self.context.style();
        let actions = self.context.has_action_source();
        self.root.pad_right(&self.bindings.cell(
            [style.dependency(), actions.dependency()],
            move || {
                taffy::LengthPercentage::length(if actions.get_val() {
                    72.0
                } else if style.get_val() == Style::Nova {
                    10.0
                } else {
                    16.0
                })
            },
        ));
        let style = self.context.style();
        let vertical = self.bindings.cell([style.dependency()], move || {
            taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                8.0
            } else {
                12.0
            })
        });
        self.root.pad_top(&vertical).pad_bottom(&vertical);
        let style = self.context.style();
        let icon = self.context.has_icon_source();
        self.root.gap_width(&self.bindings.cell(
            [style.dependency(), icon.dependency()],
            move || {
                taffy::LengthPercentage::length(if !icon.get_val() {
                    2.0
                } else if style.get_val() == Style::Nova {
                    8.0
                } else {
                    10.0
                })
            },
        ));
        let icon = self.context.has_icon_source();
        self.root
            .grid_template_columns(self.bindings.value([icon.dependency()], move || {
                if icon.get_val() {
                    vec![
                        GridTemplateComponent::Single(taffy::TrackSizingFunction {
                            min: taffy::MinTrackSizingFunction::auto(),
                            max: taffy::MaxTrackSizingFunction::auto(),
                        }),
                        GridTemplateComponent::Single(taffy::TrackSizingFunction {
                            min: taffy::MinTrackSizingFunction::auto(),
                            max: taffy::MaxTrackSizingFunction::fr(1.0),
                        }),
                    ]
                } else {
                    vec![]
                }
            }));
        self.icon
            .visible(document.is_some())
            .width(px(props.icon_size))
            .height(px(props.icon_size))
            .grid_row(Line {
                start: GridPlacement::Span(2),
                end: GridPlacement::Auto,
            })
            .translate(gfx_ui::lib::peniko::kurbo::Affine::translate((0.0, 2.0)))
            .current_color(&self.context.foreground());
        if let Some(document) = document {
            self.icon.document(document);
        }
        Ok(())
    }
}
