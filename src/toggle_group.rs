//! Native retained ToggleGroup with roving focus and shared, transactional selection.
mod children;
mod member;
mod model;
mod state;
pub use crate::separator::Orientation;
pub use crate::toggle::Toggle as ToggleGroupItem;
use crate::{
    bindings::Bindings,
    layout_direction::{LayoutDirection, LayoutDirectionReading, use_layout_direction},
    style::Style,
    theme::{Theme, alpha},
    toggle::{ToggleSize, ToggleVariant},
};
pub use children::{ToggleGroupHandle, ToggleGroupItemValue};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::{BorderRadius, RectShadow},
    semantics::SemanticRole,
};
pub(crate) use member::Member;
use model::Model;
pub use state::{ToggleGroupEvents, ToggleGroupState};

#[derive(Clone, Copy)]
pub struct ToggleGroupProps<'a> {
    pub accessible_name: Option<&'a str>,
    pub variant: Option<ToggleVariant>,
    pub size: Option<ToggleSize>,
    /// Official spacing units (one unit is 4px); zero joins borders and preserves only outer caps.
    pub spacing: f32,
}
impl Default for ToggleGroupProps<'_> {
    fn default() -> Self {
        Self {
            accessible_name: None,
            variant: None,
            size: None,
            spacing: 2.0,
        }
    }
}
#[component(hierarchy:root {content},initialize:initialize,prepare:prepare,after_prepare:initialize_highlight)]
pub struct ToggleGroup {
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
    direction: Option<crate::direction::DirectionReading>,
    #[default(None)]
    layout_direction: Option<LayoutDirectionReading>,
}
impl ToggleGroup {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.direction = Some(crate::direction::use_direction(ctx, self.root.as_ref())?);
        self.layout_direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        self.lifetime.attach(ctx, self.id())?;
        self.content.foreground_child(self.model.foreground());
        let model = self.model.clone();
        let watch = self
            .content
            .child_order_snapshot()
            .watch(move |ids| model.commit(ids));
        self.lifetime.on_retire(move || drop(watch));
        let model = self.model.clone();
        ctx.on_unmount(self.id(), move |_| {
            model.retire();
            Ok(())
        })?;
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)?;
        self.layout_direction.as_ref().unwrap().prepare(ctx)
    }
    fn initialize_highlight(&mut self, _: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.model.initialize_highlight();
        Ok(())
    }

    pub fn handle(&self) -> ToggleGroupHandle {
        ToggleGroupHandle {
            host: self.content.handle(),
            model: self.model.clone(),
        }
    }
    pub fn configure(
        &mut self,
        theme: &Theme,
        state: &ToggleGroupState,
        props: ToggleGroupProps<'_>,
        events: ToggleGroupEvents,
    ) -> gfx_ui::errors::Result<()> {
        if !props.spacing.is_finite() || props.spacing < 0.0 || !(props.spacing * 4.0).is_finite() {
            return Err(
                anyhow::anyhow!("toggle group spacing must be finite and nonnegative").into(),
            );
        }
        self.bindings.clear();
        let mut resolved = state.clone();
        resolved
            .direction
            .get_or_insert_with(|| self.direction.as_ref().unwrap().source());
        let state = &resolved;
        self.model.configure(state, props, events);
        self.root
            .color(Color::TRANSPARENT)
            .width(gfx_ui::lib::taffy::Dimension::fit_content())
            .semantic_role(SemanticRole::Group)
            .accessible_name(props.accessible_name.unwrap_or(""));
        self.content
            .flex_grow(1.0)
            .min_width(px(0.0))
            .gap(px(props.spacing * 4.0));
        // The Base DirectionProvider controls keys; CSS dir drives the visual flex axes.
        let inherited = self.layout_direction.as_ref().unwrap().source();
        let fallback = state.layout_direction.clone();
        let flow = self
            .bindings
            .cell([inherited.dependency(), fallback.dependency()], move || {
                inherited
                    .get_val()
                    .unwrap_or_else(|| match fallback.get_val() {
                        crate::direction::Direction::Ltr => LayoutDirection::Ltr,
                        crate::direction::Direction::Rtl => LayoutDirection::Rtl,
                    })
            });
        let published = self.model.layout_direction().clone();
        self.bindings.watch(flow.as_state(), move |direction| {
            published.set_if_changed(direction);
        });
        self.root.layout_direction(self.model.layout_direction());
        let orientation = state.orientation.clone();
        self.content
            .layout_direction(self.model.layout_direction())
            .flex_direction(&self.bindings.cell([orientation.dependency()], move || {
                if orientation.get_val() == Orientation::Vertical {
                    flex_column()
                } else {
                    flex_row()
                }
            }));
        let orientation = state.orientation.clone();
        self.content
            .align_items(&self.bindings.cell([orientation.dependency()], move || {
                if orientation.get_val() == Orientation::Vertical {
                    align_stretch()
                } else {
                    align_center()
                }
            }));
        let model = self.model.clone();
        self.bindings
            .watch(&state.orientation, move |_| model.refresh());
        let t = theme.tokens.clone();
        let style = theme.style.clone();
        let small = props.size == Some(ToggleSize::Sm);
        let radius = self
            .bindings
            .cell([t.dependency(), style.dependency()], move || {
                let radius = t.get_val().radius;
                radius
                    * if style.get_val() == Style::Vega || small {
                        0.8
                    } else {
                        1.0
                    }
            });
        let rc = radius.clone();
        self.root.border_radius(
            &self
                .bindings
                .cell([rc.dependency()], move || BorderRadius::all(rc.get_val())),
        );
        let style = theme.style.clone();
        let shadow = props.spacing == 0.0 && props.variant == Some(ToggleVariant::Outline);
        // CSS shadow-xs knocks out the border box; transparent Toggle interiors must stay clear.
        self.root.shadow(
            RectShadow::new(0.0, 1.0, 1.0).outer(),
            self.bindings.value([style.dependency()], move || {
                Brush::Solid(if shadow && style.get_val() == Style::Vega {
                    alpha(Color::BLACK, 0.05)
                } else {
                    Color::TRANSPARENT
                })
            }),
        );
        let model = self.model.clone();
        self.bindings
            .watch(&state.disabled, move |_| model.refresh());
        let active = std::rc::Rc::new(std::cell::Cell::new(true));
        let live = active.clone();
        let model = self.model.clone();
        let watch = state.value.watch(move || {
            if active.get() {
                model.refresh()
            }
        });
        self.bindings.on_retire(move || {
            live.set(false);
            drop(watch)
        });
        self.model.refresh();
        Ok(())
    }
}
