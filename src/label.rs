//! Native HTML-style label skin with shared, deferred control association.
pub(crate) mod link;
mod typography;
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider},
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    theme::Theme,
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text},
    ids::ElementId,
    input::CursorIcon,
    interaction::PointerEvents,
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    var::{State, StateCell},
};
pub use link::LabelLink;
pub(crate) use typography::Typography;

pub(crate) fn set_label_name(root: &mut impl Widget, explicit: Option<&str>, text: &str) {
    let semantics = root.semantics_handle();
    if let Some(name) = explicit.filter(|name| !name.trim().is_empty()) {
        semantics.set_name(name);
    } else {
        semantics.set_name_from_content(text);
    }
}

#[derive(Clone, Copy, Default)]
pub struct LabelProps<'a> {
    pub text: &'a str,
    pub accessible_name: Option<&'a str>,
    /// An explicit native control in the same tree, equivalent to the source label's htmlFor.
    pub target: Option<ElementId>,
    /// Native counterpart of the source's group-data-[disabled=true] ancestor selector.
    pub group_disabled: Option<&'a StateCell<bool>>,
    /// Native counterpart of peer-disabled: fades and changes the cursor, without disabling children.
    pub peer_disabled: Option<&'a StateCell<bool>>,
    pub has_custom_content: bool,
}
#[component(hierarchy:root {surface {content {text}}}, initialize:initialize, prepare:prepare)]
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
    #[default(None)]
    typography: Option<Typography>,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
    #[default(None)]
    source_owners: Option<[Provider; 4]>,
    #[default(LabelLink::default())]
    link: LabelLink,
    #[default(StateCell::new(false))]
    peer_disabled: StateCell<bool>,
    #[default(None)]
    applied_peer_disabled: Option<bool>,
}
impl Label {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.link.attach(ctx, self.root.as_ref())?;
        let source = Provider::new(ctx, self.root.as_ref())?;
        source.bind(
            ctx,
            &State::new(Attributes::default().with("slot", "label")),
        )?;
        self.source_owners = Some([
            source,
            Provider::children_host(ctx, self.surface.as_ref())?,
            Provider::children_host(ctx, self.text.as_ref())?,
            Provider::children_host(ctx, self.content.as_ref())?,
        ]);
        // The Label already declares the convenience caption as its own semantic text.
        self.text
            .semantics_handle()
            .set_excluded_from_descendant_text(true);
        self.typography = Some(Typography::new(ctx, self.id())?);
        self.direction = Some(use_layout_direction(ctx, self.content.as_ref())?);
        self.bindings.attach(ctx, self.id())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.typography.as_ref().unwrap().prepare(ctx)?;
        self.direction.as_ref().unwrap().prepare(ctx)?;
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
        self.typography.as_ref().unwrap().prepare(ctx)?;
        self.root.drop_events(ctx)?;
        self.bindings.clear();
        self.typography.as_ref().unwrap().configure(
            ctx,
            &self.bindings,
            theme,
            gfx_ui::text::TextLineHeight::Multiple(1.0),
            None,
        )?;
        self.link
            .rebind_native(props.target, props.has_custom_content)?;
        self.root
            .color(Color::TRANSPARENT)
            .flex_direction(flex_row())
            .align_items(align_center())
            .semantic_role(SemanticRole::Label);
        set_label_name(self.root.as_mut(), props.accessible_name, props.text);
        self.surface
            .color(Color::TRANSPARENT)
            .width(pct(100.0))
            .min_width(px(0.0))
            .flex_grow(1.0)
            .flex_direction(flex_row())
            .align_items(align_center());
        self.text
            .text(props.text.to_owned())
            .visible(!props.text.is_empty());
        // The static caption and caller's children share one flex containing block.
        // A nested intrinsic-width slot gives percentage children the wrong basis.
        self.content
            .semantics_handle()
            .set_name_from_descendant_text(props.has_custom_content);
        let direction = self.direction.as_ref().unwrap();
        direction.prepare(ctx)?;
        let flow = direction.source();
        let inline = self.bindings.cell([flow.dependency()], move || {
            flow.get_val().unwrap_or_default()
        });
        self.content
            .mounted_children_visible(props.has_custom_content)
            .width(pct(100.0))
            .min_width(px(0.0))
            .flex_direction(flex_row())
            .layout_direction(&inline)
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
