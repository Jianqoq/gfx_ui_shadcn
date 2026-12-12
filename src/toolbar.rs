//! Native Base Toolbar composition for ToggleGroup and ordinary buttons.
pub use crate::toolbar_navigation::ToolbarState;

use crate::{
    bindings::Bindings,
    button::{Button, ButtonEvents, ButtonProps},
    direction::{DirectionReading, use_direction},
    separator::Orientation,
    theme::Theme,
    toolbar_navigation::{self as navigation, Item},
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetEventBindings},
    elements::{DynChildren, Rect},
    layout::StyleExt,
    macros::component,
    prelude::{align_center, flex_column, flex_row},
    semantics::{SemanticOrientation, SemanticRole},
    var::StateCell,
};

/// An authored container with one keyboard entry shared by its toolbar buttons and ToggleGroups.
#[component(hierarchy:root {content},initialize:initialize,prepare:prepare)]
pub struct Toolbar {
    #[child]
    pub root: Rect,
    #[child]
    pub content: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    scope: Option<navigation::Scope>,
    #[default(None)]
    direction: Option<DirectionReading>,
}

impl Toolbar {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        let direction = use_direction(ctx, self.root.as_ref())?;
        self.scope = Some(navigation::Scope::new(
            ctx,
            self.root.as_ref(),
            direction.source(),
        )?);
        self.direction = Some(direction);
        self.root.semantic_role(SemanticRole::Toolbar);
        self.configure(&ToolbarState::default(), "")
    }

    fn prepare(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)
    }

    pub fn configure(&mut self, state: &ToolbarState, name: &str) -> gfx_ui::errors::Result<()> {
        self.bindings.clear();
        self.scope
            .as_ref()
            .unwrap()
            .configure(state, &self.bindings);
        self.root.accessible_name(name);
        let semantics = self.root.semantics_handle();
        self.bindings.watch(&state.orientation, move |orientation| {
            semantics.set_orientation(match orientation {
                Orientation::Horizontal => SemanticOrientation::Horizontal,
                Orientation::Vertical => SemanticOrientation::Vertical,
            });
        });
        let orientation = state.orientation.clone();
        self.content
            .align_items(align_center())
            .flex_direction(&self.bindings.cell([orientation.dependency()], move || {
                match orientation.get_val() {
                    Orientation::Horizontal => flex_row(),
                    Orientation::Vertical => flex_column(),
                }
            }));
        Ok(())
    }
}

/// A semantic group inside a toolbar. Its disabled state does not remove the group from layout.
#[component(hierarchy:root {content},initialize:initialize)]
pub struct ToolbarGroup {
    #[child]
    pub root: Rect,
    #[child]
    pub content: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    scope: Option<navigation::Group>,
}

impl ToolbarGroup {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.scope = Some(navigation::Group::new(ctx, self.root.as_ref())?);
        self.root.semantic_role(SemanticRole::Group);
        Ok(())
    }

    pub fn configure(&mut self, disabled: &StateCell<bool>) {
        self.bindings.clear();
        self.scope.as_ref().unwrap().bind(disabled, &self.bindings);
    }
}

/// A standard shadcn Button taking part in its nearest Toolbar's keyboard order.
#[component(hierarchy:root,initialize:initialize)]
pub struct ToolbarButton {
    #[child]
    pub root: Button,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    item: Option<Item>,
    #[default(WidgetEventBindings::default())]
    navigation: WidgetEventBindings,
}

impl ToolbarButton {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.item = Some(Item::new(ctx, self.root.root.as_ref())?);
        Ok(())
    }

    /// A disabled toolbar button is focusable by default in Base. Pass false to remove it from
    /// keyboard navigation while disabled.
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ButtonProps<'_>,
        events: ButtonEvents,
        focusable_when_disabled: bool,
    ) -> gfx_ui::errors::Result<()> {
        let item = self.item.as_ref().unwrap();
        let own = props.disabled.cloned().unwrap_or_default();
        let inherited = item.disabled();
        let next_bindings = Bindings::default();
        let disabled = next_bindings.cell([own.dependency(), inherited.dependency()], move || {
            own.get_val() || inherited.get_val()
        });
        let result = self.root.configure_toolbar(
            ctx,
            theme,
            ButtonProps {
                disabled: Some(disabled.as_state()),
                ..props
            },
            events,
            focusable_when_disabled,
        );
        if let Err(error) = result {
            next_bindings.clear();
            return Err(error);
        }
        self.bindings.clear();
        // The outer lease owns the sources independently of Button's own reconfiguration.
        self.bindings.on_retire(move || next_bindings.clear());
        let root = self.root.root.as_mut();
        let mut navigation = ctx.replace_widget_event_bindings(root, &mut self.navigation)?;
        item.install_focus(&mut navigation, root);
        let item = item.clone();
        root.on_keyboard_input(&mut navigation, move |event, modifiers| {
            if let Some(target) = item.target(event, modifiers) {
                event.request_focus(target);
            }
            Ok(())
        });
        Ok(())
    }
}
