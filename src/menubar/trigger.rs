use super::{MenubarButtonProps, MenubarMenuContext, MenubarTriggerEvents};
use crate::{
    anchored::AnchorRect,
    bindings::Bindings,
    button::ButtonEvents,
    checkable::ChangeDecision,
    data::{Attributes, Provider},
    dialog::{DialogAction, DialogActionState, DialogButton},
    dropdown_menu::bar::open_direction,
    native_alias::native_alias,
    style::Style,
    theme::Theme,
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget, WidgetEventBindings},
    input::{ElementState, MouseButton},
    interaction::component_event::{ActivationSource, FocusOrigin},
    layout::StyleExt,
    lib::taffy::LengthPercentage,
    macros::{WidgetTrace, component},
    props::BorderRadius,
    scene::scene_ctx::SceneCtx,
    semantics::{SemanticPopup, SemanticRole},
    text::{TextWeight, TextWrap},
    var::StateCell,
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy)]
pub struct MenubarTriggerOptions {
    /// Hover transfers an existing open menu to this trigger.
    pub open_on_hover: bool,
}
impl Default for MenubarTriggerOptions {
    fn default() -> Self {
        Self {
            open_on_hover: true,
        }
    }
}

#[component(hierarchy:root, initialize:initialize)]
pub struct MenubarButton {
    #[child]
    pub root: DialogButton,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(StateCell::new(false))]
    hovered: StateCell<bool>,
}
impl MenubarButton {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        // Hover belongs to the rendered button for its entire lifetime, across menu changes.
        let hovered = self.hovered.clone();
        self.on_hovered(ctx, move |_| {
            hovered.set_if_changed(true);
            Ok(())
        });
        let hovered = self.hovered.clone();
        self.on_hovered_out(ctx, move |_| {
            hovered.set_if_changed(false);
            Ok(())
        });
        Ok(())
    }
}
impl DialogAction for MenubarButton {
    type Props<'a> = MenubarButtonProps<'a>;

    fn disabled(props: &Self::Props<'_>) -> StateCell<bool> {
        DialogButton::disabled(props)
    }

    fn configure_action(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: Self::Props<'_>,
        state: DialogActionState<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        let expanded = state.expanded.cloned().unwrap_or_default();
        let disabled = state.disabled.clone();
        self.root
            .configure_action(ctx, theme, props, state, events)?;
        self.bindings.clear();
        let style = theme.style.clone();
        let vertical = self.bindings.cell([style.dependency()], move || {
            LengthPercentage::length(if style.get_val() == Style::Nova {
                2.0
            } else {
                4.0
            })
        });
        let style = theme.style.clone();
        let horizontal = self.bindings.cell([style.dependency()], move || {
            LengthPercentage::length(if style.get_val() == Style::Nova {
                6.0
            } else {
                8.0
            })
        });
        let tokens = theme.tokens.clone();
        let radius = self.bindings.cell([tokens.dependency()], move || {
            BorderRadius::all(tokens.get_val().radius * 0.6)
        });
        let tokens = theme.tokens.clone();
        let hover = self.hovered.clone();
        self.root
            .root
            .pad_top(&vertical)
            .pad_bottom(&vertical)
            .pad_left(&horizontal)
            .pad_right(&horizontal)
            .border_radius(&radius)
            .flex_shrink(0.0)
            .color(self.bindings.value(
                [
                    tokens.dependency(),
                    expanded.dependency(),
                    hover.dependency(),
                    disabled.dependency(),
                ],
                move || {
                    Brush::Solid(
                        if expanded.get_val() || hover.get_val() && !disabled.get_val() {
                            tokens.get_val().muted
                        } else {
                            Color::TRANSPARENT
                        },
                    )
                },
            ));
        self.root
            .label
            .weight(TextWeight::MEDIUM)
            .wrap(TextWrap::None);
        Ok(())
    }
}

