use crate::{
    button::{Button, ButtonProps, ButtonVariant},
    dialog::{DialogActionEvents, DialogClose, DialogContext},
    popup_parts::{self, Kind, Part},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, SvgChildPlacement, Text},
    macros::component,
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
    ($name:ident,$kind:ident,$title:literal) => {
        #[component(hierarchy:root,initialize:initialize,prepare:prepare)]
        pub struct $name {
            #[child]
            pub root: Text,
            #[default(None)]
            part: Option<Part>,
            #[default(StateCell::new(960.0))]
            viewport: StateCell<f32>,
        }
        impl $name {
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
            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
                text: &str,
                props: AlertDialogPartProps<'_>,
            ) -> gfx_ui::errors::Result<()> {
                let part = self.part.as_ref().unwrap();
                part.validate(ctx)?;
                part.bindings.clear();
                let viewport = props.viewport_width.unwrap_or(&self.viewport);
                popup_parts::bind_part(part, viewport);
                super::skin::text(ctx, &mut self.root, part, theme, text, viewport)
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
                context.register_text(
                    ctx,
                    self.id(),
                    $title,
                    &self.part.as_ref().unwrap().bindings,
                )?;
                Ok(())
            }
        }
    };
}
text_part!(AlertDialogTitle, Title, true);
text_part!(AlertDialogDescription, Description, false);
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
