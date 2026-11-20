//! Independently composable native parts of the pinned Base Attachment recipe.
//! Attachment presents a file; upload, persistence and navigation remain caller-owned.
mod action;
mod context;
mod group;
mod image;
mod media_spinner;
mod skin;
mod title;
mod trigger;
use crate::{data, theme::Theme};
pub use action::{AttachmentAction, AttachmentActionProps};
use context::{Kind, Part, Scope};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, Svg, SvgDescendantDefaults, SvgDescendantStyle},
    interaction::PointerEvents,
    layout::StyleExt,
    macros::component,
    var::{State, StateCell},
};
pub use group::AttachmentGroup;
pub use image::{AttachmentImage, AttachmentImageSource};
use media_spinner::MediaSpinnerSizing;
pub use title::AttachmentTitle;
pub use trigger::{AttachmentTrigger, AttachmentTriggerProps};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentState {
    Idle,
    Uploading,
    Processing,
    Error,
    #[default]
    Done,
}
impl AttachmentState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Uploading => "uploading",
            Self::Processing => "processing",
            Self::Error => "error",
            Self::Done => "done",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentSize {
    #[default]
    Default,
    Sm,
    Xs,
}
impl AttachmentSize {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Xs => "xs",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentOrientation {
    #[default]
    Horizontal,
    Vertical,
}
impl AttachmentOrientation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentMediaVariant {
    #[default]
    Icon,
    Image,
}
#[derive(Clone, Copy, Default)]
pub struct AttachmentProps<'a> {
    pub state: AttachmentState,
    pub state_source: Option<&'a StateCell<AttachmentState>>,
    pub size: AttachmentSize,
    pub size_source: Option<&'a StateCell<AttachmentSize>>,
    pub orientation: AttachmentOrientation,
    pub orientation_source: Option<&'a StateCell<AttachmentOrientation>>,
}
#[derive(Clone, Copy, Default)]
pub struct AttachmentMediaProps<'a> {
    pub variant: AttachmentMediaVariant,
    pub variant_source: Option<&'a StateCell<AttachmentMediaVariant>>,
    /// Optional ordinary SVG child. Custom native content may also be authored on root.
    pub icon: Option<&'a str>,
}
macro_rules! part {
    ($name:ident,$kind:ident) => {
        #[component(hierarchy:root,initialize:initialize,prepare:prepare)]
        pub struct $name {
            #[child]
            pub root: DynChildren,
            #[default(None)]
            part: Option<Part>,
            #[default(None)]
            data: Option<data::Provider>,
        }
        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::$kind)?);
                self.data = Some(data::Provider::new(ctx, self.root.as_ref())?);
                Ok(())
            }
            fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part.as_ref().unwrap().prepare(ctx)
            }
        }
    };
}
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct Attachment {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    data: Option<data::Provider>,
    #[default(StateCell::new(false))]
    focused: StateCell<bool>,
    #[default(StateCell::new(false))]
    hovered: StateCell<bool>,
    #[default(None)]
    pointer: Option<gfx_ui::interaction::PointerObserver>,
}
impl Attachment {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Root)?);
        self.data = Some(data::Provider::new(ctx, self.root.as_ref())?);
        let id = self.id();
        let hovered = self.hovered.clone();
        self.pointer = Some(ctx.pointer_observer(id, move |event| {
            hovered.set_if_changed(event.is_within(id));
            Ok(())
        })?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)?;
        self.focused
            .set_if_changed(ctx.focused_element().is_some_and(|id| {
                ctx.tree
                    .node(id)
                    .is_ok_and(|n| n.ancestors().any(|a| a.id() == self.id()))
            }));
        Ok(())
    }
}

