//! Native shadcn Base Menubar with coordinated menu roots.
#[cfg(test)]
mod tests;
mod trigger;

pub use crate::dropdown_menu::{
    Align, AnchorRect, DropdownMenuButtonProps as MenubarButtonProps,
    DropdownMenuChangeEvent as MenubarChangeEvent, DropdownMenuChangeReason as MenubarChangeReason,
    DropdownMenuCheckboxItem as MenubarCheckboxItem,
    DropdownMenuCheckboxState as MenubarCheckboxState, DropdownMenuContent as MenubarContent,
    DropdownMenuContext as MenubarMenuContext, DropdownMenuEvents as MenubarMenuEvents,
    DropdownMenuFocus as MenubarFocus, DropdownMenuGroup as MenubarGroup,
    DropdownMenuItem as MenubarItem, DropdownMenuItemEvents as MenubarItemEvents,
    DropdownMenuItemProps as MenubarItemProps, DropdownMenuItemVariant as MenubarItemVariant,
    DropdownMenuRadioContext as MenubarRadioContext, DropdownMenuRadioEvents as MenubarRadioEvents,
    DropdownMenuRadioGroup as MenubarRadioGroup, DropdownMenuRadioItem as MenubarRadioItem,
    DropdownMenuRadioState as MenubarRadioState, DropdownMenuShortcut as MenubarShortcut,
    DropdownMenuState as MenubarMenuState, DropdownMenuStatus as MenubarStatus,
    DropdownMenuSub as MenubarSub, DropdownMenuSubContent as MenubarSubContent,
    DropdownMenuSubTrigger as MenubarSubTrigger,
    DropdownMenuSubTriggerOptions as MenubarSubTriggerOptions,
    DropdownMenuTriggerEvents as MenubarTriggerEvents, OffsetContext, OffsetSize, Placement,
    Position, PositionOffsets, Side,
    bar::{MenubarContext, MenubarState},
};
pub use crate::separator::Orientation;
pub type MenubarPortal<W = gfx_ui::elements::DynChildren> = crate::dialog::DialogPortal<W, Menubar>;
impl crate::dialog::PortalSlot for Menubar {
    const SLOT: Option<&'static str> = Some("menubar-portal");
}
pub use trigger::{MenubarButton, MenubarTrigger, MenubarTriggerOptions};

use crate::{
    bindings::Bindings,
    data::{Attributes, Provider},
    dialog::DialogModal,
    direction::{Direction, DirectionReading, use_direction},
    dropdown_menu::{
        DropdownMenu, DropdownMenuLabel, DropdownMenuProps, DropdownMenuSeparator, bar::Bar,
    },
    style::Style,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynChildren, DynChildrenHandle, Rect},
    layout::StyleExt,
    lib::taffy::{Dimension, FlexDirection, LengthPercentage},
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths, RectShadow},
    semantics::{SemanticOrientation, SemanticRole},
    var::StateCell,
};
use std::rc::Rc;

#[derive(Clone, Copy)]
pub struct MenubarProps<'a> {
    pub accessible_name: Option<&'a str>,
    pub loop_focus: bool,
    /// CSS-like layout direction is independent of DirectionProvider's keyboard direction.
    pub layout_direction: Option<&'a StateCell<Direction>>,
}
impl Default for MenubarProps<'_> {
    fn default() -> Self {
        Self {
            accessible_name: None,
            loop_focus: true,
            layout_direction: None,
        }
    }
}

