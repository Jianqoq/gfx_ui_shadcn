//! The default source renders an ARIA-disabled span, not a disabled native button.
use super::{RadioGroupContext, RadioGroupItemState, member::Member, source::ItemSource};
use crate::{
    bindings::Bindings,
    checkable::{self, HitArea},
    label::LabelLink,
    style::{ControlColors, Interaction},
    theme::Theme,
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::Rect,
    input::{CursorIcon, ElementState, Key, ModifiersState, MouseButton, NamedKey},
    layout::StyleExt,
    lib::taffy::Position,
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
#[component(hierarchy:root {surface {indicator {dot}} ring hit},initialize:initialize,prepare:prepare)]
pub struct RadioGroupItem<T: Clone + PartialEq + 'static = String> {
    #[child]
    pub root: Rect,
    #[child]
    #[opacity]
    surface: Rect,
    /// The source indicator wrapper. Its inner dot centers on the owning radio.
    #[child]
    pub indicator: Rect,
    #[child]
    dot: Rect,
    #[child]
    #[overlay]
    ring: Rect,
    #[child]
    // The four padding-edge insets must track the live size. A fixed box also
    // included the right and bottom edges because it used ordinary shape hits.
    hit: HitArea,
    #[default(Member::default())]
    member: Member<T>,
    #[default(None)]
    source: Option<ItemSource>,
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
        self.member.mount(self.root.as_ref(), ctx)?;
        self.indicator
            .position(Position::Static)
            .display(flex())
            .width(px(16.0))
            .height(px(16.0))
            .flex_shrink(1.0)
            .visible(&self.member.0.checked)
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        // The installed icon positions against the bordered radio, even when the
        // in-flow indicator shrinks or has a different size from the radio.
        self.dot
            .position(absolute())
            .inset_left(pct(50.0))
            .inset_top(pct(50.0))
            .margin_left(px(-4.0))
            .margin_top(px(-4.0))
            .width(px(8.0))
            .height(px(8.0))
            .border_radius(BorderRadius::all(4.0));
        self.source = Some(ItemSource::new(
            ctx,
            self.root.as_ref(),
            self.indicator.as_ref(),
            self.surface.as_ref(),
            self.ring.as_ref(),
            self.hit.as_ref(),
            &self.member.0.checked,
        )?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.member.prepare(ctx)?;
        // The source disabled:cursor-not-allowed applies to a disabled native button.
        // An aria-disabled span and its hidden input have different pointer semantics.
        if self.member.native_disabled() {
            self.hit.cursor_icon(CursorIcon::NotAllowed);
        } else {
            self.hit.clear_cursor_icon();
        }
        Ok(())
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
        // Removing the whole disabled hit path blurred the current owner as if the
        // click landed on empty space. Keep the geometry, with input blocked by the root.
        let interaction = self.root.interaction_handle();
        interaction.set_pointer_tracking(props.native_button);
        interaction.set_hover_when_disabled(props.native_button);
        // rounded-full must follow the live size on the artwork and the focus ring.
        let round = BorderRadius::all(9999.);
        self.root
            .color(Color::TRANSPARENT)
            .default_width(px(16.0))
            .height(px(16.0))
            .flex_shrink(0.0)
            .border_radius(round)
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
            .border_radius(round)
            .flex_direction(flex_row())
            .align_items(align_start());
        self.member
            .configure(model, props.value, state, props.native_button, &self.root);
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
        self.source.as_ref().unwrap().bind(
            ctx,
            &self.bindings,
            &flags,
            &self.member.0.checked,
            native,
        )?;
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
        self.dot.color(paint(|p| p.foreground));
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
            .border_radius(round)
            .border_widths(BorderWidths::all(3.0))
            .border_color(paint(|p| p.ring));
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
    fn expanded_pointer_target_tracks_the_live_radio_border_box() {
        use gfx_ui::hit_test::result::BoxHitTestResult;

        with_build_context(|ctx| {
            let mut item = RadioGroupItem::<String>::build(ctx).unwrap();
            item.configure(
                ctx,
                &Theme::default(),
                &RadioGroupItemState::default(),
                RadioGroupItemProps::new(String::new()),
            )
            .unwrap();
            for (width, height) in [(16., 16.), (32., 32.), (12., 12.), (24., 18.), (16., 16.)] {
                item.root.width(px(width)).height(px(height));
                semantic_snapshot(item.as_mut(), ctx, (100., 100.)).unwrap();
                let target = ctx.tree.layout(item.hit.id()).unwrap();
                assert_eq!((target.location.x, target.location.y), (-11., -7.));
                assert_eq!(
                    (target.size.width, target.size.height),
                    (width + 22., height + 14.)
                );
                let bounds = item.root.get_base().world_bounds();
                let hit = |x, y| {
                    item.hit
                        .hit_test(
                            &mut BoxHitTestResult::new(),
                            (bounds.x0 as f32 + x, bounds.y0 as f32 + y),
                            None,
                        )
                        .unwrap()
                };
                assert!(hit(-11., -7.));
                assert!(hit(width + 10., height + 6.));
                assert!(!hit(-12., 0.) && !hit(0., -8.));
                assert!(!hit(width + 11., 0.) && !hit(0., height + 7.));
            }
        });
    }

    #[test]
    fn disabled_button_keeps_pointer_geometry_while_the_root_blocks_input() {
        with_build_context(|ctx| {
            let mut item = RadioGroupItem::<String>::build(ctx).unwrap();
            let state = RadioGroupItemState::default();
            for native_button in [false, true, false] {
                item.configure(
                    ctx,
                    &Theme::default(),
                    &state,
                    RadioGroupItemProps {
                        native_button,
                        ..RadioGroupItemProps::new("option".to_owned())
                    },
                )
                .unwrap();
                for disabled in [true, false, true] {
                    state.disabled.set(disabled);
                    semantic_snapshot(item.as_mut(), ctx, (100., 100.)).unwrap();
                    assert_eq!(
                        item.interaction_handle().is_enabled(),
                        !(native_button && disabled)
                    );
                    assert_eq!(
                        item.hit.get_base().get_cursor(),
                        (native_button && disabled).then_some(CursorIcon::NotAllowed)
                    );
                }
            }
        });
    }

    #[test]
    fn radio_source_parts_follow_live_selection_and_flatten_native_hosts() {
        use crate::{
            data::{Attributes, DataAttributes, Reading},
            radio_group::{RadioGroup, RadioGroupEvents, RadioGroupProps, RadioGroupState},
        };
        use gfx_ui::{testing::settled_semantic_snapshot, var::State};
        use std::rc::Rc;

        with_build_context(|ctx| {
            let theme = Theme::default();
            let state = RadioGroupState::new(Some("b"));
            let mut group = DataAttributes::<RadioGroup<&'static str>>::build(ctx).unwrap();
            let authored = State::new(Attributes::default());
            group.configure(ctx, &authored).unwrap();
            group
                .root
                .configure(
                    ctx,
                    &theme,
                    &state,
                    RadioGroupProps::default(),
                    RadioGroupEvents::default(),
                )
                .unwrap();
            let context = group.root.context();
            for value in ["a", "b"] {
                let context = context.clone();
                let theme = theme.clone();
                group
                    .root
                    .handle()
                    .push_with::<RadioGroupItem<&'static str>, _>(move |item, ctx| {
                        item.configure(
                            ctx,
                            &theme,
                            &RadioGroupItemState::default(),
                            RadioGroupItemProps {
                                group: Some(&context),
                                ..RadioGroupItemProps::new(value)
                            },
                        )
                    })
                    .unwrap();
            }
            settled_semantic_snapshot(group.as_mut(), ctx, (240., 100.)).unwrap();

            let reading = Reading::new(ctx, Rc::downgrade(&group.get_base().get_redraw_signal()));
            let source_children = |parent| {
                let mut children = Vec::new();
                reading
                    .visit_source_children(ctx, parent, |id| children.push(id))
                    .unwrap();
                children
            };
            assert!(reading.matches(ctx, group.id(), "slot", "radio-group"));
            let [a, b] = source_children(group.id())[..] else {
                panic!("expected only two authored source items");
            };
            assert!(reading.matches(ctx, a, "slot", "radio-group-item"));
            assert!(reading.matches(ctx, b, "slot", "radio-group-item"));
            assert!(source_children(a).is_empty());
            let [old_indicator] = source_children(b)[..] else {
                panic!("expected the selected indicator as the item's only source child");
            };

            state.value.set(Some("a"));
            assert!(source_children(b).is_empty());
            assert!(!reading.is_mounted(ctx, old_indicator));
            assert!(reading.matches(ctx, b, "unchecked", ""));
            assert!(!reading.contains(ctx, b, "checked"));
            let [indicator] = source_children(a)[..] else {
                panic!("expected one indicator after transferring selection");
            };
            assert_eq!(reading.source_parent(ctx, indicator).unwrap(), Some(a));
            assert!(reading.matches(ctx, a, "checked", ""));
            assert!(reading.matches(ctx, a, "composite-item-active", ""));
            assert!(reading.matches(ctx, indicator, "slot", "radio-group-indicator"));
            assert!(reading.matches(ctx, indicator, "checked", ""));
            assert!(!reading.contains(ctx, indicator, "composite-item-active"));

            state.disabled.set(true);
            state.read_only.set(true);
            state.required.set(true);
            state.invalid.set(true);
            for id in [group.id(), a, indicator] {
                for key in ["disabled", "readonly", "required"] {
                    assert!(reading.matches(ctx, id, key, ""), "missing {key}");
                }
                assert!(!reading.contains(ctx, id, "invalid"));
            }
            state.value.set(Some("b"));
            assert_eq!(source_children(b), [old_indicator]);
            assert!(source_children(a).is_empty());

            authored.set(Attributes::default().with("slot", "authored-group"));
            assert!(reading.matches(ctx, group.id(), "slot", "authored-group"));
            authored.set(Attributes::default());
            assert!(reading.matches(ctx, group.id(), "slot", "radio-group"));
        });
    }

    #[test]
    fn radio_source_indicator_shrinks_inside_the_border_and_the_dot_centers_in_the_item() {
        use crate::data::Reading;
        use std::rc::Rc;

        with_build_context(|ctx| {
            let mut item = RadioGroupItem::<String>::build(ctx).unwrap();
            item.configure(
                ctx,
                &Theme::default(),
                &RadioGroupItemState::default(),
                RadioGroupItemProps::new(String::new()),
            )
            .unwrap();
            let reading = Reading::new(ctx, Rc::downgrade(&item.get_base().get_redraw_signal()));
            for (size, indicator_width, dot) in
                [((16., 16.), 14., (4., 4.)), ((24., 18.), 16., (8., 5.))]
            {
                item.root.width(px(size.0)).height(px(size.1));
                semantic_snapshot(item.as_mut(), ctx, (100., 100.)).unwrap();
                let parts = reading.matching_values(ctx, "slot", &["radio-group-indicator"]);
                let [(indicator, _)] = parts[..] else {
                    panic!("expected one mounted source indicator");
                };
                let layout = ctx.tree.layout(indicator).unwrap();
                assert_eq!((layout.location.x, layout.location.y), (1., 1.));
                assert_eq!(
                    (layout.size.width, layout.size.height),
                    (indicator_width, 16.)
                );
                assert_eq!(item.dot.get_taffy_pos(), dot);
                assert_eq!(item.dot.get_size(), (8., 8.));
            }
        });
    }
}
