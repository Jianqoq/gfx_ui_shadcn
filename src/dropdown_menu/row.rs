mod attributes;
mod paint;
#[cfg(test)]
mod tests;
mod variants;
pub use variants::*;

use super::{
    AnchorRect, DropdownMenuContext,
    model::{EntryFocus, Row},
    parts::ShortcutHighlight,
};
use crate::{
    bindings::Bindings,
    checkable::ChangeDecision,
    dialog::{DialogActionEvents, DialogChangeReason, PopoverHoverOptions},
    owner::Owner,
    scoped,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetEventBindings},
    elements::{DynChildren, DynChildrenHandle, Rect, Svg, SvgDocument, Text},
    interaction::component_event::ActivationSource,
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::{SemanticPopup, SemanticRole},
    text::{TextWeight, TextWrap},
    var::StateCell,
};
use std::rc::Rc;

pub type DropdownMenuItemEvents = DialogActionEvents;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DropdownMenuItemVariant {
    #[default]
    Default,
    Destructive,
}
#[derive(Clone)]
pub struct DropdownMenuItemProps<'a> {
    pub label: &'a str,
    /// Optional replacement for the visible label in prefix search.
    pub search_text: Option<&'a str>,
    pub disabled: Option<&'a StateCell<bool>>,
    pub icon: Option<SvgDocument>,
    pub inset: bool,
    pub variant: DropdownMenuItemVariant,
    pub close_on_click: Option<bool>,
}
impl<'a> DropdownMenuItemProps<'a> {
    fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(!self.label.trim().is_empty(), "Menu item requires a label");
        Ok(())
    }
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            search_text: None,
            disabled: None,
            icon: None,
            inset: false,
            variant: DropdownMenuItemVariant::Default,
            close_on_click: None,
        }
    }
}

enum Kind {
    Item,
    Checkbox(StateCell<bool>),
    Radio(StateCell<bool>),
    Submenu {
        child: DropdownMenuContext,
        hover: PopoverHoverOptions,
    },
}
impl Kind {
    fn role(&self) -> SemanticRole {
        match self {
            Self::Checkbox(_) => SemanticRole::MenuItemCheckbox,
            Self::Radio(_) => SemanticRole::MenuItemRadio,
            _ => SemanticRole::MenuItem,
        }
    }
    fn checked(&self) -> Option<&StateCell<bool>> {
        match self {
            Self::Checkbox(value) | Self::Radio(value) => Some(value),
            _ => None,
        }
    }
}

// Lucide Check and ChevronRight, pinned 0.474.0. ISC notice: assets/ISC-Lucide.txt.
const CHECK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#;
const RIGHT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#;
const LEFT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6"/></svg>"#;

