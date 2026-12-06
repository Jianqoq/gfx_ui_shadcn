//! ButtonGroupText shares one recipe across the built-in surface and authored render roots.
use super::{ButtonGroupItem, ButtonGroupMember, recipe::group_end_radius};
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider, SourceElement},
    label::Label,
    style::Style,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{
        DynChildren, Rect, Svg, SvgDescendantDefaults, SvgDescendantStyle, SvgDocument, Text,
    },
    interaction::PointerEvents,
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths, RectShadow},
    text::{
        TextColorReading, TextStyle, TextStyleOverlay, TextStyleReading, TextStyleScope, TextWeight,
    },
    var::{Derived, State, StateCell},
};

#[derive(Clone, Copy, Default)]
pub struct ButtonGroupTextProps<'a> {
    pub text: &'a str,
    pub icon: Option<&'a str>,
    pub custom: bool,
}

#[component(hierarchy:root {icon text content},initialize:initialize,prepare:prepare)]
pub struct ButtonGroupText {
    #[child]
    pub root: Rect,
    #[child]
    pub icon: Svg,
    #[child]
    pub text: Text,
    #[child]
    pub content: DynChildren,
    #[default(None)]
    skin: Option<TextSkin>,
    #[default(None)]
    group: Option<ButtonGroupItem>,
}

impl ButtonGroupText {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.skin = Some(TextSkin::new(ctx, self.root.as_ref(), true)?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.skin.as_ref().unwrap().prepare(ctx)
    }

    pub fn configure(
        &mut self,
        theme: &Theme,
        props: ButtonGroupTextProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        // Parse before retiring the previous configuration so a failed icon is atomic.
        let document = props
            .icon
            .map(|icon| SvgDocument::parse(icon, Color::BLACK))
            .transpose()?;
        self.skin
            .as_ref()
            .unwrap()
            .configure(self.root.as_mut(), theme, self.group.as_ref());
        self.text
            .text(props.text.to_owned())
            .visible(!props.text.is_empty());
        self.icon.visible(document.is_some());
        if let Some(document) = document {
            self.icon.document(document);
        }
        self.content
            .visible(props.custom)
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.0));
        Ok(())
    }
}

impl ButtonGroupMember for ButtonGroupText {
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        self.group = Some(item);
    }
}

/// A caller-owned widget whose Rect owns the same native root as the widget itself.
pub trait ButtonGroupTextSurface: Widget + StyleExt + 'static {
    fn group_text_surface_mut(&mut self) -> &mut Rect;
}

impl ButtonGroupTextSurface for Label {
    fn group_text_surface_mut(&mut self) -> &mut Rect {
        self.root.surface_mut()
    }
}

impl ButtonGroupTextSurface for Rect {
    fn group_text_surface_mut(&mut self) -> &mut Rect {
        self
    }
}

impl ButtonGroupTextSurface for DynChildren {
    fn group_text_surface_mut(&mut self) -> &mut Rect {
        self.surface_mut()
    }
}

#[derive(Clone, Copy, Default)]
pub struct ButtonGroupTextRenderProps<'a> {
    pub element: Option<SourceElement>,
    pub attributes: Option<&'a State<Attributes>>,
    pub render_attributes: Option<&'a State<Attributes>>,
}

/// Apply the source recipe directly to an authored native root and its retained children.
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct ButtonGroupTextRender<W: ButtonGroupTextSurface = DynChildren> {
    #[child]
    pub root: W,
    #[default(None)]
    skin: Option<TextSkin>,
    #[default(None)]
    group: Option<ButtonGroupItem>,
}

impl<W: ButtonGroupTextSurface> ButtonGroupTextRender<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if self.root.id() != self.root.group_text_surface_mut().id() {
            return Err(anyhow::anyhow!("ButtonGroupText surface must own the render root").into());
        }
        self.skin = Some(TextSkin::new(ctx, self.root.as_ref(), false)?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.skin.as_ref().unwrap().prepare(ctx)
    }

    /// Configure the authored widget first. Its accessible role, activation and child identity stay owned by it.
    pub fn configure_render(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        props: ButtonGroupTextRenderProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let skin = self.skin.as_ref().unwrap();
        skin.data.validate(ctx)?;
        skin.configure(
            self.root.group_text_surface_mut(),
            theme,
            self.group.as_ref(),
        );
        let sources = [props.attributes.cloned(), props.render_attributes.cloned()];
        let dependencies = sources
            .each_ref()
            .map(|state| state.as_ref().map(State::dependency));
        let attributes = skin
            .bindings
            .value(dependencies.into_iter().flatten(), move || {
                let mut attributes = TextSkin::attributes();
                for source in sources.iter().flatten() {
                    attributes.overlay(&source.get_ref());
                }
                attributes
            });
        skin.data.bind(ctx, attributes.as_state())?;
        skin.data.set_source_element(props.element);
        Ok(())
    }
}

