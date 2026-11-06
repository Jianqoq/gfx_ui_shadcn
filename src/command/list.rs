//! The fixed maximum belongs to the viewport; item layout retains the natural list height.
use super::{CommandContext, keyboard, model::Kind};
use crate::{
    bindings::Bindings,
    owner::Owner,
    scroll_area::{ScrollArea, ScrollAreaProps},
    theme::Theme,
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    lib::taffy::{Dimension, Display},
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    var::StateCell,
};

use std::{cell::RefCell, rc::Rc};

const MAX_HEIGHT: f32 = 288.;

#[component(hierarchy:root,initialize:initialize)]
pub struct CommandList<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: ScrollArea<W>,
    #[default(None)]
    owner: Option<Owner>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(StateCell::new(None))]
    height: StateCell<Option<f32>>,
    #[default(Rc::default())]
    command: Rc<RefCell<Option<CommandContext>>>,
}
impl<W: Widget + StyleExt + 'static> CommandList<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Command List")?);
        self.bindings.attach(ctx, self.id())?;
        let c = self.command.clone();
        keyboard::install_focus_keys(
            ctx,
            self.root.inner.root.as_mut(),
            move || c.borrow().clone(),
            false,
        );
        let content = &mut self.root.inner.content;
        let sizer = content.id();
        let height = self.height.clone();
        let c = self.command.clone();
        content.on_layout_update(ctx, move |event| {
            height.set_if_changed(Some(event.size(sizer)?.1));
            let model = c.borrow().as_ref().and_then(|command| command.model().ok());
            if let Some(m) = model {
                let ctx = event.build_context()?;
                m.reveal(ctx.tree)?;
            }
            Ok(())
        });
        Ok(())
    }
    pub fn body_mut(&mut self) -> &mut W {
        self.root.content_mut()
    }
    /// Natural sizer height before the viewport's maximum and scrolling are applied.
    pub fn content_height(&self) -> StateCell<Option<f32>> {
        self.height.clone()
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        command: &CommandContext,
        label: &str,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let m = command.model()?;
        m.validate(ctx)?;
        self.bindings.clear();
        self.root
            .configure(ctx, theme, ScrollAreaProps::default())?;
        self.command.replace(Some(command.clone()));
        self.root.set_viewport_focusable(false);
        let scroll = self.root.context();
        let inner = &mut self.root.inner;
        inner.vertical.display(Display::None);
        inner.horizontal.display(Display::None);
        inner.viewport.ring(0., Color::TRANSPARENT);

        let root = &mut inner.root;
        root.semantic_role(SemanticRole::ListBox)
            .accessible_name(
                if label.is_empty() {
                    "Suggestions"
                } else {
                    label
                }
                .to_owned(),
            )
            .semantic_active_descendant(m.active_descendant());
        root.interaction_handle().set_focus_target(true);
        root.interaction_handle().set_tab_stop(false);
        let id = root.id();
        let sizer = inner.content.id();
        m.register(
            ctx,
            root.as_mut(),
            Kind::List { sizer, scroll },
            &self.bindings,
        )?;
        root.semantics_handle().set_logical_children(m.children(id));

        inner
            .content
            .width(pct(100.))
            .flex_direction(flex_column())
            .flex_shrink(0.);

        let height = self.height.clone();
        self.root
            .width(pct(100.))
            .max_height(px(MAX_HEIGHT))
            .height(&self.bindings.cell([height.dependency()], move || {
                height
                    .get_val()
                    .map_or_else(Dimension::auto, |h| Dimension::length(h.min(MAX_HEIGHT)))
            }));
        Ok(())
    }
}
