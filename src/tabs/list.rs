//! Source List recipe and its explicit native context; no layout wrapper is added.
use super::{TabsContext, TabsListState, TabsOrientation, TabsVariant};
use crate::{
    bindings::Bindings, direction::DirectionReading, owner::Owner, style::Style, theme::Theme,
};
use gfx_ui::var::StateCell;
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    ids::ElementId,
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::BorderRadius,
    semantics::{SemanticOrientation, SemanticRole},
    text::TextStyle,
};
use std::{cell::Cell, rc::Rc};
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TabsListRecipe {
    pub height: Option<f32>,
    pub padding: f32,
    pub radius: f32,
    pub gap: f32,
}
pub fn tabs_list_variants(
    style: Style,
    variant: TabsVariant,
    orientation: TabsOrientation,
    radius: f32,
) -> TabsListRecipe {
    TabsListRecipe {
        height: (orientation == TabsOrientation::Horizontal).then_some(if style == Style::Nova {
            32.0
        } else {
            36.0
        }),
        padding: 3.0,
        radius: if variant == TabsVariant::Default {
            radius
        } else {
            0.0
        },
        gap: if variant == TabsVariant::Line {
            4.0
        } else {
            0.0
        },
    }
}
pub struct TabsListContext<T: Clone + PartialEq + 'static = usize> {
    pub(super) root: TabsContext<T>,
    pub(super) id: ElementId,
    pub(super) state: TabsListState,
    alive: Rc<Cell<bool>>,
}
impl<T: Clone + PartialEq + 'static> Clone for TabsListContext<T> {
    fn clone(&self) -> Self {
        Self {
            root: self.root.clone(),
            id: self.id,
            state: self.state.clone(),
            alive: self.alive.clone(),
        }
    }
}
impl<T: Clone + PartialEq + 'static> TabsListContext<T> {
    pub(super) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<super::model::Model<T>> {
        anyhow::ensure!(
            self.alive.get() && ctx.tree.has_node(self.id),
            "Tabs List has retired"
        );
        let model = self.root.model()?;
        model.validate(ctx)?;
        Ok(model)
    }
}
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct TabsList<T: Clone + PartialEq + 'static = usize> {
    #[child]
    pub root: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    owner: Option<Owner>,
    #[default(None)]
    context: Option<TabsListContext<T>>,
    #[default(None)]
    direction: Option<DirectionReading>,
    #[default(TabsListState{direction:Some(StateCell::new(crate::direction::Direction::Ltr)),..Default::default()})]
    presented: TabsListState,
}
impl<T: Clone + PartialEq + 'static> TabsList<T> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Tabs List")?);
        self.bindings.attach(ctx, self.id())?;
        self.direction = Some(crate::direction::use_direction(ctx, self.root.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        self.direction.as_ref().unwrap().prepare(ctx)?;
        if let Some(c) = &self.context {
            c.validate(ctx)?.prepare(ctx)?;
        }
        Ok(())
    }
    pub fn context(&self) -> anyhow::Result<TabsListContext<T>> {
        self.context
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Tabs List is not configured"))
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        root: &TabsContext<T>,
        state: &TabsListState,
        name: Option<&str>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let model = root.model()?;
        model.validate(ctx)?;
        let orientation = model.state()?.orientation;
        self.bindings.clear();
        if self
            .context
            .as_ref()
            .is_some_and(|c| !c.root.same_owner(root))
        {
            self.context.take().unwrap().alive.set(false);
        }
        if self.context.is_none() {
            let alive = Rc::new(Cell::new(true));
            let lease = alive.clone();
            ctx.on_unmount(self.id(), move |_| {
                lease.set(false);
                Ok(())
            })?;
            self.context = Some(TabsListContext {
                root: root.clone(),
                id: self.id(),
                state: self.presented.clone(),
                alive,
            });
        }
        // Descendants retain these output identities. Replacing List inputs must neither retire
        // their context nor leave their keyboard/style subscriptions on the old configuration.
        let next = self.presented.activate_on_focus.clone();
        self.bindings
            .watch(&state.activate_on_focus, move |v| next.set_if_changed(v));
        let next = self.presented.loop_focus.clone();
        self.bindings
            .watch(&state.loop_focus, move |v| next.set_if_changed(v));
        let next = self.presented.variant.clone();
        self.bindings
            .watch(&state.variant, move |v| next.set_if_changed(v));
        let direction = state
            .direction
            .clone()
            .unwrap_or_else(|| self.direction.as_ref().unwrap().source());
        let next = self.presented.direction.as_ref().unwrap().clone();
        self.bindings
            .watch(&direction, move |v| next.set_if_changed(v));
        let state = &self.presented;
        let style = theme.style.clone();
        let variant = state.variant.clone();
        let tokens = theme.tokens.clone();
        let o = orientation.clone();
        let recipe = self.bindings.cell(
            [
                style.dependency(),
                variant.dependency(),
                tokens.dependency(),
                o.dependency(),
            ],
            move || {
                tabs_list_variants(
                    style.get_val(),
                    variant.get_val(),
                    o.get_val(),
                    tokens.get_val().radius,
                )
            },
        );
        let r = recipe.clone();
        self.root
            .width(gfx_ui::lib::taffy::Dimension::fit_content())
            .height(&self.bindings.cell([r.dependency()], move || {
                r.get_val().height.map_or_else(
                    gfx_ui::lib::taffy::Dimension::auto,
                    gfx_ui::lib::taffy::Dimension::length,
                )
            }))
            .align_items(align_center())
            .justify_content(justify_center())
            .semantic_role(SemanticRole::TabList)
            .accessible_name(name.unwrap_or(""));
        let o = orientation.clone();
        self.root
            .flex_direction(&self.bindings.cell([o.dependency()], move || {
                if o.get_val() == TabsOrientation::Vertical {
                    flex_column()
                } else {
                    flex_row()
                }
            }));
        // List padding belongs to the source recipe, not to individual triggers. Omitting
        // it removes both outer insets and changes fit-content width in either orientation.
        let r = recipe.clone();
        self.root
            .pad(&self.bindings.cell([r.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(r.get_val().padding)
            }));
        let r = recipe.clone();
        self.root
            .gap(&self.bindings.cell([r.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(r.get_val().gap)
            }));
        let root_handle = self.root.semantics_handle();
        self.bindings.watch(&orientation, move |o| {
            root_handle.set_orientation(if o == TabsOrientation::Vertical {
                SemanticOrientation::Vertical
            } else {
                SemanticOrientation::Horizontal
            })
        });
        let palette = theme.tokens.clone();
        let variant = state.variant.clone();
        self.root.surface_mut().color(self.bindings.value(
            [palette.dependency(), variant.dependency()],
            move || {
                gfx_ui::Brush::Solid(if variant.get_val() == TabsVariant::Default {
                    palette.get_val().muted
                } else {
                    gfx_ui::Color::TRANSPARENT
                })
            },
        ));
        let r = recipe.clone();
        self.root
            .surface_mut()
            .border_radius(&self.bindings.cell([r.dependency()], move || {
                BorderRadius::all(r.get_val().radius)
            }));
        let tokens = theme.tokens.clone();
        ctx.provide_default_text_style(
            self.id(),
            self.bindings
                .value([tokens.dependency()], move || TextStyle {
                    color: Some(gfx_ui::Brush::Solid(tokens.get_val().muted_foreground)),
                    ..Default::default()
                }),
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