#[component(hierarchy:root {icon label adornments indicator reversed},initialize:initialize,prepare:prepare)]
pub struct DropdownMenuItem {
    #[child]
    #[opacity]
    root: Rect,
    #[child]
    icon: Svg,
    #[child]
    label: Text,
    #[child]
    adornments: DynChildren,
    #[child]
    indicator: Svg,
    #[child]
    reversed: Svg,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    owner: Option<Owner>,
    #[default(None)]
    shortcut: Option<scoped::Provider<ShortcutHighlight>>,
    #[default(None)]
    source: Option<crate::data::Provider>,
    #[default(WidgetEventBindings::default())]
    events: WidgetEventBindings,
    #[default(StateCell::new(false))]
    focused: StateCell<bool>,
    #[default(StateCell::new(None))]
    geometry: StateCell<Option<AnchorRect>>,
}
impl DropdownMenuItem {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Menu item")?);
        self.shortcut = Some(scoped::Provider::new(ctx, self.root.as_ref())?);
        self.source = Some(crate::data::Provider::new(ctx, self.root.as_ref())?);
        self.root
            .flex_direction(flex_row())
            .align_items(align_center())
            .flex_shrink(0.0);
        self.root.interaction_handle().set_focus_target(true);
        self.root.interaction_handle().set_tab_stop(false);
        self.label
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .weight(TextWeight::NORMAL)
            .wrap(TextWrap::None);
        self.adornments
            .flex_direction(flex_row())
            .align_items(align_center())
            .margin_left(auto());
        for icon in [&mut self.icon, &mut self.indicator, &mut self.reversed] {
            icon.width(px(16.0)).height(px(16.0)).flex_shrink(0.0);
            icon.semantics_handle().set_excluded(true);
        }
        self.reversed.data(LEFT)?;
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        self.shortcut.as_ref().unwrap().prepare(ctx)
    }
    pub fn adornments(&self) -> DynChildrenHandle {
        self.adornments.handle()
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        menu: &DropdownMenuContext,
        props: DropdownMenuItemProps<'_>,
        events: DropdownMenuItemEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_kind(ctx, theme, menu, props, Kind::Item, events)
    }
    fn configure_kind(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        menu: &DropdownMenuContext,
        props: DropdownMenuItemProps<'_>,
        kind: Kind,
        events: DropdownMenuItemEvents,
    ) -> gfx_ui::errors::Result<()> {
        let model = menu.validate(ctx)?;
        self.owner.as_ref().unwrap().validate(ctx)?;
        props.validate()?;
        if let Kind::Submenu { child, hover } = &kind {
            hover.validate()?;
            let child_model = child.validate(ctx)?;
            if !child_model
                .parent
                .borrow()
                .as_ref()
                .and_then(DropdownMenuContext::model)
                .is_some_and(|parent| Rc::ptr_eq(&parent, &model))
            {
                return Err(anyhow::anyhow!(
                    "Submenu trigger must be inside the submenu's parent menu"
                )
                .into());
            }
        }
        self.bindings.clear();
        let id = self.id();
        let disabled = props.disabled.cloned().unwrap_or_default();
        let recipe = model.recipe.get();
        let effective_disabled = if recipe != super::model::MenuRecipe::Dropdown {
            let (own, root) = (disabled.clone(), model.disabled.clone());
            self.bindings
                .cell([own.dependency(), root.dependency()], move || {
                    own.get_val() || root.get_val()
                })
                .as_state()
                .clone()
        } else {
            disabled.clone()
        };
        let expanded = StateCell::new(false);
        let interaction = self.root.interaction_handle();
        self.bindings.watch(&effective_disabled, move |disabled| {
            // Disabled items stay in arrow-key navigation. Suppress activation at
            // the target so a caller's own handlers cannot run on a disabled row.
            interaction.set_activation_target(!disabled);
            interaction.set_activation_keys(if disabled {
                gfx_ui::interaction::ActivationKeys::None
            } else {
                gfx_ui::interaction::ActivationKeys::EnterAndSpace
            });
            interaction.set_pointer_events(if disabled {
                gfx_ui::interaction::PointerEvents::None
            } else {
                gfx_ui::interaction::PointerEvents::Inherit
            });
        });
        self.root
            .semantic_role(kind.role())
            .accessible_name(props.label.to_owned())
            .semantic_disabled(&effective_disabled);
        if let Some(checked) = kind.checked() {
            self.root.semantic_checked(checked);
            self.indicator.data(CHECK)?;
        }
        let (child, hover) = if let Kind::Submenu { child, hover } = &kind {
            let link = self.bind_submenu(ctx, child, *hover, &effective_disabled, &expanded)?;
            (Some(child.clone()), Some(link))
        } else {
            (None, None)
        };
        self.bind_attributes(ctx, recipe, &kind, &props, &disabled, &expanded)?;
        self.paint(
            ctx,
            theme,
            &props,
            &kind,
            &disabled,
            &expanded,
            &model.direction,
            recipe,
            model
                .bar
                .borrow()
                .as_ref()
                .and_then(super::bar::MenubarContext::model)
                .map(|bar| bar.translucent.clone()),
        )?;
        model.register(
            Row {
                id,
                label: props.search_text.unwrap_or(props.label).to_owned(),
                disabled: disabled.clone(),
                child: child.clone(),
            },
            &self.bindings,
        );
        // Replacing all root events erased authored callbacks. Keep this row's
        // navigation, hover and action together in their own replaceable binding.
        let mut registration =
            ctx.replace_widget_event_bindings(self.root.as_ref(), &mut self.events)?;
        if let Some(link) = hover {
            let enter = link.clone();
            self.root
                .on_hovered(&mut registration, move |e| enter.enter(e.pointer()));
            self.root
                .on_hovered_out(&mut registration, move |e| link.leave(e.pointer()));
        }
        let focused = self.focused.clone();
        let interaction = self.root.interaction_handle();
        let context_style = recipe == super::model::MenuRecipe::Context;
        self.root.on_focused(&mut registration, move |_| {
            focused.set_if_changed(true);
            if context_style {
                interaction.set_tab_stop(true);
            }
            Ok(())
        });
        let focused = self.focused.clone();
        let interaction = self.root.interaction_handle();
        self.root.on_blurred(&mut registration, move |_| {
            focused.set_if_changed(false);
            if context_style {
                interaction.set_tab_stop(false);
            }
            Ok(())
        });
        let owner = menu.clone();
        let unavailable = disabled.clone();
        self.root.on_mouse_move(&mut registration, move |e| {
            if !unavailable.get_val()
                && let Some(model) = owner.model()
                && model.dialog.is_open()
                && !model.disabled.get_val()
                && model.behavior.get().highlight_on_hover
                && !e.is_focused(id)
            {
                e.request_focus_with_visibility(id, false);
            }
            Ok(())
        });
        let owner = menu.clone();
        self.root
            .on_keyboard_input(&mut registration, move |e, modifiers| {
                if e.is_focused(id)
                    && let Some(model) = owner.model()
                {
                    model.keyboard(e, modifiers, Some(id))?;
                }
                Ok(())
            });
        let close = props.close_on_click.unwrap_or(matches!(kind, Kind::Item));
        // A checkbox/radio callback vetoes the proposed value only. Authored
        // prevent_component_action skips both the proposal and close policy.
        let checkable = kind.checked().is_some();
        let menu = menu.clone();
        registration.set_component_action(move |e| {
            let Some(model) = menu.model() else {
                return Ok(());
            };
            if disabled.get_val() || model.disabled.get_val() || !model.dialog.is_open() {
                return Ok(());
            }
            if let Some(handler) = &events.on_activate
                && handler(e)? == ChangeDecision::Cancel
                && !checkable
            {
                return Ok(());
            }
            if disabled.get_val() || model.disabled.get_val() || !model.dialog.is_open() {
                return Ok(());
            }
            if let Some(child) = child.as_ref().and_then(DropdownMenuContext::model) {
                let source = e.event.source;
                if source == ActivationSource::Keyboard {
                    child.open_at(id, EntryFocus::First)?;
                } else if !child.dialog.is_open() {
                    child.dialog.request_change(
                        true,
                        DialogChangeReason::TriggerPress,
                        Some(id),
                        Some(source),
                    )?;
                }
            } else if close {
                model.close_hierarchy(e.event.source)?;
            }
            Ok(())
        });
        Ok(())
    }
    fn bind_submenu(
        &mut self,
        ctx: &mut BuildContext,
        child: &DropdownMenuContext,
        hover: PopoverHoverOptions,
        disabled: &StateCell<bool>,
        expanded: &StateCell<bool>,
    ) -> gfx_ui::errors::Result<crate::dialog::HoverLink<()>> {
        let submenu = child.validate(ctx)?;
        let id = self.id();
        submenu.dialog.register_action_trigger(
            ctx,
            id,
            disabled.clone(),
            expanded.clone(),
            &self.bindings,
        )?;
        submenu
            .dialog
            .register_anchor(ctx, id, &self.geometry, None, &self.bindings)?;
        let hover_link =
            submenu
                .dialog
                .register_hover(ctx, id, &StateCell::new(hover), &self.bindings)?;
        self.root
            .semantic_has_popup(SemanticPopup::Menu)
            .semantic_expanded(expanded);
        self.indicator.data(RIGHT)?;
        Ok(hover_link)
    }
}