#[component(hierarchy:root {body}, initialize:initialize, prepare:prepare)]
pub struct Menubar<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: Rect,
    #[child]
    body: W,
    #[default(None)]
    model: Option<Rc<Bar>>,
    #[default(None)]
    direction: Option<DirectionReading>,
    #[default(None)]
    data: Option<Provider>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: Widget + StyleExt + 'static> Menubar<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.data = Some(Provider::new(ctx, self.root.as_ref())?);
        let direction = use_direction(ctx, self.root.as_ref())?;
        self.model = Some(Bar::new(ctx, self.root.as_ref(), direction.source())?);
        self.direction = Some(direction);
        self.root
            .color(Color::TRANSPARENT)
            .semantic_role(SemanticRole::MenuBar)
            .align_items(align_center())
            .width(Dimension::fit_content())
            .border_widths(BorderWidths::all(1.0));
        self.body
            .flex_direction(flex_row())
            .align_items(align_center());
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)?;
        self.model.as_ref().unwrap().prepare(ctx)
    }

    pub fn context(&self) -> MenubarContext {
        self.model.as_ref().unwrap().context()
    }

    pub fn body_mut(&mut self) -> &mut Box<W> {
        &mut self.body
    }

    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        state: &MenubarState,
        props: MenubarProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let model = self.model.as_ref().unwrap();
        model.configure(ctx, &self.bindings, state, props.loop_focus)?;
        let b = &self.bindings;
        let semantics = self.root.semantics_handle();
        b.watch(&model.orientation, move |orientation| {
            semantics.set_orientation(match orientation {
                Orientation::Horizontal => SemanticOrientation::Horizontal,
                Orientation::Vertical => SemanticOrientation::Vertical,
            });
        });
        let (orientation, modal, open) = (
            model.orientation.clone(),
            model.modal.clone(),
            model.submenu_open.clone(),
        );
        let attributes = b.value(
            [
                orientation.dependency(),
                modal.dependency(),
                open.dependency(),
            ],
            move || {
                let orientation = match orientation.get_val() {
                    Orientation::Horizontal => "horizontal",
                    Orientation::Vertical => "vertical",
                };
                let mut attrs = Attributes::default()
                    .with("slot", "menubar")
                    .with("orientation", orientation);
                if modal.get_val() == DialogModal::Modal {
                    attrs = attrs.with("modal", "");
                }
                if open.get_val() {
                    attrs = attrs.with("has-submenu-open", "");
                }
                attrs
            },
        );
        self.data
            .as_ref()
            .unwrap()
            .bind(ctx, attributes.as_state())?;
        self.root
            .accessible_name(props.accessible_name.unwrap_or_default().to_owned());
        let style = theme.style.clone();
        self.root.height(&b.cell([style.dependency()], move || {
            Dimension::length(if style.get_val() == Style::Nova {
                32.0
            } else {
                36.0
            })
        }));
        let style = theme.style.clone();
        self.root.pad(&b.cell([style.dependency()], move || {
            LengthPercentage::length(if style.get_val() == Style::Nova {
                3.0
            } else {
                4.0
            })
        }));
        let style = theme.style.clone();
        self.body.gap(&b.cell([style.dependency()], move || {
            LengthPercentage::length(if style.get_val() == Style::Nova {
                2.0
            } else {
                4.0
            })
        }));
        let layout = props.layout_direction.cloned().unwrap_or_default();
        self.body
            .flex_direction(&b.cell([layout.dependency()], move || {
                if layout.get_val() == Direction::Rtl {
                    FlexDirection::RowReverse
                } else {
                    flex_row()
                }
            }));
        let (tokens, style) = (theme.tokens.clone(), theme.style.clone());
        self.root
            .border_radius(&b.cell([tokens.dependency(), style.dependency()], move || {
                BorderRadius::all(
                    tokens.get_val().radius
                        * if style.get_val() == Style::Nova {
                            1.0
                        } else {
                            0.8
                        },
                )
            }));
        let tokens = theme.tokens.clone();
        self.root
            .border_color(b.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().border)
            }));
        let style = theme.style.clone();
        self.root.shadow(
            RectShadow::new(0.0, 1.0, 1.0).outer(),
            b.value([style.dependency()], move || {
                Brush::Solid(if style.get_val() == Style::Vega {
                    alpha(Color::BLACK, 0.05)
                } else {
                    Color::TRANSPARENT
                })
            }),
        );
        Ok(())
    }
}
impl Menubar<DynChildren> {
    pub fn body(&self) -> DynChildrenHandle {
        self.body.handle()
    }
}

#[derive(Clone)]
pub struct MenubarMenuProps<'a> {
    pub menu: DropdownMenuProps<'a>,
    pub disabled: Option<&'a StateCell<bool>>,
}
impl Default for MenubarMenuProps<'_> {
    fn default() -> Self {
        Self {
            menu: DropdownMenuProps {
                position: Position {
                    side: Side::Bottom,
                    align: Align::Start,
                    side_offset: 8.0,
                    align_offset: -4.0,
                },
                ..Default::default()
            },
            disabled: None,
        }
    }
}

#[component(hierarchy:root)]
pub struct MenubarMenu {
    #[child]
    root: DropdownMenu,
}
impl MenubarMenu {
    pub fn context(&self) -> MenubarMenuContext {
        self.root.context()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn configure<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        bar: &MenubarContext,
        state: &MenubarMenuState,
        props: MenubarMenuProps<'_>,
        events: MenubarMenuEvents,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<MenubarContent<C>>,
                &mut BuildContext<'a>,
                &MenubarMenuContext,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        self.root.configure_bar(
            ctx,
            theme,
            state,
            props.menu,
            events,
            bar,
            props.disabled,
            factory,
        )
    }
}

#[component(hierarchy:root)]
pub struct MenubarLabel {
    #[child]
    pub root: DropdownMenuLabel,
}
impl MenubarLabel {
    pub fn configure(&mut self, theme: &Theme, text: &str, inset: bool) {
        self.root.configure(theme, text, inset);
        self.root.label.font_size(14.0).line_height(20.0);
    }
}

#[component(hierarchy:root, initialize:initialize)]
pub struct MenubarSeparator {
    #[child]
    pub root: DropdownMenuSeparator,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl MenubarSeparator {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }

    pub fn configure(&mut self, theme: &Theme, bar: &MenubarContext) -> anyhow::Result<()> {
        let glass = bar
            .model()
            .ok_or_else(|| anyhow::anyhow!("Menubar has retired"))?
            .translucent
            .clone();
        self.bindings.clear();
        let tokens = theme.tokens.clone();
        self.root.root.color(self.bindings.value(
            [tokens.dependency(), glass.dependency()],
            move || {
                let tokens = tokens.get_val();
                Brush::Solid(if glass.get_val() {
                    alpha(tokens.foreground, 0.05)
                } else {
                    tokens.border
                })
            },
        ));
        Ok(())
    }
}
