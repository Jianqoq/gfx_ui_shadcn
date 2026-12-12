use super::{
    Align, DropdownMenuContent, DropdownMenuContext, DropdownMenuEvents, DropdownMenuFocus,
    DropdownMenuState, DropdownMenuSubContent, Position, PositionOffsets, Side,
    bar::MenubarContext,
    model::{Behavior, EntryFocus, MenuRecipe, Model},
    surface::SurfaceConfig,
};
use crate::{
    anchored_view::AnchoredInputs,
    bindings::Bindings,
    dialog::{
        Dialog, DialogChangeReason, DialogFocusTarget, DialogProps, PopupKind, Presentation,
        SurfaceConfiguration,
    },
    direction::{Direction, DirectionReading, use_direction},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    interaction::component_event::ActivationSource,
    layout::StyleExt,
    macros::component,
    var::{State, StateCell},
};
use std::rc::Rc;

#[derive(Clone)]
pub struct DropdownMenuProps<'a> {
    pub position: Position,
    pub position_source: Option<&'a StateCell<Position>>,
    pub offsets: Option<&'a State<PositionOffsets>>,
    pub viewport: Option<&'a StateCell<(f32, f32)>>,
    pub layout_direction: Option<&'a StateCell<Direction>>,
    pub loop_focus: bool,
    pub highlight_item_on_hover: bool,
    pub final_focus: DropdownMenuFocus,
}
impl Default for DropdownMenuProps<'_> {
    fn default() -> Self {
        Self {
            position: Position {
                align: Align::Start,
                ..Position::default()
            },
            position_source: None,
            offsets: None,
            viewport: None,
            layout_direction: None,
            loop_focus: true,
            highlight_item_on_hover: true,
            final_focus: DropdownMenuFocus::Auto,
        }
    }
}
impl DropdownMenuProps<'_> {
    pub fn submenu() -> Self {
        Self {
            position: Position {
                side: Side::Right,
                align: Align::Start,
                side_offset: 0.0,
                align_offset: -3.0,
            },
            ..Self::default()
        }
    }
}

