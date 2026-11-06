mod accessory;
mod menu;
mod trigger;

pub use accessory::{SidebarActionProps, SidebarGroupAction, SidebarMenuAction};
pub use menu::{
    SidebarMenuButton, SidebarMenuButtonProps, SidebarMenuButtonSize, SidebarMenuButtonVariant,
    SidebarMenuLabel, SidebarMenuSubButton, SidebarMenuSubButtonProps, SidebarMenuSubButtonSize,
    SidebarTooltip,
};
pub use trigger::{SidebarRail, SidebarTrigger};

use crate::{bindings::Bindings, theme::Theme};
use gfx_ui::{motion::MotionPolicy, var::DerivedCell};
use std::time::Duration;

pub(super) fn transition(
    bindings: &Bindings,
    theme: &Theme,
    millis: u64,
) -> DerivedCell<MotionPolicy> {
    let policy = theme.motion.clone();
    bindings.cell([policy.dependency()], move || {
        if policy.get_val() == MotionPolicy::Instant {
            MotionPolicy::Instant
        } else {
            MotionPolicy::Animated(Duration::from_millis(millis))
        }
    })
}
