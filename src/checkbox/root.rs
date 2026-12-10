use super::{
    CheckboxFieldConfiguration, CheckboxGroupMember, CheckboxRender, CheckboxRenderProps,
    group::Projection, standalone::Slot,
};
use crate::{
    checkable::{self, CheckableEvents, CheckableState, FormName},
    data::{Attributes, FieldOpacity, Provider, SourceElement},
    field::labelable,
    form::{self, ButtonType, FormButton},
    interaction::ButtonAvailability,
    label::LabelLink,
    scoped,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    errors::Result,
    input::{CursorIcon, ElementState, Key, NamedKey},
    interaction::{ActivationKeys, PointerEvents, component_event::Activated},
    layout::StyleExt,
    prelude::*,
    scene::event_ctx::EventCtx,
    semantics::{AssociatedLabelPolicy, SemanticRole},
    text::TextColorScope,
    var::StateCell,
};

enum Composition<'a> {
    Standalone(CheckboxFieldConfiguration<'a>),
    Group(CheckboxGroupMember<'a>),
    Plain,
}

impl<W: Widget + StyleExt + 'static> CheckboxRender<W> {
    pub(super) fn initialize(&mut self, ctx: &mut BuildContext) -> Result<()> {
        self.surface
            .paint_layer(-1)
            .set_pointer_events(PointerEvents::None);
        let root = self.root.as_ref();
        root.interaction_handle()
            .set_descendant_click_activation(true);
        root.interaction_handle().set_hover_when_disabled(true);
        self.data = Some(Provider::new(ctx, root)?);
        let model = checkable::Model::new(ctx, root)?;
        let slot = Slot::new(ctx, root, model.context());
        slot.attach(ctx)?;
        self.model = Some(model);
        self.field_slot = Some(slot);
        self.field_opacity = Some(FieldOpacity::new(ctx, root));
        self.field_item = Some(scoped::Reading::new(ctx, root)?);
        self.labelable = Some(labelable::Member::attach(
            ctx,
            root,
            labelable::Role::Control,
            true,
        )?);
        self.inherited_color = Some(ctx.text_color_reader(root.id(), TextColorScope::Ancestors)?);
        self.bindings.attach(ctx, self.id())
    }

    pub(super) fn prepare(&mut self, ctx: &mut BuildContext) -> Result<()> {
        self.model.as_ref().unwrap().prepare(ctx)?;
        // Resolve the item's native input disability before sampling the Field's descendants.
        self.field_item.as_ref().unwrap().prepare(ctx)?;
        self.field_opacity.as_ref().unwrap().prepare(ctx)?;
        if let Some(field) = &self.standalone {
            field.field.prepare(&**field, ctx)?;
        }
        self.inherited_color.as_ref().unwrap().prepare(ctx)?;
        if self.native_disabled.get_val() {
            self.hit_target.cursor_icon(CursorIcon::NotAllowed);
        } else if self.anchor {
            self.hit_target.cursor_icon(CursorIcon::Pointer);
        } else {
            self.hit_target.clear_cursor_icon();
        }
        Ok(())
    }

    pub fn configure_render(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &CheckableState,
        props: CheckboxRenderProps<'_>,
        events: CheckableEvents,
    ) -> Result<()> {
        self.configure_root(ctx, theme, state, props, events, Composition::Plain)
    }

    pub fn configure_grouped(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &CheckableState,
        props: CheckboxRenderProps<'_>,
        member: CheckboxGroupMember<'_>,
        events: CheckableEvents,
    ) -> Result<()> {
        self.configure_root(ctx, theme, state, props, events, Composition::Group(member))
    }

    /// Configure a standalone Base Field for this checkbox. Use Form::bind for form ownership.
    pub fn configure_validated<'a>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &CheckableState,
        props: CheckboxRenderProps<'_>,
        field: impl Into<CheckboxFieldConfiguration<'a>>,
        events: CheckableEvents,
    ) -> Result<()> {
        self.configure_root(
            ctx,
            theme,
            state,
            props,
            events,
            Composition::Standalone(field.into()),
        )
    }

    fn configure_root(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &CheckableState,
        props: CheckboxRenderProps<'_>,
        events: CheckableEvents,
        composition: Composition<'_>,
    ) -> Result<()> {
        let data = self.data.as_ref().unwrap();
        let model = self.model.as_ref().unwrap();
        data.validate(ctx)?;
        model.validate(ctx)?;
        ctx.validate_owner(self.root.id())?;
        let anchor = props.link.is_some();
        let native_button = props.native_button && !anchor;
        let button =
            (native_button && props.form.button_type != ButtonType::Button).then_some(props.form);
        if let Some(button) = button {
            button.validate(ctx)?;
        }
        let slot = self.field_slot.as_ref().unwrap();
        let (group, standalone) = match composition {
            Composition::Group(member) => (Some(member.resolve(ctx)?), None),
            Composition::Standalone(config) => {
                (None, Some((slot.candidate(ctx, &config)?, config)))
            }
            Composition::Plain => (None, None),
        };
        let item = self.field_item.as_ref().unwrap().read_source(ctx)?;
        self.bindings.clear();
        let mut state = state.clone();
        let disabled = state.disabled.clone();
        // Base Field.Item contributes to the effective prop, including the state used
        // by CheckboxGroup when deciding which children a parent activation may change.
        state.disabled = self
            .bindings
            .cell([disabled.dependency(), item.dependency()], move || {
                disabled.get_val() || item.get_val().0
            })
            .as_state()
            .clone();
        let mixed = props.checkbox.indeterminate.cloned().unwrap_or_default();
        let parent = group.as_ref().is_some_and(|(_, parent)| *parent);
        let (mut state, display_checked, mixed, events) = if let Some((group, parent)) = &group {
            let projected = Projection::new(
                group,
                *parent,
                &self.bindings,
                (self.root.id(), model.context()),
                &state,
                &mixed,
                events,
            );
            (
                projected.state,
                projected.checked,
                projected.mixed,
                projected.events,
            )
        } else {
            let checked = state.checked.clone();
            (state, checked, mixed, events)
        };
        self.standalone = if let Some((field, config)) = standalone {
            let field_disabled = model
                .fieldset()
                .bind_disabled(&self.bindings, &config.options.state.disabled);
            let disabled = state.disabled.clone();
            let inherited = field_disabled.clone();
            state.disabled = self
                .bindings
                .cell([disabled.dependency(), inherited.dependency()], move || {
                    disabled.get_val() || inherited.get_val()
                })
                .as_state()
                .clone();
            let authored = state.invalid.clone();
            let invalid = field.field.invalid().clone();
            let disabled = state.disabled.clone();
            state.invalid = self
                .bindings
                .cell(
                    [
                        authored.dependency(),
                        invalid.dependency(),
                        disabled.dependency(),
                    ],
                    move || authored.get_val() || invalid.get_val() && !disabled.get_val(),
                )
                .as_state()
                .clone();
            field.configure(config, &display_checked, field_disabled, &state.disabled);
            slot.install(&field);
            Some(field)
        } else {
            slot.clear();
            None
        };
        let name = match &group {
            Some((group, parent)) => FormName::Group {
                owner: group.owner(),
                name: group.field_name().clone(),
                parent: *parent,
            },
            None => self.standalone.as_ref().map_or(FormName::Author, |field| {
                FormName::Field(field.name().clone())
            }),
        };
        model.configure_with_form_name(ctx, &state, mixed.clone(), events, name)?;
        let state = CheckableState {
            checked: display_checked,
            ..state
        };
        let availability = ButtonAvailability::new(
            &self.bindings,
            model.fieldset(),
            &state.disabled,
            native_button,
            false,
        );
        self.native_disabled = availability.native_disabled.clone();
        self.anchor = anchor;

        let root = self.root.as_mut();
        let owner = root.id();
        checkable::install_semantics(root, &state, props.checkbox.accessible_name);
        if let Some((group, true)) = &group {
            root.semantic_controls(group.controls());
            let semantics = root.semantics_handle();
            self.bindings.on_retire(move || semantics.clear_controls());
        }
        data.set_source_role(Some(SemanticRole::Checkbox));
        root.semantic_role(SemanticRole::Checkbox)
            .semantic_indeterminate(&mixed)
            .default_width(px(16.0))
            .height(px(16.0))
            .flex_shrink(0.0)
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center());
        let labelable = self.labelable.as_ref().unwrap();
        let input_disabled = model
            .fieldset()
            .bind_disabled(&self.bindings, &state.disabled);
        labelable.bind_control(&self.bindings, &input_disabled, native_button);
        let semantics = root.semantics_handle();
        self.bindings.watch(labelable.label(), move |label| {
            semantics.set_associated_label_policy(if native_button && label.is_none() {
                AssociatedLabelPolicy::NativeFallback
            } else {
                AssociatedLabelPolicy::GeneratedReference
            });
        });
        LabelLink::use_field_reference(
            ctx,
            root,
            !native_button,
            labelable.label().clone(),
            input_disabled,
        )?;
        let native = self.native_disabled.clone();
        let field = self.field_opacity.as_ref().unwrap().opacity().clone();
        let opacity = self
            .bindings
            .cell([native.dependency(), field.dependency()], move || {
                // Both selectors write the same CSS opacity, including when both are active.
                if native.get_val() {
                    0.5
                } else {
                    field.get_val()
                }
            });
        root.bind_subtree_opacity(Some(opacity.as_state()))?;
        if let Some(link) = props.link {
            root.semantic_url(link.href);
            let semantics = root.semantics_handle();
            self.bindings.on_retire(move || semantics.clear_url());
        }

        let button =
            button.map(|props| FormButton::new(ctx, owner, props, availability.disabled.clone()));
        let mut writer = ctx.replace_widget_event_bindings(root, &mut self.events)?;
        let keys = if native_button {
            ActivationKeys::Space
        } else {
            ActivationKeys::None
        };
        self.control.install_button(
            root,
            &mut writer,
            &self.bindings,
            &availability,
            keys,
            false,
        );
        let context = model.context();
        let disabled = availability.disabled.clone();
        let read_only = state.read_only.clone();
        let click = move |event: &mut EventCtx<Activated>| {
            context.activate_click(event, disabled.get_val(), read_only.get_val())
        };
        writer.set_component_action(click.clone());
        let disabled = availability.disabled.clone();
        writer.set_keyboard_default(move |event, _| {
            if disabled.get_val() {
                return Ok(());
            }
            match (&event.event.logical_key, event.event.state) {
                (Key::Named(NamedKey::Enter), ElementState::Pressed) => {
                    event.run_keyboard_component_action(owner, |event| {
                        form::activate_default_submitter(event, owner)
                    })?;
                }
                (Key::Named(NamedKey::Space), ElementState::Released) if !native_button => {
                    event.run_keyboard_component_action(owner, &click)?;
                }
                _ => {}
            }
            Ok(())
        });
        if let Some(link) = props.link {
            let href = link.href.to_owned();
            let navigate = link.navigate.clone();
            writer.set_activation_default(move |event| navigate(&href, event));
        } else if let Some(button) = button {
            writer.set_activation_default(move |event| button.activate(event));
        }
        if let Some((group, _)) = &group {
            let focus = group.context();
            let blur = group.context();
            let disabled = state.disabled.clone();
            root.on_focused(&mut writer, move |_| {
                if let Some(group) = focus.model()
                    && !disabled.get_val()
                {
                    group.field().focus(&group, owner);
                }
                Ok(())
            });
            root.on_blurred(&mut writer, move |event| {
                if let Some(group) = blur.model() {
                    group.field().blur(&group, &event.build_context()?, owner)?;
                }
                Ok(())
            });
        } else if let Some(field) = &self.standalone {
            let focus = std::rc::Rc::downgrade(field);
            let blur = focus.clone();
            let disabled = state.disabled.clone();
            root.on_focused(&mut writer, move |_| {
                if let Some(field) = focus.upgrade()
                    && !disabled.get_val()
                {
                    field.field.focus(&*field, owner);
                }
                Ok(())
            });
            root.on_blurred(&mut writer, move |event| {
                if let Some(field) = blur.upgrade() {
                    field.field.blur(&*field, &event.build_context()?, owner)?;
                }
                Ok(())
            });
        }
        drop(writer);
        let error: Option<std::rc::Rc<dyn Fn() -> Option<_>>> = if let Some((group, _)) = &group {
            let context = group.context();
            Some(std::rc::Rc::new(move || {
                context
                    .model()
                    .and_then(|group| group.field().description())
            }))
        } else if let Some(field) = &self.standalone {
            let field = std::rc::Rc::downgrade(field);
            Some(std::rc::Rc::new(move || {
                field.upgrade().and_then(|field| field.field.description())
            }))
        } else {
            None
        };
        labelable.descriptions(&self.bindings, root.semantics_handle(), error);
        availability.install_with_disabled_clicks(root, &self.bindings, !native_button);
        let interaction = root.interaction_handle();
        if native_button {
            let inherited = self.native_disabled.clone();
            let authored = state.disabled.clone();
            let blur = self
                .bindings
                .cell([inherited.dependency(), authored.dependency()], move || {
                    inherited.get_val() && !authored.get_val()
                });
            self.bindings.watch(blur.as_state(), move |blur| {
                interaction.set_blur_on_disabled_pointer_press(blur);
            });
        } else {
            interaction.set_blur_on_disabled_pointer_press(false);
        }

        data.set_source_element(Some(if anchor {
            SourceElement::Link
        } else if native_button {
            SourceElement::Button
        } else {
            SourceElement::Other
        }));
        let selected = self.bind_attributes(ctx, props, &state, &mixed, parent)?;
        self.configure_paint(
            ctx,
            theme,
            &state,
            props.checkbox.field_label_focus.cloned(),
            mixed,
            selected,
        )
    }

    fn bind_attributes(
        &self,
        ctx: &BuildContext,
        props: CheckboxRenderProps<'_>,
        state: &CheckableState,
        mixed: &StateCell<bool>,
        parent: bool,
    ) -> Result<StateCell<bool>> {
        let authored = props.attributes.cloned().unwrap_or_default();
        let state = state.clone();
        let mixed = mixed.clone();
        let field = self
            .standalone
            .as_ref()
            .map(|field| field.field.status.clone());
        let values = self.bindings.value(
            [
                authored.dependency(),
                mixed.dependency(),
                state.checked.dependency(),
                state.disabled.dependency(),
                state.read_only.dependency(),
                state.required.dependency(),
                state.invalid.dependency(),
            ]
            .into_iter()
            .chain(field.as_ref().map(StateCell::dependency)),
            move || {
                let selection = if mixed.get_val() {
                    "indeterminate"
                } else if state.checked.get_val() {
                    "checked"
                } else {
                    "unchecked"
                };
                let mut data = Attributes::default()
                    .with("slot", "checkbox")
                    .with(selection, "");
                if parent {
                    data = data.with("parent", "");
                }
                for (name, value) in [
                    ("disabled", &state.disabled),
                    ("readonly", &state.read_only),
                    ("required", &state.required),
                    ("invalid", &state.invalid),
                ] {
                    if value.get_val() {
                        data = data.with(name, "");
                    }
                }
                if let Some(field) = &field {
                    let field = field.get_val();
                    for (attribute, shown) in [
                        ("valid", field.valid == Some(true)),
                        ("invalid", field.valid == Some(false)),
                        ("touched", field.touched),
                        ("dirty", field.dirty),
                        ("filled", field.filled),
                        ("focused", field.focused),
                    ] {
                        if shown {
                            data = data.with(attribute, "");
                        }
                    }
                }
                data.overlay(&authored.get_ref());
                data
            },
        );
        self.data.as_ref().unwrap().bind(ctx, values.as_state())?;
        Ok(self
            .bindings
            .cell([values.dependency()], move || {
                let data = values.as_state().get_ref();
                selected_by_data(&data)
            })
            .as_state()
            .clone())
    }
}

