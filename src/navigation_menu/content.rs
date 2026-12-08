//! The active content alone participates in intrinsic measurement and tab order.
use super::{
    NavigationMenuActivationDirection, NavigationMenuContext, NavigationMenuItemContext,
    keyboard_scope::KeyboardScope,
};
use crate::{bindings::Bindings, direction::Direction, scoped, style::Style, theme::Theme};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, DynChildrenHandle, Rect},
    ids::ElementId,
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{Dimension, LengthPercentage, Position},
    },
    macros::component,
    prelude::*,
    var::StateCell,
};
use std::rc::Rc;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct PanelStyle(pub bool);

#[derive(Clone)]
pub struct NavigationMenuContentContext<T: Clone + PartialEq + 'static = usize> {
    pub(super) menu: NavigationMenuContext<T>,
    pub(super) id: ElementId,
}

#[component(hierarchy:root {body}, initialize:initialize, prepare:prepare)]
pub struct NavigationMenuContent<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    #[opacity]
    #[view_transform]
    pub root: Rect,
    #[child]
    body: W,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(StateCell::new(0.0))]
    width: StateCell<f64>,
    #[default(None)]
    inherited_direction: Option<scoped::Provider<Direction>>,
    #[default(None)]
    _panel_style: Option<scoped::Provider<PanelStyle>>,
    #[default(None)]
    keyboard_scope: Option<Rc<KeyboardScope>>,
}

impl<W: Widget + StyleExt + 'static> NavigationMenuContent<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.inherited_direction = Some(scoped::Provider::inherited(ctx, self.root.as_ref())?);
        let panel_style = scoped::Provider::new(ctx, self.root.as_ref())?;
        panel_style.value().set(PanelStyle(true));
        self._panel_style = Some(panel_style);
        self.keyboard_scope = Some(KeyboardScope::new(ctx, self.root.as_ref(), true)?);
        self.root
            .color(Color::TRANSPARENT)
            .visible(false)
            .flex_shrink(0.0)
            .width(Dimension::max_content())
            .flex_direction(flex_column())
            .align_items(align_stretch());
        self.body
            .flex_direction(flex_column())
            .align_items(align_stretch());
        let width = self.width.clone();
        let id = self.id();
        self.root.on_layout_update(ctx, move |event| {
            width.set_if_changed(f64::from(event.size(id)?.0));
            Ok(())
        });
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.keyboard_scope.as_ref().unwrap().prepare(ctx)
    }

    pub fn configure<T: Clone + PartialEq + 'static>(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        item: &NavigationMenuItemContext<T>,
    ) -> gfx_ui::errors::Result<NavigationMenuContentContext<T>> {
        let model = item.menu.validate(ctx)?;
        // A dynamic mount can observe the committed item while configuring its
        // candidate panel. The source item prepares its reading in its own lifecycle.
        let item_direction = item.direction.read_source(ctx)?;
        let id = self.id();
        self.bindings.clear();
        let b = &self.bindings;
        model.register_panel(ctx, id, item.value.clone(), b)?;
        // Mounting into the shared popup relocates this subtree. Forward the
        // author's live item context to the panel's real native root.
        let inherited = self.inherited_direction.as_ref().unwrap().value();
        b.watch(&item_direction, move |direction| {
            inherited.set_if_changed(direction);
        });
        let visual = &model.presentation;
        let panels = visual.panels.clone();
        self.root.visible(&b.cell([panels.dependency()], move || {
            let p = panels.get_val();
            p.active == Some(id) || p.outgoing == Some(id)
        }));
        let panels = visual.panels.clone();
        self.root.position(&b.cell([panels.dependency()], move || {
            let p = panels.get_val();
            if p.active.is_some() && p.outgoing == Some(id) {
                Position::Absolute
            } else {
                Position::Relative
            }
        }));
        self.root.inset_top(px(0.0)).inset_left(px(0.0));
        let panels = visual.panels.clone();
        let active = b.cell([panels.dependency()], move || {
            panels.get_val().active == Some(id)
        });
        let (handle, semantics) = (self.root.interaction_handle(), self.root.semantics_handle());
        b.watch(active.as_state(), move |active| {
            handle.set_enabled(active);
            semantics.set_excluded(!active);
        });
        let (panels, slide) = (visual.panels.clone(), visual.slide.clone());
        self.root
            .opacity(&b.cell([panels.dependency(), slide.dependency()], move || {
                let p = panels.get_val();
                if p.active.is_some() && p.outgoing.is_some() {
                    if p.active == Some(id) {
                        slide.get_val()
                    } else {
                        1.0 - slide.get_val()
                    }
                } else {
                    1.0
                }
            }));
        let (panels, slide, width) = (
            visual.panels.clone(),
            visual.slide.clone(),
            self.width.clone(),
        );
        self.root.translate(&b.cell(
            [panels.dependency(), slide.dependency(), width.dependency()],
            move || {
                let p = panels.get_val();
                if p.active.is_none() || p.outgoing.is_none() {
                    return Affine::IDENTITY;
                }
                let sign = match p.direction {
                    NavigationMenuActivationDirection::Left => -1.0,
                    NavigationMenuActivationDirection::Right => 1.0,
                    _ => 0.0,
                };
                let progress = f64::from(slide.get_val());
                let travel = if p.active == Some(id) {
                    1.0 - progress
                } else {
                    -progress
                };
                Affine::translate((sign * width.get_val() * travel * 0.5, 0.0))
            },
        ));
        let style = theme.style.clone();
        let padding = b.cell([style.dependency()], move || {
            LengthPercentage::length(if style.get_val() == Style::Nova {
                4.0
            } else {
                8.0
            })
        });
        let style = theme.style.clone();
        let right = b.cell([style.dependency()], move || {
            LengthPercentage::length(if style.get_val() == Style::Nova {
                4.0
            } else {
                10.0
            })
        });
        self.root.pad(&padding).pad_right(&right);
        Ok(NavigationMenuContentContext {
            menu: item.menu.clone(),
            id,
        })
    }

    pub fn body_mut(&mut self) -> &mut Box<W> {
        &mut self.body
    }
}

impl NavigationMenuContent {
    pub fn body(&self) -> DynChildrenHandle {
        self.body.handle()
    }
}