part!(AttachmentContent, Content);
part!(AttachmentDescription, Description);
part!(AttachmentActions, Actions);
impl Attachment {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: AttachmentProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        part.bindings.clear();
        let state = props
            .state_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.state));
        let size = props
            .size_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.size));
        let orientation = props
            .orientation_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.orientation));
        let attrs = State::new(data::Attributes::default());
        self.data.as_ref().unwrap().bind(ctx, &attrs)?;
        let (a, s, z, o) = (
            attrs.clone(),
            state.clone(),
            size.clone(),
            orientation.clone(),
        );
        let publish = std::rc::Rc::new(move || {
            a.set_if_changed(
                data::Attributes::default()
                    .with("slot", "attachment")
                    .with("state", s.get_val().as_str())
                    .with("size", z.get_val().as_str())
                    .with("orientation", o.get_val().as_str()),
            )
        });
        let p = publish.clone();
        part.bindings.watch(&state, move |_| {
            p();
        });
        let p = publish.clone();
        part.bindings.watch(&size, move |_| {
            p();
        });
        part.bindings.watch(&orientation, move |_| {
            publish();
        });
        let root_size = size.clone();
        let scope = part.bindings.cell([size.dependency()], move || {
            Scope::Size(root_size.get_val())
        });
        part.bind_scope_source(scope.as_state());
        skin::root(
            ctx,
            &mut self.root,
            part,
            theme,
            size,
            orientation,
            (self.focused.clone(), self.hovered.clone()),
        )
    }
}
macro_rules! configure_part {
    ($name:ident,$kind:ident,$slot:literal) => {
        impl $name {
            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
            ) -> gfx_ui::errors::Result<()> {
                let part = self.part.as_ref().unwrap();
                part.validate(ctx)?;
                part.bindings.clear();
                self.data.as_ref().unwrap().bind(
                    ctx,
                    &State::new(data::Attributes::default().with("slot", $slot)),
                )?;
                skin::plain(ctx, &mut self.root, part, theme, Kind::$kind)
            }
        }
    };
}
configure_part!(AttachmentContent, Content, "attachment-content");
configure_part!(AttachmentDescription, Description, "attachment-description");
configure_part!(AttachmentActions, Actions, "attachment-actions");

#[component(hierarchy:root {glyph},initialize:initialize,prepare:prepare)]
pub struct AttachmentMedia {
    #[child]
    #[opacity]
    pub root: DynChildren,
    #[child]
    pub glyph: Svg,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    data: Option<data::Provider>,
    #[default(None)]
    spinner_sizing: Option<MediaSpinnerSizing>,
}
impl AttachmentMedia {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Media)?);
        self.data = Some(data::Provider::new(ctx, self.root.as_ref())?);
        self.spinner_sizing = Some(MediaSpinnerSizing::new(ctx, self.root.as_ref()));
        self.glyph.visible(false);
        self.glyph.semantics_handle().set_excluded(true);
        ctx.provide_svg_descendant_style(
            self.root.id(),
            SvgDescendantStyle {
                inherit_current_color: true,
                ..Default::default()
            },
        )?;
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.prepare(ctx)?;
        let facts = part.facts().get_val();
        self.spinner_sizing
            .as_mut()
            .unwrap()
            .prepare(ctx, self.root.id(), facts.vertical)?;
        let size = if facts.xs {
            14.
        } else if facts.vertical {
            24.
        } else {
            16.
        };
        // Publish defaults on the media so caller-owned SVGs receive the same rules as the glyph.
        // The renderer reuses stable rules and preserves explicit child dimensions.
        ctx.provide_svg_descendant_defaults(
            self.root.id(),
            SvgDescendantDefaults {
                size: Some([size; 2]),
                pointer_events: Some(PointerEvents::None),
                ..Default::default()
            },
        )?;
        Ok(())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: AttachmentMediaProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let document = props
            .icon
            .map(|s| gfx_ui::elements::SvgDocument::parse(s, gfx_ui::Color::BLACK))
            .transpose()?;
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        part.bindings.clear();
        let variant = props
            .variant_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.variant));
        let media_variant = variant.clone();
        let scope = part.bindings.cell([variant.dependency()], move || {
            Scope::Media(media_variant.get_val())
        });
        part.bind_scope_source(scope.as_state());
        let attrs = State::new(data::Attributes::default());
        self.data.as_ref().unwrap().bind(ctx, &attrs)?;
        part.bindings.watch(&variant, move |v| {
            attrs.set_if_changed(
                data::Attributes::default()
                    .with("slot", "attachment-media")
                    .with(
                        "variant",
                        if v == AttachmentMediaVariant::Image {
                            "image"
                        } else {
                            "icon"
                        },
                    ),
            );
        });
        self.glyph.visible(document.is_some());
        if let Some(d) = document {
            self.glyph.document(d);
        }
        skin::media(ctx, &mut self.root, part, theme, variant)
    }
}

#[cfg(test)]
mod tests;
