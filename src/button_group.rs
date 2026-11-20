//! Native ButtonGroup: ordinary tab order with connected direct data-slot children.
mod children;
mod member;
mod parts;
pub use crate::separator::Orientation;
use crate::{
    bindings::Bindings,
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    style::Style,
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
    var::StateCell,
};
pub(crate) use member::ring_radius;
pub use member::{ButtonGroupGeometry, ButtonGroupItem, ButtonGroupItemKind, ButtonGroupMember};
pub use parts::{
    ButtonGroupSeparator, ButtonGroupSeparatorProps, ButtonGroupText, ButtonGroupTextProps,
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
}
impl ButtonGroup {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.lifetime.attach(ctx, self.id())?;
        self.direction = Some(use_layout_direction(ctx, self.content.as_ref())?);
        self.content.foreground_child(self.model.foreground());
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
        let direction = state.orientation.clone();
        self.content
            .flex_direction(&self.bindings.cell([direction.dependency()], move || {
                match direction.get_val() {
                    Orientation::Horizontal => flex_row(),
                    Orientation::Vertical => flex_column(),
                }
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
        self.bindings.watch(&state.orientation, move |orientation| {
            model.set_orientation(orientation);
        });
        let t = theme.tokens.clone();
        let s = theme.style.clone();
        let radius = self
            .bindings
            .cell([t.dependency(), s.dependency()], move || {
                t.get_val().radius * if s.get_val() == Style::Nova { 1.0 } else { 0.8 }
            });
        let model = self.model.clone();
        self.bindings.watch(radius.as_state(), move |radius| {
            model.set_radius(radius);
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
