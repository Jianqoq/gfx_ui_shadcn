//! Chip removal is a focus-preserving native button, with soft Root disability.
use super::context::{ComboboxChipsContext, Entry};
use crate::{
    bindings::Bindings,
    data::{Attributes, Presence, Provider},
    interaction::Control,
    style::{Size, Variant, button_colors},
    theme::Theme,
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{Rect, Svg},
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::SemanticRole,
    var::{State, StateCell},
};
use std::rc::Rc;
#[component(hierarchy:root {icon ring},initialize:initialize,prepare:prepare)]
pub struct RemoveButton {
    #[child]
    #[opacity]
    pub root: Rect,
    #[child]
    pub icon: Svg,
    #[child]
    #[overlay]
    ring: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(Control::default())]
    control: Control,
    #[default(None)]
    inherited: Option<crate::fieldset::Reading>,
    #[default(None)]
    data: Option<Provider>,
    #[default(None)]
    _presence: Option<Presence>,
    #[default(StateCell::new(false))]
    present: StateCell<bool>,
}
impl RemoveButton {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.inherited = Some(crate::fieldset::Reading::new(ctx, self.root.as_ref())?);
        self.data = Some(Provider::button(ctx, self.root.as_ref())?);
        self._presence = Some(Presence::new(ctx, self.root.as_ref(), &self.present)?);
        self.bindings.attach(ctx, self.id())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.inherited.as_ref().unwrap().prepare(ctx)
    }
    pub(super) fn disabled(&self) -> StateCell<bool> {
        self.inherited.as_ref().unwrap().source()
    }
    pub(super) fn configure<T: Clone + PartialEq + 'static>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &ComboboxChipsContext<T>,
        entry: &Rc<Entry>,
        present: bool,
    ) -> gfx_ui::errors::Result<()> {
        self.inherited.as_ref().unwrap().validate(ctx)?;
        let model = context.root()?.model()?;
        model.validate_part(ctx, self.root.as_ref())?;
        let state = model.config()?.state;
        self.drop_events(ctx)?;
        self.bindings.clear();
        self.data.as_ref().unwrap().bind(
            ctx,
            &State::new(Attributes::default().with("slot", "combobox-chip-remove")),
        )?;
        let disabled = self.disabled();
        self.control
            .install(self.root.as_mut(), ctx, &self.bindings, &disabled);
        let soft = state.disabled.clone();
        let read = state.read_only.clone();
        let retired = model.0.view.disabled.clone();
        let hard = disabled.clone();
        let unavailable = self.bindings.cell(
            [
                soft.dependency(),
                read.dependency(),
                retired.dependency(),
                hard.dependency(),
            ],
            move || soft.get_val() || read.get_val() || retired.get_val() || hard.get_val(),
        );
        self.root
            .semantic_role(SemanticRole::Button)
            .semantic_disabled(&unavailable);
        self.root.cursor_icon(gfx_ui::input::CursorIcon::Default);
        self.root
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center())
            .width(px(24.))
            .height(px(24.))
            .flex_shrink(0.)
            .margin_left(px(-4.));
        self.root.interaction_handle().set_tab_stop(false);
        let t = theme.tokens.clone();
        let style = theme.style.clone();
        let radius = self
            .bindings
            .cell([t.dependency(), style.dependency()], move || {
                BorderRadius::all(
                    style
                        .get_val()
                        .button(Size::IconXs, t.get_val().radius)
                        .radius,
                )
            });
        self.root
            .border_radius(&radius)
            .border_widths(BorderWidths::all(1.));
        let t = theme.tokens.clone();
        let interaction = self.control.state.clone();
        let colors = self
            .bindings
            .cell([t.dependency(), interaction.dependency()], move || {
                button_colors(
                    t.get_val(),
                    Variant::Ghost,
                    interaction.get_val(),
                    false,
                    false,
                )
            });
        let paint = |pick: fn(crate::style::ControlColors) -> Color| {
            let colors = colors.clone();
            self.bindings.value([colors.dependency()], move || {
                Brush::Solid(pick(colors.get_val()))
            })
        };
        self.root
            .color(paint(|p| p.background))
            .border_color(paint(|p| p.border));
        let interaction = self.control.state.clone();
        self.root
            .opacity(&self.bindings.cell([interaction.dependency()], move || {
                if interaction.get_val().disabled {
                    0.5
                } else if interaction.get_val().hovered {
                    1.
                } else {
                    0.5
                }
            }));
        self.icon.data(super::super::input::CLOSE)?;
        let colors = colors.clone();
        self.icon.current_color(
            &self
                .bindings
                .cell([colors.dependency()], move || colors.get_val().foreground),
        );
        self.icon
            .width(px(12.))
            .height(px(12.))
            .flex_shrink(0.)
            .exclude_from_semantics();
        self.icon
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        self.ring
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset_left(px(-3.))
            .inset_top(px(-3.))
            .inset_right(px(-3.))
            .inset_bottom(px(-3.))
            .border_widths(BorderWidths::all(3.))
            .border_radius(&self.bindings.cell([radius.dependency()], {
                let radius = radius.clone();
                move || crate::button_group::ring_radius(radius.get_val())
            }))
            .border_color(paint(|p| p.ring))
            .exclude_from_semantics();
        self.ring
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        let context = context.clone();
        let entry = entry.clone();
        self.root.on_activated_preserving_focus(ctx, move |event| {
            if !entry.alive.get() {
                return Ok(());
            }
            let inner = context.inner()?;
            let model = inner.root()?.model()?;
            if !model.config()?.state.available() {
                return Ok(());
            }
            let index = inner.order.borrow().iter().position(|id| *id == entry.id);
            if let Some(index) = index {
                let generation = model.generation();
                let container_generation = inner.generation();
                model.remove_at(
                    index,
                    crate::combobox::ComboboxChangeReason::ChipRemove,
                    Some(event.event.source),
                )?;
                if model.valid(generation)
                    && inner.is_current(container_generation)
                    && entry.alive.get()
                    && let Some(input) = model.0.input.get()
                {
                    event.request_focus(input);
                }
            }
            Ok(())
        });
        // A real disabled fieldset disables a native button. Root disabled/read-only only
        // publishes ARIA disability (Base's focusableWhenDisabled), preserving its CSS opacity.
        self.root.interaction_handle().set_focus_target(true);
        // showRemove=false removes the source element. Retain its native owner but
        // suppress its source identity so CSS-like visibility stays independent.
        self.present.set_if_changed(present);
        self.display(if present {
            flex()
        } else {
            gfx_ui::lib::taffy::Display::None
        });
        self.root.semantics_handle().set_excluded(!present);
        Ok(())
    }
}
