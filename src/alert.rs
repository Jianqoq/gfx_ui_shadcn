//! The four independently composable parts of the pinned Base Alert.
mod action;
mod context;
mod description_tint;
mod structure;
mod text;
use crate::{
    bindings::Bindings,
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    part_index::Part,
    scoped,
    style::Style,
    theme::{Theme, alpha},
};
pub use action::AlertAction;
pub use context::AlertContext;
use description_tint::DescriptionTint;
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{Rect, Svg, SvgChildPlacement, SvgDescendantStyle, SvgDocument},
    layout::StyleExt,
    lib::taffy::{self, GridTemplateComponent},
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::SemanticRole,
    text::{TextAlign, TextStyle, TextWrap},
    var::StateCell,
};
use structure::{Alerts, IconGroup};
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
#[component(hierarchy:root {icon},initialize:initialize,prepare:prepare)]
pub struct Alert {
    #[child]
    pub root: Rect,
    #[child]
    pub icon: Svg,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(AlertContext::default())]
    context: AlertContext,
    #[default(None)]
    structure: Option<Part<Alerts>>,
    #[default(None)]
    description_tint: Option<DescriptionTint>,
    #[default(None)]
    _icon_group: Option<scoped::Provider<IconGroup>>,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
}
impl Alert {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let id = self.id();
        self.context.set_owner(ctx, id);
        self.icon.visible(false);
        self.bindings.attach(ctx, id)?;

        let mut structure = Part::<Alerts>::new(ctx, self.root.as_ref(), self.icon.id())?;
        structure.verify_layout_inputs(ctx)?;
        let scope = self.context.clone();
        structure.bindings.watch(&structure.facts(), move |facts| {
            scope.set_structure(facts.authored_icon, facts.action);
        });

        // The source group selector sees every physical ancestor, including an outer
        // Alert when an inner Alert has no icon of its own.
        let icon_group = scoped::Provider::new(ctx, self.root.as_ref())?;
        let matching_icon = icon_group.value();
        structure
            .bindings
            .watch(&self.context.has_icon_source(), move |icon| {
                matching_icon.set_if_changed(IconGroup(icon));
            });
        self._icon_group = Some(icon_group);

        let direction = use_layout_direction(ctx, self.root.as_ref())?;
        let flow = direction.source();
        self.root
            .layout_direction(&structure.bindings.cell([flow.dependency()], move || {
                flow.get_val().unwrap_or_default()
            }));
        self.direction = Some(direction);

        let foreground = self.context.foreground();
        ctx.provide_default_text_style(
            id,
            structure
                .bindings
                .value([foreground.dependency()], move || TextStyle {
                    font_size: Some(14.0),
                    line_height: Some(20.0.into()),
                    align: Some(TextAlign::Left),
                    wrap: Some(TextWrap::Word),
                    color: Some(Brush::Solid(foreground.get_val())),
                    ..TextStyle::default()
                }),
        )?;
        let direct_color = self.context.description_tint();
        let tint = structure
            .bindings
            .value([direct_color.dependency()], move || TextStyle {
                color: direct_color.get_val().map(Brush::Solid),
                ..Default::default()
            });
        self.description_tint = Some(DescriptionTint::new(
            ctx,
            self.root.as_ref(),
            tint.as_state(),
        )?);

        ctx.provide_svg_descendant_style(
            id,
            SvgDescendantStyle {
                inherit_current_color: true,
                ..SvgDescendantStyle::default()
            },
        )?;
        ctx.provide_svg_child_placement(
            id,
            SvgChildPlacement {
                fallback_size: Some([16.0, 16.0]),
                grid_row_span: Some(2),
                paint_offset: [0.0, 2.0],
            },
        )?;
        self.structure = Some(structure);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)?;
        self.structure.as_ref().unwrap().prepare(ctx)?;
        self.description_tint.as_ref().unwrap().prepare(ctx)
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
                    destructive.then(|| alpha(t.destructive, 0.9)),
                    t.muted_foreground,
                )
            });
        let scope = self.context.clone();
        self.bindings
            .watch(palette.as_state(), move |(foreground, tint, muted)| {
                scope.set_colors(foreground, tint, muted)
            });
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
            .height(px(props.icon_size));
        if let Some(document) = document {
            self.icon.document(document);
        }
        Ok(())
    }
}
