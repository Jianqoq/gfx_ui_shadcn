//! Native shadcn Sidebar, with separate desktop and mobile disclosure state.
mod control;
mod model;
mod panel;
mod parts;
mod structure;

pub use control::{
    SidebarActionProps, SidebarGroupAction, SidebarMenuAction, SidebarMenuButton,
    SidebarMenuButtonProps, SidebarMenuButtonSize, SidebarMenuButtonVariant, SidebarMenuLabel,
    SidebarMenuSubButton, SidebarMenuSubButtonProps, SidebarMenuSubButtonSize, SidebarRail,
    SidebarTooltip, SidebarTrigger,
};
pub use model::{
    SidebarContext, SidebarOpenHandler, SidebarProvider, SidebarProviderEvents,
    SidebarProviderProps, SidebarReading, use_sidebar,
};
pub use panel::{
    Sidebar, SidebarCollapsible, SidebarPanelContext, SidebarProps, SidebarSide, SidebarVariant,
};
pub use parts::{
    SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupContent, SidebarGroupLabel,
    SidebarHeader, SidebarInput, SidebarInset, SidebarMenu, SidebarMenuBadge, SidebarMenuItem,
    SidebarMenuSkeleton, SidebarMenuSub, SidebarMenuSubItem, SidebarSeparator,
};

#[cfg(test)]
mod tests;
