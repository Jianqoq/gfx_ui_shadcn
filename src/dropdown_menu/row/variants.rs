use super::{DropdownMenuItem, DropdownMenuItemEvents, DropdownMenuItemProps, Kind};
use crate::{
    bindings::Bindings,
    checkable::{ChangeDecision, CheckableEvents},
    dialog::PopoverHoverOptions,
    dropdown_menu::{DropdownMenuContext, DropdownMenuRadioContext},
    native_alias::native_alias,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildrenHandle,
    macros::{WidgetTrace, component},
    scene::scene_ctx::SceneCtx,
    var::StateCell,
};
use std::time::Duration;

#[derive(Clone, Default)]
pub struct DropdownMenuCheckboxState {
    pub checked: StateCell<bool>,
    controlled: bool,
}
impl DropdownMenuCheckboxState {
    pub fn new(checked: bool) -> Self {
        Self {
            checked: StateCell::new(checked),
            controlled: false,
        }
    }
    pub fn controlled(checked: StateCell<bool>) -> Self {
        Self {
            checked,
            controlled: true,
        }
    }
}

#[component(hierarchy:root)]
pub struct DropdownMenuCheckboxItem {
    #[child]
    root: DropdownMenuItem,
}
impl DropdownMenuCheckboxItem {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        menu: &DropdownMenuContext,
        props: DropdownMenuItemProps<'_>,
        state: &DropdownMenuCheckboxState,
        events: CheckableEvents,
    ) -> gfx_ui::errors::Result<()> {
        let state = state.clone();
        self.root.configure_kind(
            ctx,
            theme,
            menu,
            props,
            Kind::Checkbox(state.checked.clone()),
            DropdownMenuItemEvents::new(move |e| {
                let next = !state.checked.get_val();
                let revision = state.checked.revision();
                if let Some(handler) = &events.on_checked_change
                    && handler(next, e)? == ChangeDecision::Cancel
                {
                    return Ok(ChangeDecision::Cancel);
                }
                if !state.controlled && state.checked.revision() == revision {
                    state.checked.set_if_changed(next);
                }
                Ok(ChangeDecision::Accept)
            }),
        )
    }
    pub fn adornments(&self) -> DynChildrenHandle {
        self.root.adornments()
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct DropdownMenuRadioItem {
    #[child]
    root: DropdownMenuItem,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl DropdownMenuRadioItem {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure<T: Clone + PartialEq + 'static>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        group: &DropdownMenuRadioContext<T>,
        value: T,
        props: DropdownMenuItemProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let (menu, selection, group_disabled) = group.row(ctx)?;
        // Reject invalid input before retiring this row's selection binding.
        props.validate()?;
        self.bindings.clear();
        let disabled = if let Some(own) = props.disabled.cloned() {
            self.bindings
                .cell([own.dependency(), group_disabled.dependency()], move || {
                    own.get_val() || group_disabled.get_val()
                })
                .as_state()
                .clone()
        } else {
            group_disabled
        };
        let selected = value.clone();
        let checked = self.bindings.cell([selection.dependency()], move || {
            selection.get_ref().as_ref() == Some(&selected)
        });
        let group = group.clone();
        self.root.configure_kind(
            ctx,
            theme,
            &menu,
            DropdownMenuItemProps {
                disabled: Some(&disabled),
                ..props
            },
            Kind::Radio(checked.as_state().clone()),
            DropdownMenuItemEvents::new(move |e| group.select(value.clone(), e)),
        )
    }
    pub fn adornments(&self) -> DynChildrenHandle {
        self.root.adornments()
    }
}

#[derive(Clone, Copy)]
pub struct DropdownMenuSubTriggerOptions {
    pub hover_delay: Duration,
    pub close_delay: Duration,
}
impl Default for DropdownMenuSubTriggerOptions {
    fn default() -> Self {
        Self {
            hover_delay: Duration::from_millis(100),
            close_delay: Duration::ZERO,
        }
    }
}
/// A submenu anchor follows the real transformed row, including popup entry motion and scroll.
#[derive(WidgetTrace)]
pub struct DropdownMenuSubTrigger {
    #[widget_trace]
    inner: Box<DropdownMenuItem>,
    visible: bool,
}
impl DropdownMenuSubTrigger {
    fn build_trigger(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        Ok(Box::new(Self {
            inner: DropdownMenuItem::build(ctx)?,
            visible: true,
        }))
    }
    fn before(
        &mut self,
        ctx: &mut BuildContext,
        parent_visible: bool,
    ) -> gfx_ui::errors::Result<bool> {
        let visible = self.inner.before_compute_layout(ctx, parent_visible)?;
        self.visible = visible;
        if !visible {
            self.inner.geometry.set_if_changed(None);
        }
        Ok(visible)
    }
    fn projected(&mut self, _: &mut SceneCtx) -> gfx_ui::errors::Result<()> {
        if self.visible {
            let b = self.inner.get_base().world_bounds();
            self.inner.geometry.set_if_changed(Some(super::AnchorRect {
                x: b.x0,
                y: b.y0,
                width: b.width(),
                height: b.height(),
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
    #[allow(clippy::too_many_arguments)]
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        menu: &DropdownMenuContext,
        child: &DropdownMenuContext,
        props: DropdownMenuItemProps<'_>,
        options: DropdownMenuSubTriggerOptions,
        events: DropdownMenuItemEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.inner.configure_kind(
            ctx,
            theme,
            menu,
            props,
            Kind::Submenu {
                child: child.clone(),
                hover: PopoverHoverOptions {
                    enabled: true,
                    delay: options.hover_delay,
                    close_delay: options.close_delay,
                },
            },
            events,
        )
    }
    pub fn adornments(&self) -> DynChildrenHandle {
        self.inner.adornments()
    }
}
native_alias!([] DropdownMenuSubTrigger => DropdownMenuItem, build:Self::build_trigger,
    before:Self::before, hit:Self::hit, projected:Self::projected);
