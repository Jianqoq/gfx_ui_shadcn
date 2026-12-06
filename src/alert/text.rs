use super::{
    AlertContext,
    structure::{Alerts, DESCRIPTION_SLOT, IconGroup, Kind},
};
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider},
    part_index::Part,
    prose::ProseScope,
    scoped,
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text},
    layout::StyleExt,
    lib::taffy::{Display, GridPlacement, Line},
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    text::{TextStyle, TextWeight, TextWrap, TextWrapStyle},
    var::{State, StateCell},
};

#[derive(Clone, Copy, Default)]
pub struct AlertTextProps<'a> {
    pub text: &'a str,
    /// Optional live text; replacement retires the old source and preserves all part identities.
    pub value: Option<&'a State<String>>,
    pub custom: bool,
}

impl<'a> From<&'a str> for AlertTextProps<'a> {
    fn from(text: &'a str) -> Self {
        Self {
            text,
            ..Default::default()
        }
    }
}

struct AlertProse {
    _scope: ProseScope,
    _literal: Provider,
    _content: Provider,
}

impl AlertProse {
    fn new(
        ctx: &mut BuildContext,
        root: &mut Rect,
        text: &mut Text,
        content: &mut DynChildren,
        paragraph_spacing: Option<f32>,
    ) -> gfx_ui::errors::Result<Self> {
        root.display(Display::Block)
            .color(Color::TRANSPARENT)
            .semantic_role(SemanticRole::Label);
        text.width(pct(100.0)).visible(false);
        content.display(Display::Block).visible(false);
        text.selectable(ctx)?;
        Ok(Self {
            _scope: ProseScope::descendants(ctx, root, paragraph_spacing)?,
            _literal: Provider::children_host(ctx, text)?,
            _content: Provider::children_host(ctx, content)?,
        })
    }
}

#[component(hierarchy:root {text content},initialize:initialize,prepare:prepare)]
pub struct AlertTitle {
    #[child]
    pub root: Rect,
    #[child]
    pub text: Text,
    #[child]
    pub content: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    prose: Option<AlertProse>,
    #[default(None)]
    icon_group: Option<scoped::Reading<IconGroup>>,
}

impl AlertTitle {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let id = self.id();
        self.bindings.attach(ctx, id)?;
        self.prose = Some(AlertProse::new(
            ctx,
            &mut self.root,
            &mut self.text,
            &mut self.content,
            None,
        )?);
        ctx.provide_default_text_style(
            id,
            TextStyle {
                weight: Some(TextWeight::MEDIUM),
                ..Default::default()
            },
        )?;
        self.icon_group = Some(scoped::Reading::new_source_matching(
            ctx,
            self.root.as_ref(),
            |icon: IconGroup| icon.0,
        )?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.icon_group.as_ref().unwrap().prepare(ctx)
    }

    pub fn configure<'a>(
        &mut self,
        ctx: &mut BuildContext,
        scope: &AlertContext,
        props: impl Into<AlertTextProps<'a>>,
    ) -> gfx_ui::errors::Result<()> {
        ctx.validate_owner(self.id())?;
        scope.validate(ctx)?;
        self.bindings.clear();
        let icon = self.icon_group.as_ref().unwrap().value();
        self.root
            .grid_column(self.bindings.value([icon.dependency()], move || Line {
                start: if icon.get_val().0 {
                    GridPlacement::Line(2.into())
                } else {
                    GridPlacement::Auto
                },
                end: GridPlacement::Auto,
            }));
        configure_content(
            &mut self.root,
            &mut self.text,
            &mut self.content,
            &self.bindings,
            props.into(),
        );
        Ok(())
    }
}

#[component(hierarchy:root {text content},initialize:initialize,prepare:prepare)]
pub struct AlertDescription {
    #[child]
    pub root: Rect,
    #[child]
    pub text: Text,
    #[child]
    pub content: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    prose: Option<AlertProse>,
    #[default(None)]
    structure: Option<Part<Alerts>>,
    #[default(None)]
    _attributes: Option<Provider>,
    #[default(StateCell::new(TextWrapStyle::Balance))]
    wrap_style: StateCell<TextWrapStyle>,
}

fn description_wrap(viewport_width: f32) -> TextWrapStyle {
    if viewport_width < 768.0 {
        TextWrapStyle::Balance
    } else {
        TextWrapStyle::Pretty
    }
}

impl AlertDescription {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.prose = Some(AlertProse::new(
            ctx,
            &mut self.root,
            &mut self.text,
            &mut self.content,
            Some(16.0),
        )?);
        self.structure = Some(Part::new(ctx, self.root.as_ref(), Kind::Description)?);
        let attributes = Provider::new(ctx, self.root.as_ref())?;
        attributes.bind(
            ctx,
            &State::new(Attributes::default().with("slot", DESCRIPTION_SLOT)),
        )?;
        self._attributes = Some(attributes);
        let wrap_style = self.wrap_style.clone();
        self.root
            .on_viewport_resize_before_layout(ctx, move |event| {
                wrap_style.set_if_changed(description_wrap(event.event.width));
                Ok(())
            });
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        // The installed text-balance/md:text-pretty recipe follows viewport width,
        // including the initial frame in a wide window with a narrow Alert.
        if let Some((width, _)) = ctx.viewport_size() {
            self.wrap_style.set_if_changed(description_wrap(width));
        }
        self.structure.as_ref().unwrap().prepare(ctx)
    }

    pub fn configure<'a>(
        &mut self,
        ctx: &mut BuildContext,
        scope: &AlertContext,
        props: impl Into<AlertTextProps<'a>>,
    ) -> gfx_ui::errors::Result<()> {
        ctx.validate_owner(self.id())?;
        scope.validate(ctx)?;
        let structure = self.structure.as_ref().unwrap();
        structure.validate(ctx)?;
        structure.bindings.clear();
        structure.bind_scope_source(&StateCell::new(scope.owner()));

        self.bindings.clear();
        let direct = structure.facts();
        let direct_color = scope.description_color();
        let muted = scope.muted_foreground();
        let wrap_style = self.wrap_style.clone();
        ctx.provide_default_text_style(
            self.id(),
            self.bindings.value(
                [
                    direct.dependency(),
                    direct_color.dependency(),
                    muted.dependency(),
                    wrap_style.dependency(),
                ],
                move || TextStyle {
                    font_size: Some(14.0),
                    line_height: Some(20.0.into()),
                    wrap: Some(TextWrap::Word),
                    wrap_style: Some(wrap_style.get_val()),
                    color: Some(Brush::Solid(if direct.get_val().direct_description {
                        direct_color.get_val()
                    } else {
                        muted.get_val()
                    })),
                    ..Default::default()
                },
            ),
        )?;
        configure_content(
            &mut self.root,
            &mut self.text,
            &mut self.content,
            &self.bindings,
            props.into(),
        );
        Ok(())
    }
}

fn configure_content(
    root: &mut Rect,
    text: &mut Text,
    content: &mut DynChildren,
    bindings: &Bindings,
    props: AlertTextProps<'_>,
) {
    if let Some(value) = props.value {
        text.text(value);
        root.accessible_name(value);
        let source = value.clone();
        text.visible(&bindings.cell([source.dependency()], move || !source.get_ref().is_empty()));
    } else {
        text.text(props.text.to_owned())
            .visible(!props.text.is_empty());
        root.accessible_name(props.text);
    }
    content.visible(props.custom);
}
