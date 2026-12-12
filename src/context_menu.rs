//! Native Base Context Menu. Pointer regions supply a virtual anchor to the shared menu parts.
mod trigger;
pub type ContextMenuPortal<W = gfx_ui::elements::DynChildren> =
    crate::dialog::DialogPortal<W, ContextMenu>;
impl crate::dialog::PortalSlot for ContextMenu {
    const SLOT: Option<&'static str> = Some("context-menu-portal");
}

pub use crate::dropdown_menu::{
    Align, AnchorRect, DropdownMenuChangeEvent as ContextMenuChangeEvent,
    DropdownMenuChangeReason as ContextMenuChangeReason,
    DropdownMenuCheckboxItem as ContextMenuCheckboxItem,
    DropdownMenuCheckboxState as ContextMenuCheckboxState,
    DropdownMenuContent as ContextMenuContent, DropdownMenuContext as ContextMenuContext,
    DropdownMenuEvents as ContextMenuEvents, DropdownMenuFocus as ContextMenuFocus,
    DropdownMenuGroup as ContextMenuGroup, DropdownMenuItem as ContextMenuItem,
    DropdownMenuItemEvents as ContextMenuItemEvents, DropdownMenuItemProps as ContextMenuItemProps,
    DropdownMenuItemVariant as ContextMenuItemVariant, DropdownMenuLabel as ContextMenuLabel,
    DropdownMenuRadioContext as ContextMenuRadioContext,
    DropdownMenuRadioEvents as ContextMenuRadioEvents,
    DropdownMenuRadioGroup as ContextMenuRadioGroup, DropdownMenuRadioItem as ContextMenuRadioItem,
    DropdownMenuRadioState as ContextMenuRadioState, DropdownMenuSeparator as ContextMenuSeparator,
    DropdownMenuShortcut as ContextMenuShortcut, DropdownMenuState as ContextMenuSubState,
    DropdownMenuStatus as ContextMenuStatus, DropdownMenuSubContent as ContextMenuSubContent,
    DropdownMenuSubTrigger as ContextMenuSubTrigger,
    DropdownMenuSubTriggerOptions as ContextMenuSubTriggerOptions, OffsetContext, OffsetSize,
    Placement, Position, PositionOffsets, Side,
};
pub use trigger::{ContextMenuTrigger, ContextMenuTriggerProps};

use crate::{
    direction::Direction,
    dropdown_menu::{DropdownMenu, DropdownMenuProps, DropdownMenuState, DropdownMenuSub},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    layout::StyleExt,
    macros::component,
    var::{State, StateCell},
};

#[derive(Clone, Default)]
pub struct ContextMenuState {
    pub menu: DropdownMenuState,
    pub disabled: StateCell<bool>,
}
impl ContextMenuState {
    pub fn new(default_open: bool) -> Self {
        Self {
            menu: DropdownMenuState::new(default_open),
            ..Self::default()
        }
    }
    pub fn controlled(open: StateCell<bool>) -> Self {
        Self {
            menu: DropdownMenuState::controlled(open),
            ..Self::default()
        }
    }
}

#[derive(Clone)]
pub struct ContextMenuProps<'a> {
    pub position: Position,
    pub position_source: Option<&'a StateCell<Position>>,
    pub offsets: Option<&'a State<PositionOffsets>>,
    pub viewport: Option<&'a StateCell<(f32, f32)>>,
    pub layout_direction: Option<&'a StateCell<Direction>>,
    pub loop_focus: bool,
    pub highlight_item_on_hover: bool,
    pub final_focus: ContextMenuFocus,
}
impl Default for ContextMenuProps<'_> {
    fn default() -> Self {
        Self {
            position: Position {
                side: Side::Right,
                align: Align::Start,
                side_offset: 0.0,
                align_offset: 4.0,
            },
            position_source: None,
            offsets: None,
            viewport: None,
            layout_direction: None,
            loop_focus: true,
            highlight_item_on_hover: true,
            final_focus: ContextMenuFocus::Auto,
        }
    }
}
impl<'a> From<ContextMenuProps<'a>> for DropdownMenuProps<'a> {
    fn from(props: ContextMenuProps<'a>) -> Self {
        Self {
            position: props.position,
            position_source: props.position_source,
            offsets: props.offsets,
            viewport: props.viewport,
            layout_direction: props.layout_direction,
            loop_focus: props.loop_focus,
            highlight_item_on_hover: props.highlight_item_on_hover,
            final_focus: props.final_focus,
        }
    }
}

/// A modal context menu. Authored trigger regions may sit anywhere in the same native window.
#[component(hierarchy:root)]
pub struct ContextMenu {
    #[child]
    root: DropdownMenu,
}
impl ContextMenu {
    pub fn context(&self) -> ContextMenuContext {
        self.root.context()
    }
    pub fn configure<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &ContextMenuState,
        props: ContextMenuProps<'_>,
        events: ContextMenuEvents,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<ContextMenuContent<C>>,
                &mut BuildContext<'a>,
                &ContextMenuContext,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.root.configure_context(
            ctx,
            theme,
            &state.menu,
            props.into(),
            events,
            &state.disabled,
            factory,
        )
    }
}

#[component(hierarchy:root)]
pub struct ContextMenuSub {
    #[child]
    root: DropdownMenuSub,
}
impl ContextMenuSub {
    pub fn context(&self) -> ContextMenuContext {
        self.root.context()
    }
    #[allow(clippy::too_many_arguments)]
    pub fn configure<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        parent: &ContextMenuContext,
        state: &ContextMenuSubState,
        props: ContextMenuProps<'_>,
        events: ContextMenuEvents,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<ContextMenuSubContent<C>>,
                &mut BuildContext<'a>,
                &ContextMenuContext,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.root
            .configure(ctx, theme, parent, state, props.into(), events, factory)
    }
}
