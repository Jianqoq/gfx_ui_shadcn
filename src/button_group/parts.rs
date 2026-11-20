//! The ButtonGroup separator keeps its own native orientation and paint surface.
use super::{ButtonGroupItem, ButtonGroupMember, Orientation};
use crate::{bindings::Bindings, theme::Theme};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::Rect,
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::BorderRadius,
    semantics::{SemanticOrientation, SemanticRole},
};

#[derive(Clone, Copy, Debug)]
pub struct ButtonGroupSeparatorProps {
    pub orientation: Orientation,
}
impl Default for ButtonGroupSeparatorProps {
    fn default() -> Self {
        Self {
            orientation: Orientation::Vertical,
        }
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct ButtonGroupSeparator {
    #[child]
    pub root: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    group: Option<ButtonGroupItem>,
}
impl ButtonGroupSeparator {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    /// Default part orientation is vertical. Supply native width/height overrides after configure.
    pub fn configure(&mut self, theme: &Theme, props: ButtonGroupSeparatorProps) {
        self.bindings.clear();
        self.root
            .semantic_role(SemanticRole::Separator)
            .semantic_orientation(match props.orientation {
                Orientation::Horizontal => SemanticOrientation::Horizontal,
                Orientation::Vertical => SemanticOrientation::Vertical,
            })
            .flex_shrink(0.0)
            .align_self(Some(gfx_ui::lib::taffy::AlignSelf::STRETCH))
            .width(gfx_ui::lib::taffy::Dimension::auto())
            .height(gfx_ui::lib::taffy::Dimension::auto());
        // Official custom variants map data-horizontal/vertical to data-orientation.
        // Missing that stylesheet in the reference had incorrectly collapsed this part to zero.
        self.root.margin(px(0.0));
        match props.orientation {
            Orientation::Vertical => {
                self.root
                    .width(px(1.0))
                    .margin_top(px(1.0))
                    .margin_bottom(px(1.0));
            }
            Orientation::Horizontal => {
                self.root
                    .height(px(1.0))
                    .margin_left(px(1.0))
                    .margin_right(px(1.0));
            }
        }
        let t = theme.tokens.clone();
        self.root.color(
            self.bindings
                .value([t.dependency()], move || Brush::Solid(t.get_val().input)),
        );
        let base = self.bindings.cell([], || BorderRadius::all(0.0));
        if let Some(group) = &self.group {
            self.root
                .border_radius(&group.radius(&self.bindings, &base, false));
        } else {
            self.root.border_radius(&base);
        }
    }
}
impl ButtonGroupMember for ButtonGroupSeparator {
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        self.group = Some(item);
    }
}
