//! Native HTML-style label skin with shared, deferred control association.
mod link;
use crate::{
    bindings::Bindings,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text},
    ids::ElementId,
    input::CursorIcon,
    interaction::PointerEvents,
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    text::TextWeight,
    var::StateCell,
};
pub use link::LabelLink;

#[derive(Clone, Copy, Default)]
pub struct LabelProps<'a> {
    pub text: &'a str,
    pub accessible_name: Option<&'a str>,
    pub target: Option<ElementId>,
    /// Native counterpart of the source's group-data-[disabled=true] ancestor selector.
    pub group_disabled: Option<&'a StateCell<bool>>,
    /// Native counterpart of peer-disabled: fades and changes the cursor, without disabling children.
    pub peer_disabled: Option<&'a StateCell<bool>>,
    pub has_custom_content: bool,
}
#[component(hierarchy:root {surface {text content}}, initialize:initialize, prepare:prepare)]
pub struct Label {
    #[child]
    pub root: Rect,
    #[child]
    #[opacity]
    pub surface: Rect,
    #[child]
    pub text: Text,
    #[child]
    pub content: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(LabelLink::default())]
    link: LabelLink,
    #[default(StateCell::new(false))]
    peer_disabled: StateCell<bool>,
    #[default(None)]
    applied_peer_disabled: Option<bool>,
}
impl Label {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.link.attach(ctx, self.id())?;
        self.bindings.attach(ctx, self.id())
    }
    fn prepare(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.prepare_cursor();
        Ok(())
    }
    fn prepare_cursor(&mut self) {
        let disabled = self.peer_disabled.get_val();
        if self.applied_peer_disabled != Some(disabled) {
            // Declare the cursor on the element, not in a bubbling mouse handler:
            // descendant controls must retain their own UA-equivalent cursor declaration.
            self.root.cursor_icon(if disabled {
                CursorIcon::NotAllowed
            } else {
                CursorIcon::Default
            });
            self.applied_peer_disabled = Some(disabled);
        }
    }
    pub fn link(&self) -> LabelLink {
        self.link.clone()
    }
    /// Reconfigure owned label behavior while retaining arbitrary caller content and its events.
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: LabelProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        if props.target == Some(self.id()) {
            return Err(anyhow::anyhow!("A label cannot target itself").into());
        }
        self.root.drop_events(ctx)?;
        self.bindings.clear();
        self.link.rebind(props.target, props.has_custom_content);
        self.root
            .color(Color::TRANSPARENT)
            .flex_direction(flex_row())
            .align_items(align_center())
            .semantic_role(SemanticRole::Label)
            .accessible_name(props.accessible_name.unwrap_or(props.text));
        self.surface
            .color(Color::TRANSPARENT)
            .width(pct(100.0))
            .min_width(px(0.0))
            .flex_grow(1.0)
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.0));
        self.text
            .text(props.text.to_owned())
            .visible(!props.text.is_empty())
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(14.0)
            .weight(TextWeight::MEDIUM);
        let tokens = theme.tokens.clone();
        self.text
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().foreground)
            }));
        self.content
            .visible(props.has_custom_content)
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.0));
        let group = props.group_disabled.cloned().unwrap_or_default();
        let peer = props.peer_disabled.cloned().unwrap_or_default();
        let g = group.clone();
        let p = peer.clone();
        self.surface.opacity(
            &self
                .bindings
                .cell([g.dependency(), p.dependency()], move || {
                    if g.get_val() || p.get_val() { 0.5 } else { 1.0 }
                }),
        );
        // CSS pointer-events:none is inherited, but does not disable keyboard or native
        // activation. Explicit Auto descendants and physical portals remain targetable.
        let pointer = self.root.interaction_handle();
        self.bindings.watch(&group, move |disabled| {
            pointer.set_pointer_events(if disabled {
                PointerEvents::None
            } else {
                PointerEvents::Inherit
            });
        });
        self.peer_disabled = peer.clone();
        self.applied_peer_disabled = None;
        self.prepare_cursor();
        // The group may already keep opacity at 0.5, so cursor updates must request
        // their own frame rather than relying on an opacity value changing.
        let redraw = self.root.get_base().get_redraw_signal();
        self.bindings.watch(&peer, move |_| redraw.set(true));
        self.link.install(ctx, self.root.as_mut());
        Ok(())
    }
}