/// Native MenubarTrigger attaches to a real action root with no extra layout or click surface.
#[derive(WidgetTrace)]
pub struct MenubarTrigger<W: DialogAction = MenubarButton> {
    #[widget_trace]
    inner: Box<W>,
    bindings: Bindings,
    input: WidgetEventBindings,
    data: Provider,
    geometry: StateCell<Option<AnchorRect>>,
    visible: StateCell<bool>,
}
impl<W: DialogAction> MenubarTrigger<W> {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let inner = W::build(ctx)?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        let data = Provider::new(ctx, inner.as_ref())?;
        Ok(Box::new(Self {
            inner,
            bindings,
            input: WidgetEventBindings::default(),
            data,
            geometry: StateCell::new(None),
            visible: StateCell::new(true),
        }))
    }

    fn before(&mut self, ctx: &mut BuildContext, parent: bool) -> gfx_ui::errors::Result<bool> {
        let visible = self.inner.before_compute_layout(ctx, parent)?;
        self.visible.set_if_changed(visible);
        if !visible {
            self.geometry.set_if_changed(None);
        }
        Ok(visible)
    }

    fn projected(&mut self, _: &mut SceneCtx) -> gfx_ui::errors::Result<()> {
        if self.visible.get_val() {
            let rect = self.inner.get_base().world_bounds();
            self.geometry.set_if_changed(Some(AnchorRect {
                x: rect.x0,
                y: rect.y0,
                width: rect.width(),
                height: rect.height(),
            }));
        }
        Ok(())
    }

    fn hit(
        &self,
        out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.hit_test(out, point, clip)
    }

    pub fn action_mut(&mut self) -> &mut Box<W> {
        &mut self.inner
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        menu: &MenubarMenuContext,
        props: W::Props<'_>,
        options: MenubarTriggerOptions,
        events: MenubarTriggerEvents,
    ) -> gfx_ui::errors::Result<()> {
        let (bar, dialog, menu_disabled) = menu.menubar_trigger(ctx)?;
        let model = bar.validate(ctx)?;
        let id = self.id();
        // Removing the old registration temporarily moves the bar's Tab stop to a peer.
        let was_tab_stop = model.is_tab_stop(id);
        self.bindings.clear();
        let own = W::disabled(&props);
        let group_disabled = model.disabled.clone();
        let disabled = self
            .bindings
            .cell(
                [
                    own.dependency(),
                    group_disabled.dependency(),
                    menu_disabled.dependency(),
                ],
                move || own.get_val() || group_disabled.get_val() || menu_disabled.get_val(),
            )
            .as_state()
            .clone();
        let expanded = StateCell::new(false);
        let press_opens = Rc::new(Cell::new(false));
        let pressed = press_opens.clone();
        let current = menu.clone();
        let guard = disabled.clone();
        self.inner.configure_action(
            ctx,
            theme,
            props,
            DialogActionState {
                disabled: &disabled,
                expanded: Some(&expanded),
                has_popup: true,
            },
            ButtonEvents::new(move |event| {
                let source = event.event.source;
                let skip = matches!(source, ActivationSource::Pointer { .. }) && pressed.take();
                if guard.get_val()
                    || events.on_activate.as_ref().map(|f| f(event)).transpose()?
                        == Some(ChangeDecision::Cancel)
                {
                    return Ok(());
                }
                if !skip {
                    current.activate_bar_trigger(id, source, None)?;
                }
                Ok(())
            }),
        )?;
        self.inner
            .semantic_role(SemanticRole::MenuItem)
            .semantic_has_popup(SemanticPopup::Menu);
        dialog.register_action_trigger(
            ctx,
            id,
            disabled.clone(),
            expanded.clone(),
            &self.bindings,
        )?;
        let (popup_open, unavailable) = (expanded.clone(), disabled.clone());
        let attributes = self.bindings.value(
            [popup_open.dependency(), unavailable.dependency()],
            move || {
                let mut attrs = Attributes::default().with("slot", "menubar-trigger");
                if popup_open.get_val() {
                    attrs = attrs.with("popup-open", "").with("pressed", "");
                }
                if unavailable.get_val() {
                    attrs = attrs.with("disabled", "");
                }
                attrs
            },
        );
        self.data.bind(ctx, attributes.as_state())?;
        dialog.register_anchor(ctx, id, &self.geometry, None, &self.bindings)?;
        let visible = self.visible.clone();
        let unavailable = disabled.clone();
        let available = self.bindings.cell(
            [visible.dependency(), unavailable.dependency()],
            move || visible.get_val() && !unavailable.get_val(),
        );
        model.register(
            ctx,
            self.inner.as_ref(),
            menu.clone(),
            available.as_state().clone(),
            &self.bindings,
        )?;
        if was_tab_stop {
            model.focus_trigger(id, false)?;
        }

        // Replace only this menu's routes. The action and the caller own independent handlers.
        let mut input = ctx.replace_widget_event_bindings(self.inner.as_ref(), &mut self.input)?;
        let owner = bar.clone();
        let guard = disabled.clone();
        self.inner
            .on_mouse_down(&mut input, MouseButton::Left, move |event| {
                // Opening on press must not toggle the menu closed on the same click.
                let opening =
                    !expanded.get_val() && !guard.get_val() && event.is_element_available(id);
                press_opens.set(opening);
                if opening && let Some(bar) = owner.model() {
                    let mouse = event.event;
                    bar.press_trigger(
                        id,
                        ActivationSource::Pointer {
                            x: mouse.x,
                            y: mouse.y,
                            button: mouse.button,
                            modifiers: mouse.modifiers,
                        },
                    )?;
                }
                Ok(())
            });
        let owner = bar.clone();
        self.inner.on_focused(&mut input, move |event| {
            if let Some(bar) = owner.model() {
                bar.focus_trigger(
                    id,
                    event.event.related_target != Some(id)
                        && !matches!(
                            event.event.origin,
                            FocusOrigin::Restoration | FocusOrigin::ScopeEntry
                        ),
                )?;
            }
            Ok(())
        });
        if options.open_on_hover {
            let owner = bar.clone();
            // Closing a sibling can expose this trigger under a stationary pointer.
            // Only movement can transfer the open menu back from keyboard navigation.
            self.inner.on_mouse_move(&mut input, move |event| {
                if (event.event.movement_x != 0.0 || event.event.movement_y != 0.0)
                    && let Some(bar) = owner.model()
                    && bar.hover_trigger(id)?
                {
                    event.request_focus_with_visibility(id, false);
                }
                Ok(())
            });
        }
        let current = menu.clone();
        self.inner
            .on_keyboard_input(&mut input, move |event, modifiers| {
                if event.event.state != ElementState::Pressed
                    || !event.is_focused(id)
                    || disabled.get_val()
                    || modifiers.alt_key()
                    || modifiers.control_key()
                    || modifiers.super_key()
                {
                    return Ok(());
                }
                if let Some(bar) = bar.model() {
                    let key = event.event.logical_key.clone();
                    if let Some(target) =
                        bar.keyboard_target(&event.build_context()?, id, &key, false)?
                    {
                        event.request_focus(target);
                    } else if let Some(first) =
                        open_direction(bar.orientation.get_val(), bar.direction.get_val(), &key)
                    {
                        current.activate_bar_trigger(
                            id,
                            ActivationSource::Keyboard,
                            Some(first),
                        )?;
                    }
                }
                Ok(())
            });
        Ok(())
    }
}
native_alias!([<W:DialogAction>] MenubarTrigger<W> => W,
    build:Self::construct,before:Self::before,hit:Self::hit,projected:Self::projected);
