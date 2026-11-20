//! Native ButtonGroup: ordinary tab order with connected direct data-slot children.
mod children;
mod member;
mod parts;
mod recipe;
mod text;
pub use crate::separator::Orientation;
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider, Reading},
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    theme::Theme,
};
pub use children::ButtonGroupHandle;
use children::Model;
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    var::{State, StateCell},
};
pub(crate) use member::ring_radius;
pub use member::{ButtonGroupGeometry, ButtonGroupItem, ButtonGroupItemKind, ButtonGroupMember};
pub use parts::{ButtonGroupSeparator, ButtonGroupSeparatorProps, ButtonGroupSeparatorRender};
pub use recipe::{ButtonGroupRecipe, button_group_variants};
pub use text::{
    ButtonGroupText, ButtonGroupTextProps, ButtonGroupTextRender, ButtonGroupTextRenderProps,
    ButtonGroupTextSurface,
};
#[derive(Clone, Default)]
pub struct ButtonGroupState {
    pub orientation: StateCell<Orientation>,
}
#[derive(Clone, Copy, Default)]
pub struct ButtonGroupProps<'a> {
    pub accessible_name: Option<&'a str>,
}
#[component(hierarchy:root {content},initialize:initialize,prepare:prepare)]
pub struct ButtonGroup {
    #[child]
    pub root: Rect,
    #[child]
    content: DynChildren,
    #[default(Model::default())]
    model: Model,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(Bindings::default())]
    lifetime: Bindings,
    #[default(None)]
    group: Option<ButtonGroupItem>,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
    #[default(State::new(group_attributes(Orientation::Horizontal)))]
    attributes: State<Attributes>,
    #[default(None)]
    data: Option<Reading>,
    #[default(None)]
    _provider: Option<Provider>,
}
impl ButtonGroup {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.lifetime.attach(ctx, self.id())?;
        self.direction = Some(use_layout_direction(ctx, self.content.as_ref())?);
        self.content.foreground_child(self.model.foreground());
        let provider = Provider::new(ctx, self.root.as_ref())?;
        provider.bind(ctx, &self.attributes)?;
        self._provider = Some(provider);
        let data = Reading::new(
            ctx,
            std::rc::Rc::downgrade(&self.root.get_base().get_redraw_signal()),
        );
        self.data = Some(data.clone());
        let model = self.model.clone();
        let seen = std::cell::Cell::new((data.slot_revision(), ctx.tree.structure_generation()));
        // Resolve after authored and queued parts have published this frame's effective selectors.
        ctx.on_layout_inputs_prepared(self.id(), move |ctx| {
            let revision = (data.slot_revision(), ctx.tree.structure_generation());
            if seen.replace(revision) == revision {
                return Ok(false);
            }
            Ok(model.reconcile_slots(ctx, &data))
        })?;
        let order = self.content.child_order_snapshot();
        let model = self.model.clone();
        let watch = order.watch(move |ids| model.commit(ids));
        self.lifetime.on_retire(move || drop(watch));
        let model = self.model.clone();
        ctx.on_unmount(self.id(), move |_| {
            model.retire();
            Ok(())
        })?;
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)
    }
    /// Queue typed native children; configure them in their setup closure. The parent installs
    /// membership first and commits joining before layout. Mutations never remount survivors.
    pub fn handle(&self) -> ButtonGroupHandle {
        ButtonGroupHandle {
            host: self.content.handle(),
            model: self.model.clone(),
            data: self.data.as_ref().unwrap().clone(),
        }
    }
    pub fn configure(
        &mut self,
        theme: &Theme,
        state: &ButtonGroupState,
        props: ButtonGroupProps<'_>,
    ) {
        self.bindings.clear();
        self.root
            .color(Color::TRANSPARENT)
            .width(gfx_ui::lib::taffy::Dimension::fit_content())
            .flex_direction(flex_row())
            .semantic_role(SemanticRole::Group)
            .accessible_name(props.accessible_name.unwrap_or(""));
        self.content
            .flex_grow(1.0)
            .min_width(px(0.0))
            .align_items(align_stretch());
        let orientation = state.orientation.clone();
        let tokens = theme.tokens.clone();
        let style = theme.style.clone();
        let recipe = self.bindings.cell(
            [
                orientation.dependency(),
                tokens.dependency(),
                style.dependency(),
            ],
            move || button_group_variants(orientation.get_val(), style.get_val(), tokens.get_val()),
        );
        let layout = recipe.clone();
        self.content
            .flex_direction(&self.bindings.cell([recipe.dependency()], move || {
                layout.get_val().flex_direction()
            }));
        // CSS direction controls the flex row. Joining uses physical edges in source order.
        let flow = self.direction.as_ref().unwrap().source();
        self.content
            .layout_direction(&self.bindings.cell([flow.dependency()], move || {
                flow.get_val().unwrap_or_default()
            }));
        let gap = self.model.gap();
        self.content
            .gap(&self.bindings.cell([gap.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(gap.get_val())
            }));
        let model = self.model.clone();
        let attributes = self.attributes.clone();
        self.bindings.watch(recipe.as_state(), move |recipe| {
            attributes.set_if_changed(group_attributes(recipe.orientation));
            model.set_recipe(recipe);
        });
        if let Some(group) = &self.group {
            let base = self
                .bindings
                .cell([], || gfx_ui::props::BorderRadius::all(0.0));
            self.root
                .border_radius(&group.radius(&self.bindings, &base, false));
        }
    }
}
impl ButtonGroupMember for ButtonGroup {
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        self.group = Some(item);
    }
    fn button_group_kind() -> ButtonGroupItemKind {
        ButtonGroupItemKind::NestedGroup
    }
}

fn group_attributes(orientation: Orientation) -> Attributes {
    Attributes::default().with("slot", "button-group").with(
        "orientation",
        match orientation {
            Orientation::Horizontal => "horizontal",
            Orientation::Vertical => "vertical",
        },
    )
}

impl<W: ButtonGroupMember + StyleExt> ButtonGroupMember for crate::data::DataAttributes<W> {
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        self.root.set_button_group_item(item);
    }

    fn button_group_kind() -> ButtonGroupItemKind {
        W::button_group_kind()
    }

    fn manages_group_focus() -> bool {
        W::manages_group_focus()
    }
}