// Match the installed data-checked variant, including its legacy state alias.
pub(super) fn selected_by_data(data: &Attributes) -> bool {
    data.get("state") == Some("checked")
        || data.get("checked").is_some_and(|value| value != "false")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_into_disabled_field_item_updates_visual_field_in_the_same_prepare() {
        use crate::{
            checkbox::Checkbox,
            field::{Field, FieldItem},
        };
        use gfx_ui::{macros::component, testing::with_build_context};

        #[component(hierarchy:field {checkbox item})]
        struct Scene {
            #[child]
            field: Field,
            #[child]
            checkbox: Checkbox,
            #[child]
            item: FieldItem,
        }
        with_build_context(|ctx| {
            let mut scene = Scene::build(ctx).unwrap();
            let theme = Theme::default();
            let style = crate::field::FieldState::default();
            style.disabled.set(true);
            scene.field.configure(&theme, &style, Default::default());
            scene.item.configure(ctx, &StateCell::new(true)).unwrap();
            let checkbox = scene.checkbox.as_mut();
            checkbox
                .configure(
                    ctx,
                    &theme,
                    &CheckableState::new(true),
                    Default::default(),
                    Default::default(),
                )
                .unwrap();
            checkbox.before_compute_layout(ctx, true).unwrap();
            assert!(!checkbox.context().snapshot().unwrap().disabled);
            assert_eq!(
                checkbox.field_opacity.as_ref().unwrap().opacity().get_val(),
                1.0
            );

            ctx.tree
                .set_children(scene.item.id(), &[checkbox.id()])
                .unwrap();
            checkbox.before_compute_layout(ctx, true).unwrap();
            assert!(checkbox.context().snapshot().unwrap().disabled);
            assert_eq!(
                checkbox.field_opacity.as_ref().unwrap().opacity().get_val(),
                0.5
            );
        });
    }

    #[test]
    fn data_checked_and_legacy_state_are_independent_selection_selectors() {
        let empty = Attributes::default();
        assert!(!selected_by_data(&empty));
        assert!(selected_by_data(&empty.clone().with("checked", "")));
        assert!(selected_by_data(&empty.clone().with("checked", "true")));
        let disabled = empty.clone().with("checked", "false");
        assert!(!selected_by_data(&disabled));
        assert!(selected_by_data(&disabled.with("state", "checked")));
        assert!(!selected_by_data(
            &empty.with("checked", "").without("checked")
        ));
    }
}