enum MenuOwner<'a> {
    Dropdown,
    Context(&'a StateCell<bool>),
    Bar(&'a MenubarContext, Option<&'a StateCell<bool>>),
    Submenu(&'a DropdownMenuContext),
}

/// The owner is independent of its trigger. A popup body is built for each actual mount.
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct DropdownMenu {
    #[child]
    root: Dialog,
    #[default(None)]
    model: Option<Rc<Model>>,
    #[default(None)]
    inputs: Option<AnchoredInputs>,
    #[default(None)]
    direction: Option<DirectionReading>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl Drop for DropdownMenu {
    fn drop(&mut self) {
        // The window can retain its unmount hook after the widget is dropped.
        // Stop publishing from the old root to independent triggers immediately.
        self.bindings.clear();
    }
}
impl DropdownMenu {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.inputs = Some(AnchoredInputs::new(ctx, self.root.as_ref())?);
        let direction = use_direction(ctx, self.root.as_ref())?;
        self.model = Some(Model::new(self.root.context(), direction.source()));
        self.direction = Some(direction);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)?;
        let model = self.model.as_ref().unwrap();
        let parent = model.parent.borrow();
        if let Some(parent) = parent.as_ref() {
            let popup = parent.validate(ctx)?.popup.get();
            // Dynamic factories configure detached candidate trees. Ancestry is authoritative
            // after commit, before the submenu can receive input or publish a popup.
            if !ctx
                .tree
                .node(self.id())?
                .ancestors()
                .any(|ancestor| Some(ancestor.id()) == popup)
            {
                return Err(anyhow::anyhow!("Submenu belongs inside its parent popup").into());
            }
        }
        Ok(())
    }
    pub fn context(&self) -> DropdownMenuContext {
        self.model.as_ref().unwrap().context()
    }
    pub fn configure<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &DropdownMenuState,
        props: DropdownMenuProps<'_>,
        events: DropdownMenuEvents,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<DropdownMenuContent<C>>,
                &mut BuildContext<'a>,
                &DropdownMenuContext,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.configure_menu(
            ctx,
            theme,
            state,
            props,
            events,
            MenuOwner::Dropdown,
            factory,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn configure_context<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &DropdownMenuState,
        props: DropdownMenuProps<'_>,
        events: DropdownMenuEvents,
        disabled: &StateCell<bool>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<DropdownMenuContent<C>>,
                &mut BuildContext<'a>,
                &DropdownMenuContext,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.configure_menu(
            ctx,
            theme,
            state,
            props,
            events,
            MenuOwner::Context(disabled),
            factory,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn configure_bar<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &DropdownMenuState,
        props: DropdownMenuProps<'_>,
        events: DropdownMenuEvents,
        bar: &MenubarContext,
        disabled: Option<&StateCell<bool>>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<DropdownMenuContent<C>>,
                &mut BuildContext<'a>,
                &DropdownMenuContext,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.configure_menu(
            ctx,
            theme,
            state,
            props,
            events,
            MenuOwner::Bar(bar, disabled),
            factory,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn configure_menu<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &DropdownMenuState,
        props: DropdownMenuProps<'_>,
        events: DropdownMenuEvents,
        owner: MenuOwner<'_>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<DropdownMenuContent<C>>,
                &mut BuildContext<'a>,
                &DropdownMenuContext,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        let model = self.context().validate(ctx)?;
        if matches!(owner, MenuOwner::Dropdown) {
            model.bind_press(ctx, self.id())?;
        }
        let parent = match owner {
            MenuOwner::Submenu(parent) => Some(parent),
            _ => None,
        };
        let parent_model = parent.map(|p| p.validate(ctx)).transpose()?;
        let recipe = match owner {
            MenuOwner::Context(_) => MenuRecipe::Context,
            MenuOwner::Bar(..) => MenuRecipe::Menubar,
            _ => parent_model
                .as_ref()
                .map_or(MenuRecipe::Dropdown, |parent| parent.recipe.get()),
        };
        let bar = match owner {
            MenuOwner::Bar(bar, _) => Some(bar.clone()),
            _ => parent_model
                .as_ref()
                .and_then(|parent| parent.bar.borrow().clone()),
        };
        let bar_model = bar.as_ref().map(|bar| bar.validate(ctx)).transpose()?;
        let disabled = match owner {
            MenuOwner::Context(disabled) => Some(disabled.clone()),
            MenuOwner::Bar(_, disabled) => disabled.cloned(),
            MenuOwner::Submenu(_) => parent_model.as_ref().map(|parent| parent.disabled.clone()),
            MenuOwner::Dropdown => None,
        };
        let inputs = self.inputs.as_ref().unwrap();
        inputs.configure(
            ctx,
            props.position,
            props.position_source,
            props.offsets,
            props.viewport,
            props.layout_direction,
        )?;
        model.behavior.set(Behavior {
            loop_focus: props.loop_focus,
            highlight_on_hover: props.highlight_item_on_hover,
        });
        model.parent.replace(parent.cloned());
        model.recipe.set(recipe);
        model.bar.replace(bar.clone());
        let nested = parent.is_some();
        let focus = model.context();
        let initial_focus = DropdownMenuFocus::Resolve(Rc::new(move |event| {
            let keyboard = event.source == Some(ActivationSource::Keyboard);
            if nested && !keyboard {
                return DialogFocusTarget::None;
            }
            if let Some(model) = focus.model()
                && model.entry.get().is_none()
            {
                model.entry.set(Some(
                    if keyboard && (nested || recipe != MenuRecipe::Context) {
                        EntryFocus::First
                    } else {
                        EntryFocus::Popup
                    },
                ));
            }
            DialogFocusTarget::Target(event.popup)
        }));
        let menu = model.context();
        let event_menu = menu.clone();
        let open_change = events.on_open_change;
        let events = DropdownMenuEvents {
            on_open_change: Some(Rc::new(move |open, event| {
                if recipe != MenuRecipe::Dropdown
                    && event_menu
                        .model()
                        .is_some_and(|menu| menu.disabled.get_val())
                    && matches!(
                        event.reason,
                        DialogChangeReason::TriggerPress
                            | DialogChangeReason::TriggerHover
                            | DialogChangeReason::ListNavigation
                            | DialogChangeReason::EscapeKey
                            | DialogChangeReason::OutsidePress
                    )
                {
                    event.cancel();
                    return Ok(());
                }
                // Native mounts settle on a frame boundary. Escape belongs to the innermost
                // logically open menu even if the child has not acquired its focus scope yet.
                if !open
                    && event.reason == DialogChangeReason::EscapeKey
                    && let Some(child) = event_menu.model().and_then(|menu| menu.active_child())
                {
                    event.cancel();
                    child.dialog.request_change(
                        false,
                        DialogChangeReason::EscapeKey,
                        None,
                        event.source,
                    )?;
                    return Ok(());
                }
                if let Some(change) = &open_change {
                    change(open, event)?;
                }
                Ok(())
            })),
            on_open_change_complete: events.on_open_change_complete,
        };
        let mut dialog_state = state.clone();
        if let Some(bar) = &bar_model {
            dialog_state.modal = bar.modal.clone();
        }
        let translucent = bar_model.as_ref().map(|bar| bar.translucent.clone());
        self.root.configure_surface::<DropdownMenuContent<C>, _>(
            ctx,
            theme,
            &dialog_state,
            SurfaceConfiguration {
                props: DialogProps {
                    initial_focus,
                    final_focus: props.final_focus,
                    show_close_button: false,
                },
                presentation: Presentation::Dialog,
                behavior: if nested {
                    PopupKind::Submenu
                } else if recipe == MenuRecipe::Context {
                    PopupKind::ContextMenu
                } else if let Some(bar) = &bar_model {
                    PopupKind::MenuBar(bar.id)
                } else {
                    PopupKind::Menu
                },
                passive: None,
                host: SurfaceConfig {
                    menu: model.context(),
                    nested,
                    recipe,
                    translucent: translucent.clone(),
                    position: inputs.position.clone(),
                    offsets: inputs.offsets.as_state().clone(),
                    viewport: inputs.viewport.clone(),
                    layout_direction: inputs.layout_direction.clone(),
                },
            },
            events,
            move |content, ctx, _| factory(content, ctx, &menu),
        )?;
        model.dialog.set_instant_source(translucent)?;
        self.bindings.clear();
        if let Some(disabled) = disabled {
            let output = model.disabled.clone();
            self.bindings
                .watch(&disabled, move |value| output.set_if_changed(value));
            if matches!(owner, MenuOwner::Context(_)) {
                // Remove detached regions from shortcut resolution so an outer
                // menu can handle the same key. The caller's state is untouched.
                let disabled = model.disabled.clone();
                self.bindings
                    .on_retire(move || disabled.set_if_changed(true));
            }
        } else {
            model.disabled.set_if_changed(false);
        }
        let menu = model.context();
        let reporter = ctx.error_reporter();
        self.bindings.watch(&state.open, move |open| {
            if let Some(model) = menu.model() {
                if !open {
                    model.reset_session();
                }
                let parent = model
                    .parent
                    .borrow()
                    .as_ref()
                    .and_then(DropdownMenuContext::model);
                let result = if let Some(parent) = parent {
                    parent.child_open_changed(&model, open)
                } else if let Some(bar) = bar.as_ref().and_then(MenubarContext::model) {
                    bar.open_changed(&model, open)
                } else {
                    Ok(())
                };
                if let Err(error) = result {
                    reporter.report(error);
                }
            }
        });
        if let Some(parent) = parent_model {
            let child = model.context();
            let reporter = ctx.error_reporter();
            let parent = parent.dialog.clone();
            self.bindings.watch(&parent.state()?.open, move |open| {
                if !open
                    && child.is_open()
                    && let Some(child) = child.model()
                {
                    let reason = match (recipe, parent.close_reason()) {
                        (MenuRecipe::Context, DialogChangeReason::OutsidePress) => {
                            DialogChangeReason::OutsidePress
                        }
                        (MenuRecipe::Menubar, reason) if reason != DialogChangeReason::None => {
                            reason
                        }
                        _ => DialogChangeReason::ItemPress,
                    };
                    if let Err(error) = child.dialog.request_change(false, reason, None, None) {
                        reporter.report(error);
                    }
                }
            });
        }
        Ok(())
    }
}

/// A submenu lives in its parent popup and has its own focus and positioner.
#[component(hierarchy:root)]
pub struct DropdownMenuSub {
    #[child]
    root: DropdownMenu,
}
impl DropdownMenuSub {
    pub fn context(&self) -> DropdownMenuContext {
        self.root.context()
    }
    #[allow(clippy::too_many_arguments)]
    pub fn configure<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        parent: &DropdownMenuContext,
        state: &DropdownMenuState,
        props: DropdownMenuProps<'_>,
        events: DropdownMenuEvents,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<DropdownMenuSubContent<C>>,
                &mut BuildContext<'a>,
                &DropdownMenuContext,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.root.configure_menu(
            ctx,
            theme,
            state,
            props,
            events,
            MenuOwner::Submenu(parent),
            factory,
        )
    }
}