impl<W: ButtonGroupTextSurface> ButtonGroupMember for ButtonGroupTextRender<W> {
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        self.group = Some(item);
    }
}

struct TextSkin {
    bindings: Bindings,
    data: Provider,
    fallback_ink: StateCell<Color>,
    inherited_ink: TextColorReading,
    family: Option<TextStyleReading>,
    _recipe: TextStyleOverlay,
}

impl TextSkin {
    fn attributes() -> Attributes {
        Attributes::default().with("slot", "button-group-text")
    }

    fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        standalone_family: bool,
    ) -> gfx_ui::errors::Result<Self> {
        let owner = root.id();
        let bindings = Bindings::default();
        bindings.attach(ctx, owner)?;
        let data = Provider::new(ctx, root)?;
        data.bind(ctx, &State::new(Self::attributes()))?;

        let recipe = ctx.text_style_overlay(root)?;
        let inherited_ink = recipe.underlying_color(ctx)?;
        let family = if standalone_family {
            Some(ctx.text_style_reader(owner, TextStyleScope::Ancestors)?)
        } else {
            None
        };
        let family_source = family.as_ref().map(TextStyleReading::source);
        let fallback_ink = StateCell::new(Color::BLACK);
        let (ink, fallback) = (inherited_ink.source(), fallback_ink.clone());
        let inputs = [
            Some(ink.dependency()),
            Some(fallback.dependency()),
            family_source.as_ref().map(State::dependency),
        ];
        recipe.set(
            ctx,
            Derived::computed_eq(inputs.into_iter().flatten(), move || TextStyle {
                font_size: Some(14.0),
                line_height: Some(20.0.into()),
                weight: Some(TextWeight::MEDIUM),
                family: family_source
                    .as_ref()
                    .map(|source| source.get_ref().family.unwrap_or(FONT_FAMILY)),
                color: Some(
                    ink.get_ref()
                        .clone()
                        .unwrap_or_else(|| Brush::Solid(fallback.get_val())),
                ),
                ..Default::default()
            }),
        )?;

        ctx.provide_svg_descendant_defaults(
            owner,
            SvgDescendantDefaults {
                size: Some([16.0, 16.0]),
                pointer_events: Some(PointerEvents::None),
                ..Default::default()
            },
        )?;
        ctx.provide_svg_descendant_style(
            owner,
            SvgDescendantStyle {
                inherit_current_color: true,
                ..Default::default()
            },
        )?;
        Ok(Self {
            bindings,
            data,
            fallback_ink,
            inherited_ink,
            family,
            _recipe: recipe,
        })
    }

    fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.inherited_ink.prepare(ctx)?;
        if let Some(family) = &self.family {
            family.prepare(ctx)?;
        }
        Ok(())
    }

    fn configure(&self, root: &mut Rect, theme: &Theme, group: Option<&ButtonGroupItem>) {
        let scope = &self.bindings;
        scope.clear();
        let color = self.fallback_ink.clone();
        scope.watch(&theme.tokens, move |tokens| {
            color.set_if_changed(tokens.foreground)
        });

        root.flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.0))
            .pad_left(px(10.0))
            .pad_right(px(10.0))
            .border_widths(BorderWidths::all(1.0));
        let tokens = theme.tokens.clone();
        root.color(scope.value([tokens.dependency()], move || {
            Brush::Solid(tokens.get_val().muted)
        }));
        let tokens = theme.tokens.clone();
        root.border_color(scope.value([tokens.dependency()], move || {
            Brush::Solid(tokens.get_val().border)
        }));
        let tokens = theme.tokens.clone();
        let style = theme.style.clone();
        let radius = scope.cell([tokens.dependency(), style.dependency()], move || {
            BorderRadius::all(group_end_radius(style.get_val(), tokens.get_val()))
        });
        if let Some(group) = group {
            root.border_radius(&group.radius(scope, &radius, false))
                .border_widths(&group.border_widths(scope, 1.0));
        } else {
            root.border_radius(&radius);
        }
        let style = theme.style.clone();
        root.shadow(
            RectShadow::new(0.0, 1.0, 1.0),
            scope.value([style.dependency()], move || {
                Brush::Solid(if style.get_val() == Style::Vega {
                    Color::rgba(0, 0, 0, 0.05)
                } else {
                    Color::TRANSPARENT
                })
            }),
        );
    }
}
