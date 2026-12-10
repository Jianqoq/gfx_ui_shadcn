//! The default source renders an ARIA-disabled span, not a disabled native button.
use super::{RadioGroupContext, RadioGroupItemState, member::Member};
use crate::{
    bindings::Bindings,
    checkable,
    label::LabelLink,
    style::{ControlColors, Interaction},
    theme::Theme,
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::Rect,
    input::{ElementState, Key, ModifiersState, MouseButton, NamedKey},
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::{AssociatedLabelPolicy, SemanticRole},
    var::StateCell,
};

#[derive(Clone)]
pub struct RadioGroupItemProps<'a, T: Clone + PartialEq + 'static = String> {
    pub value: T,
    pub group: Option<&'a RadioGroupContext<T>>,
    pub accessible_name: Option<&'a str>,
    pub field_label_focus: Option<&'a StateCell<bool>>,
    /// Equivalent to Base Radio's explicit nativeButton composition; the default is a span.
    pub native_button: bool,
}
impl<T: Clone + PartialEq + 'static> RadioGroupItemProps<'_, T> {
    pub fn new(value: T) -> Self {
        Self {
            value,
            group: None,
            accessible_name: None,
            field_label_focus: None,
            native_button: false,
        }
    }
}
#[component(hierarchy:root {surface {dot} ring hit},initialize:initialize,prepare:prepare)]
pub struct RadioGroupItem<T: Clone + PartialEq + 'static = String> {
    #[child]
    pub root: Rect,
    #[child]
    #[opacity]
    surface: Rect,
    #[child]
    dot: Rect,
    #[child]
    #[overlay]
    ring: Rect,
    #[child]
    hit: Rect,
    #[default(Member::default())]
    member: Member<T>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(StateCell::new(false))]
    focus_visible: StateCell<bool>,
}
impl<T: Clone + PartialEq + 'static> RadioGroupItem<T> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.ring
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        self.bindings.attach(ctx, self.id())?;
        self.member.mount(self.root.as_ref(), ctx)
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.member.prepare(ctx)
    }
    /// Retained native input availability and root selection, analogous to Base's input ref.
    pub fn context(&self) -> super::RadioGroupItemContext<T> {
        self.member.context()
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &RadioGroupItemState,
        props: RadioGroupItemProps<'_, T>,
    ) -> gfx_ui::errors::Result<()> {
        // Validate this item even without a group, before retiring events or copied sources.
        self.member.validate(ctx)?;
        let model = props.group.map(RadioGroupContext::model).transpose()?;
        if let Some(model) = &model {
            model.validate(ctx)?;
        }
        self.drop_events(ctx)?;
        self.bindings.clear();
        self.root
            .color(Color::TRANSPARENT)
            .default_width(px(16.0))
            .height(px(16.0))
            .flex_shrink(0.0)
            .border_radius(BorderRadius::all(8.0))
            .semantic_role(SemanticRole::RadioButton)
            .accessible_name(props.accessible_name.unwrap_or(""))
            .activation_keys(gfx_ui::interaction::ActivationKeys::Space);
        self.surface
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(pct(100.0))
            .height(pct(100.0))
            .border_widths(BorderWidths::all(1.0))
            .border_radius(BorderRadius::all(8.0))
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center());
        // Center within the bordered surface: an absolute 4px inset adds the border a second time.
        self.dot
            .width(px(8.0))
            .height(px(8.0))
            .border_radius(BorderRadius::all(4.0));
        self.member.configure(
            model,
            props.value,
            state,
            props.native_button,
            &self.root,
            &self.hit,
        );
        for flag in [
            &state.disabled,
            &state.read_only,
            &state.required,
            &state.invalid,
        ] {
            let item = self.member.clone();
            self.bindings.watch(flag, move |_| item.refresh());
        }
        let item = self.member.clone();
        self.bindings
            .watch(&self.member.inherited_disabled(), move |_| item.refresh());
        let flags = self.member.0.flags.clone();
        let native = props.native_button;
        let flag = |pick: fn(super::model::Flags) -> bool| {
            let flags = flags.clone();
            self.bindings
                .cell([flags.dependency()], move || pick(flags.get_val()))
        };
        let input_disabled = flag(|f| f.input_disabled);
        self.member
            .publish_disabled(&self.bindings, input_disabled.as_state());
        // A caption invokes the generated input, whose disabled FieldSet ancestry can
        // differ from the visible span's pointer and keyboard routes.
        LabelLink::use_generated_reference(
            ctx,
            self.root.as_mut(),
            !native,
            input_disabled.as_state().clone(),
        )?;
        self.root
            .semantics_handle()
            .set_associated_label_policy(if native {
                AssociatedLabelPolicy::NativeFallback
            } else {
                AssociatedLabelPolicy::GeneratedReference
            });
        let disabled = {
            let flags = flags.clone();
            self.bindings.cell([flags.dependency()], move || {
                let flags = flags.get_val();
                flags.disabled || (native && flags.input_disabled)
            })
        };
        self.root
            .semantic_checked(&self.member.0.checked)
            .semantic_disabled(&disabled)
            .semantic_read_only(&flag(|f| f.read_only))
            .semantic_required(&flag(|f| f.required))
            .semantic_invalid(&flag(|f| f.invalid));
        let tokens = theme.tokens.clone();
        let checked = self.member.0.checked.clone();
        let focus = self.focus_visible.clone();
        let parent = props.field_label_focus.cloned().unwrap_or_default();
        let native = props.native_button;
        let palette = self.bindings.cell(
            [
                tokens.dependency(),
                checked.dependency(),
                flags.dependency(),
                focus.dependency(),
                parent.dependency(),
            ],
            move || {
                let f = flags.get_val();
                checkable::colors(
                    tokens.get_val(),
                    Interaction {
                        focused: focus.get_val(),
                        disabled: native && f.input_disabled,
                        ..Default::default()
                    },
                    checked.get_val(),
                    checked.get_val(),
                    f.invalid,
                    parent.get_val(),
                )
            },
        );
        let paint = |pick: fn(ControlColors) -> Color| {
            let p = palette.clone();
            self.bindings
                .value([p.dependency()], move || Brush::Solid(pick(p.get_val())))
        };
        self.surface
            .color(paint(|p| p.background))
            .border_color(paint(|p| p.border));
        self.dot
            .color(paint(|p| p.foreground))
            .visible(&self.member.0.checked);
        let flags = self.member.0.flags.clone();
        self.surface
            .opacity(&self.bindings.cell([flags.dependency()], move || {
                if native && flags.get_val().input_disabled {
                    0.5
                } else {
                    1.0
                }
            }));
        self.ring
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset_left(px(-3.0))
            .inset_top(px(-3.0))
            .inset_right(px(-3.0))
            .inset_bottom(px(-3.0))
            .border_radius(BorderRadius::all(11.0))
            .border_widths(BorderWidths::all(3.0))
            .border_color(paint(|p| p.ring));
        // The absolute ::after containing block excludes the 1px border: 14+24 by 14+16.
        // Keep the 16px semantic bounds while matching that actual overflow target.
        self.hit
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset_left(px(-11.0))
            .inset_top(px(-7.0))
            .width(px(38.0))
            .height(px(30.0));
        self.hit.semantics_handle().set_excluded(true);
        self.install_events(ctx);
        self.member.refresh();
        Ok(())
    }
    fn install_events(&mut self, ctx: &mut BuildContext) {
        let item = self.member.clone();
        let generation = item.generation();
        self.root.on_activated(ctx, move |e| {
            if item.generation() == generation
                && let Some(model) = item.model()
            {
                model.request(&item, generation, e)?;
            }
            Ok(())
        });
        let item = self.member.clone();
        let focus = self.focus_visible.clone();
        self.root.on_focused(ctx, move |e| {
            focus.set_if_changed(e.event.focus_visible);
            if let Some(model) = item.model() {
                model.focus(item.id());
                if model.select_on_focus(&item) {
                    e.request_activation(item.id());
                }
            }
            Ok(())
        });
        let focus = self.focus_visible.clone();
        self.root.on_blurred(ctx, move |_| {
            focus.set_if_changed(false);
            Ok(())
        });
        let item = self.member.clone();
        self.root.on_keyboard_input(ctx, move |e, modifiers| {
            if e.event.state == ElementState::Pressed
                && let Key::Named(
                    key @ (NamedKey::ArrowLeft
                    | NamedKey::ArrowRight
                    | NamedKey::ArrowUp
                    | NamedKey::ArrowDown),
                ) = e.event.logical_key
                && let Some(model) = item.model()
            {
                model.mark_touched();
                // Base's composite ignores Shift when checking for shortcut modifiers.
                if !modifiers.intersects(
                    ModifiersState::CONTROL | ModifiersState::ALT | ModifiersState::SUPER,
                ) && let Some(id) = model.target(item.id(), key)
                {
                    e.request_focus(id);
                }
            }
            Ok(())
        });
        let item = self.member.clone();
        self.hit.on_mouse_down(ctx, MouseButton::Left, move |e| {
            if !item.disabled_for_activation() {
                e.request_focus_with_visibility(item.id(), false);
            }
            Ok(())
        });
        let item = self.member.clone();
        self.hit.on_activated_preserving_focus(ctx, move |e| {
            let f = item.flags();
            if !item.disabled_for_activation() && !f.read_only {
                e.request_activation(item.id());
            }
            Ok(())
        });
    }
}

// Core unmount callbacks may run after the owning widget is dropped. Retained input
// references must retire immediately and release typed values at the widget boundary.
impl<T: Clone + PartialEq + 'static> Drop for RadioGroupItem<T> {
    fn drop(&mut self) {
        self.bindings.clear();
        self.member.retire();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::testing::{semantic_snapshot, with_build_context};
    #[test]
    fn circle_dot_and_pseudo_target_use_the_border_box_without_a_one_pixel_bias() {
        with_build_context(|ctx| {
            let mut item = RadioGroupItem::<String>::build(ctx).unwrap();
            item.configure(
                ctx,
                &Theme::default(),
                &RadioGroupItemState::default(),
                RadioGroupItemProps::new(String::new()),
            )
            .unwrap();
            semantic_snapshot(item.as_mut(), ctx, (100.0, 100.0)).unwrap();
            assert_eq!(item.dot.get_taffy_pos(), (4.0, 4.0));
            assert_eq!(item.dot.get_size(), (8.0, 8.0));
            assert_eq!(item.hit.get_taffy_pos(), (-11.0, -7.0));
            assert_eq!(item.hit.get_size(), (38.0, 30.0));
        });
    }
}
