//! Native shadcn Base navigation with one shared, anchored link viewport.
mod action;
mod content;
mod hierarchy;
mod indicator;
mod keyboard_scope;
mod model;
mod state;
mod surface;

pub use crate::{
    anchored::{Align, AnchorRect, Placement, Position, Side},
    separator::Orientation,
};
pub use action::{
    NavigationMenuLink, NavigationMenuLinkEvents, NavigationMenuLinkProps, NavigationMenuLinkScope,
    NavigationMenuTrigger, NavigationMenuTriggerProps, NavigationMenuTriggerStyle,
    navigation_menu_trigger_style,
};
pub use content::{NavigationMenuContent, NavigationMenuContentContext};
pub use indicator::NavigationMenuIndicator;
pub use model::{NavigationMenuContext, NavigationMenuItemContext};
pub use state::{
    NavigationMenuActivationDirection, NavigationMenuChangeEvent, NavigationMenuChangeHandler,
    NavigationMenuChangeReason, NavigationMenuEvents, NavigationMenuState,
};
pub use surface::{NavigationMenuPositioner, NavigationMenuPositionerProps};

use crate::{
    direction::{DirectionReading, use_direction},
    theme::Theme,
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, DynChildrenHandle, Rect},
    layout::StyleExt,
    lib::taffy::Dimension,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
};
use keyboard_scope::KeyboardScope;
use std::{rc::Rc, time::Duration};

#[derive(Clone, Copy)]
pub struct NavigationMenuProps<'a> {
    pub accessible_name: Option<&'a str>,
    pub delay: Duration,
    pub close_delay: Duration,
    pub positioner: NavigationMenuPositionerProps<'a>,
}

impl Default for NavigationMenuProps<'_> {
    fn default() -> Self {
        Self {
            accessible_name: None,
            delay: Duration::from_millis(50),
            close_delay: Duration::from_millis(50),
            positioner: NavigationMenuPositionerProps::default(),
        }
    }
}

#[component(hierarchy:root {body positioner}, initialize:initialize, prepare:prepare)]
pub struct NavigationMenu<
    T: Clone + PartialEq + 'static = usize,
    W: Widget + StyleExt + 'static = DynChildren,
> {
    #[child]
    pub root: Rect,
    #[child]
    body: W,
    #[child]
    positioner: NavigationMenuPositioner,
    #[default(None)]
    model: Option<Rc<model::Model<T>>>,
}

impl<T: Clone + PartialEq + 'static, W: Widget + StyleExt + 'static> NavigationMenu<T, W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root
            .color(Color::TRANSPARENT)
            .semantic_role(SemanticRole::Navigation)
            .width(Dimension::max_content())
            .align_items(align_center())
            .justify_content(justify_center());
        let direction = use_direction(ctx, self.root.as_ref())?;
        self.model = Some(model::Model::new(
            ctx,
            self.root.as_ref(),
            self.positioner.popup_id(),
            direction,
            self.positioner.bounds.clone(),
            self.positioner.placement(),
        )?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let model = self.model.as_ref().unwrap();
        model.prepare(ctx)?;
        if let Some(nested) = model.nesting_change(ctx) {
            self.root.semantics_handle().set_role(if nested {
                SemanticRole::Generic
            } else {
                SemanticRole::Navigation
            });
        }
        Ok(())
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &NavigationMenuState<T>,
        props: NavigationMenuProps<'_>,
        events: NavigationMenuEvents<T>,
    ) -> gfx_ui::errors::Result<()> {
        props
            .positioner
            .position_source
            .map_or(props.positioner.position, |v| v.get_val())
            .validate()?;
        let model = self.model.as_ref().unwrap();
        model.configure(ctx, state, &props, events)?;
        self.positioner
            .configure(ctx, theme, props.positioner, model)?;
        self.root
            .accessible_name(props.accessible_name.unwrap_or_default());
        Ok(())
    }

    pub fn context(&self) -> NavigationMenuContext<T> {
        self.model.as_ref().unwrap().context()
    }

    pub fn body_mut(&mut self) -> &mut Box<W> {
        &mut self.body
    }

    pub fn positioner_mut(&mut self) -> &mut NavigationMenuPositioner {
        &mut self.positioner
    }
}

impl<T: Clone + PartialEq + 'static> NavigationMenu<T> {
    pub fn body(&self) -> DynChildrenHandle {
        self.body.handle()
    }
}

#[component(hierarchy:root {body}, initialize:initialize, prepare:prepare)]
pub struct NavigationMenuList<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: Rect,
    #[child]
    body: W,
    #[default(None)]
    keyboard_scope: Option<Rc<KeyboardScope>>,
}

impl<W: Widget + StyleExt + 'static> NavigationMenuList<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.keyboard_scope = Some(KeyboardScope::new(ctx, self.root.as_ref(), false)?);
        self.root
            .color(Color::TRANSPARENT)
            .semantic_role(SemanticRole::List);
        self.body
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center())
            .gap(px(0.0));
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.keyboard_scope.as_ref().unwrap().prepare(ctx)
    }

    pub fn body_mut(&mut self) -> &mut Box<W> {
        &mut self.body
    }
}

impl NavigationMenuList {
    pub fn body(&self) -> DynChildrenHandle {
        self.body.handle()
    }
}

#[component(hierarchy:root {body}, initialize:initialize, prepare:prepare)]
pub struct NavigationMenuItem<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: Rect,
    #[child]
    body: W,
    #[default(None)]
    direction: Option<Rc<DirectionReading>>,
}
impl<W: Widget + StyleExt + 'static> NavigationMenuItem<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction = Some(Rc::new(use_direction(ctx, self.root.as_ref())?));
        self.root
            .color(Color::TRANSPARENT)
            .semantic_role(SemanticRole::ListItem)
            .flex_direction(flex_column())
            .align_items(align_stretch());
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)
    }

    pub fn context<T: Clone + PartialEq + 'static>(
        &self,
        ctx: &BuildContext,
        menu: &NavigationMenuContext<T>,
        value: T,
    ) -> gfx_ui::errors::Result<NavigationMenuItemContext<T>> {
        menu.validate(ctx)?;
        let direction = self.direction.as_ref().unwrap();
        direction.prepare(ctx)?;
        Ok(NavigationMenuItemContext {
            menu: menu.clone(),
            value,
            direction: direction.clone(),
        })
    }

    pub fn body_mut(&mut self) -> &mut Box<W> {
        &mut self.body
    }
}
impl NavigationMenuItem {
    pub fn body(&self) -> DynChildrenHandle {
        self.body.handle()
    }
}
