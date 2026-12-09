use crate::{
    button::{Button, ButtonProps, ButtonVariant},
    dialog::{DialogActionEvents, DialogClose, DialogContext},
    popup_parts::{self, Kind, Part},
    prose::ProseScope,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, SvgChildPlacement, Text},
    layout::StyleExt,
    macros::component,
    semantics::SemanticText,
    var::{DerivedCell, StateCell},
};
#[derive(Clone, Copy, Default)]
pub struct AlertDialogPartProps<'a> {
    pub viewport_width: Option<&'a StateCell<f32>>,
}
macro_rules! container {
    ($name:ident,$kind:ident $(, $svg_placement:ident)?) => {
        #[component(hierarchy:root,initialize:initialize,prepare:prepare)]
        pub struct $name {
            #[child]
            pub root: DynChildren,
            #[default(None)]
            part: Option<Part>,
            #[default(StateCell::new(960.0))]
            viewport: StateCell<f32>,
            $(#[default(None)]
            $svg_placement: Option<DerivedCell<SvgChildPlacement>>,)?
        }
        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::$kind)?);
                self.viewport = popup_parts::viewport(self.root.as_mut(), ctx);
                Ok(())
            }
            fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                $(if let Some(placement) = &self.$svg_placement {
                    ctx.provide_svg_child_placement(self.id(), placement.get_val())?;
                })?
                self.part.as_ref().unwrap().prepare(ctx)
            }
            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
                props: AlertDialogPartProps<'_>,
            ) -> gfx_ui::errors::Result<()> {
                let part = self.part.as_ref().unwrap();
                part.validate(ctx)?;
                part.bindings.clear();
                popup_parts::bind_part(part, props.viewport_width.unwrap_or(&self.viewport));
                super::skin::container(ctx, &mut self.root, part, theme)?;
                $(self.$svg_placement = Some(super::skin::media_svg(ctx, self.id(), part, theme)?);)?
                Ok(())
            }
        }
    };
}
container!(AlertDialogHeader, Header);
container!(AlertDialogFooter, Footer);
container!(AlertDialogMedia, Media, svg_placement);
macro_rules! text_part {
    ($name:ident,$kind:ident,$title:literal $(, $links:ident)?) => {
        #[component(hierarchy:root,initialize:initialize,prepare:prepare)]
        pub struct $name<W: Widget + StyleExt + 'static = Text> {
            #[child]
            pub root: W,
            #[default(None)]
            part: Option<Part>,
            #[default(StateCell::new(960.0))]
            viewport: StateCell<f32>,
            $(#[default(None)]
            $links: Option<ProseScope>,)?
        }
        impl<W: Widget + StyleExt + 'static> $name<W> {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::$kind)?);
                self.viewport = popup_parts::viewport(self.root.as_mut(), ctx);
                Ok(())
            }
            fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                if let Some((width, _)) = ctx.viewport_size() {
                    self.viewport.set_if_changed(width);
                }
                self.part.as_ref().unwrap().prepare(ctx)
            }
            /// Style an authored native root and publish its accessible text.
            /// For inline content, the name is the reading-order text of the entire part.
            pub fn configure_content(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
                name: impl Into<SemanticText>,
                props: AlertDialogPartProps<'_>,
            ) -> gfx_ui::errors::Result<()> {
                self.bind_text(ctx, theme, name, props)?;
                $(if self.$links.is_none() {
                    self.$links = Some(ProseScope::direct_link_descendants_with_style(
                        ctx, self.root.as_ref(), 3, false,
                    )?);
                })?
                Ok(())
            }

            fn bind_text(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
                name: impl Into<SemanticText>,
                props: AlertDialogPartProps<'_>,
            ) -> gfx_ui::errors::Result<()> {
                let part = self.part.as_ref().unwrap();
                part.validate(ctx)?;
                part.bindings.clear();
                let viewport = props.viewport_width.unwrap_or(&self.viewport);
                popup_parts::bind_part(part, viewport);
                super::skin::text(ctx, self.root.as_mut(), part, theme, name, viewport)
            }

            /// Register the composed native root as this dialog's title or description.
            pub fn configure_content_in<P: Clone + 'static>(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
                name: impl Into<SemanticText>,
                context: &DialogContext<P>,
            ) -> gfx_ui::errors::Result<()> {
                context.validate_window(ctx)?;
                self.configure_content(ctx, theme, name, AlertDialogPartProps::default())?;
                self.register(ctx, context)
            }

            fn register<P: Clone + 'static>(
                &self,
                ctx: &BuildContext,
                context: &DialogContext<P>,
            ) -> gfx_ui::errors::Result<()> {
                context.register_text(ctx, self.id(), $title, &self.part.as_ref().unwrap().bindings)?;
                Ok(())
            }
        }
        impl $name<Text> {
            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
                text: &str,
                props: AlertDialogPartProps<'_>,
            ) -> gfx_ui::errors::Result<()> {
                self.bind_text(ctx, theme, text, props)?;
                self.root.text(text.to_owned());
                if !$title {
                    self.root.fit_wrapped_width(true);
                }
                Ok(())
            }
            pub fn configure_in<P: Clone + 'static>(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
                text: &str,
                context: &DialogContext<P>,
            ) -> gfx_ui::errors::Result<()> {
                context.validate_window(ctx)?;
                self.configure(ctx, theme, text, AlertDialogPartProps::default())?;
                self.register(ctx, context)
            }
        }
    };
}
text_part!(AlertDialogTitle, Title, true);
text_part!(AlertDialogDescription, Description, false, links);
#[derive(Clone)]
pub struct AlertDialogCancelProps<'a> {
    pub button: ButtonProps<'a>,
}
impl Default for AlertDialogCancelProps<'_> {
    fn default() -> Self {
        Self {
            button: ButtonProps {
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
        }
    }
}
impl<'a> AlertDialogCancelProps<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            button: ButtonProps {
                label,
                ..Self::default().button
            },
        }
    }
}
#[component(hierarchy:root)]
pub struct AlertDialogCancel {
    #[child]
    pub root: DialogClose<Button>,
}
impl AlertDialogCancel {
    pub fn configure<P: Clone + 'static>(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &DialogContext<P>,
        props: AlertDialogCancelProps<'_>,
        events: DialogActionEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .configure(ctx, theme, context, props.button, events)
    }
}
