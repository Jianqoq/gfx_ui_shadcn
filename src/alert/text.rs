use super::AlertContext;
use crate::{bindings::Bindings, theme::FONT_FAMILY};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text},
    layout::StyleExt,
    lib::taffy::{GridPlacement, Line},
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    text::{TextWeight, TextWrap},
    var::State,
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
#[component(hierarchy:root {text content},initialize:initialize)]
pub struct AlertTitle {
    #[child]
    pub root: Rect,
    #[child]
    pub text: Text,
    #[child]
    pub content: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl AlertTitle {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure<'a>(
        &mut self,
        ctx: &mut BuildContext,
        scope: &AlertContext,
        props: impl Into<AlertTextProps<'a>>,
    ) -> gfx_ui::errors::Result<()> {
        configure(
            ctx,
            &mut self.root,
            &mut self.text,
            &mut self.content,
            &self.bindings,
            scope,
            props.into(),
            true,
        )
    }
}
#[component(hierarchy:root {text content},initialize:initialize)]
pub struct AlertDescription {
    #[child]
    pub root: Rect,
    #[child]
    pub text: Text,
    #[child]
    pub content: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl AlertDescription {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure<'a>(
        &mut self,
        ctx: &mut BuildContext,
        scope: &AlertContext,
        props: impl Into<AlertTextProps<'a>>,
    ) -> gfx_ui::errors::Result<()> {
        configure(
            ctx,
            &mut self.root,
            &mut self.text,
            &mut self.content,
            &self.bindings,
            scope,
            props.into(),
            false,
        )
    }
}
#[allow(clippy::too_many_arguments)]
fn configure(
    ctx: &mut BuildContext,
    root: &mut Rect,
    text: &mut Text,
    content: &mut DynChildren,
    bindings: &Bindings,
    scope: &AlertContext,
    props: AlertTextProps<'_>,
    title: bool,
) -> gfx_ui::errors::Result<()> {
    let direct = ctx.tree.parent(root.id())? == scope.owner();
    bindings.clear();
    root.color(Color::TRANSPARENT)
        .flex_direction(flex_column())
        .semantic_role(SemanticRole::Label);
    // Core Text defaults to no wrapping. CSS block text wraps at words; preserving the default
    // inflated the grid's min-content width and painted long descriptions beyond the alert.
    text.wrap(TextWrap::Word);
    text.family(FONT_FAMILY)
        .font_size(14.0)
        .line_height(20.0)
        .weight(if title {
            TextWeight::MEDIUM
        } else {
            TextWeight::NORMAL
        })
        .width(pct(100.0));
    if let Some(value) = props.value {
        text.text(value);
        root.accessible_name(value);
        let source = value.clone();
        text.visible(&bindings.cell([source.dependency()], move || {
            !source.get().borrow().is_empty()
        }));
    } else {
        text.text(props.text.to_owned())
            .visible(!props.text.is_empty());
        root.accessible_name(props.text);
    }
    let color = if title {
        scope.foreground()
    } else if direct {
        scope.description_color()
    } else {
        scope.muted_foreground()
    };
    text.color(bindings.value([color.dependency()], move || Brush::Solid(color.get_val())));
    if title {
        let icon = scope.has_icon_source();
        root.grid_column(bindings.value([icon.dependency()], move || Line {
            start: if icon.get_val() {
                GridPlacement::Line(2.into())
            } else {
                GridPlacement::Auto
            },
            end: GridPlacement::Auto,
        }));
    }
    content.visible(props.custom).flex_direction(flex_column());
    text.selectable(ctx)?;
    Ok(())
}
