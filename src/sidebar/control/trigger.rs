use super::super::{
    SidebarContext, SidebarPanelContext, SidebarSide,
    structure::{Branch, Kind, Part},
};
use crate::{
    bindings::Bindings,
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    dialog::WindowPortal,
    direction::{Direction, DirectionReading, use_direction},
    interaction::Control,
    label::LabelLink,
    theme::Theme,
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{Empty, Rect},
    input::CursorIcon,
    interaction::PointerEvents,
    layout::StyleExt,
    lib::taffy::LengthPercentageAuto,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    var::StateCell,
};

const PANEL_LEFT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/></svg>"#;
const PANEL_RIGHT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M15 3v18"/></svg>"#;

#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct SidebarTrigger {
    #[child]
    pub root: Button,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    direction: Option<DirectionReading>,
}
impl SidebarTrigger {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(
            ctx,
            self.root.root.as_ref(),
            Kind::Part,
            "sidebar-trigger",
        )?);
        self.direction = Some(use_direction(ctx, self.root.root.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &SidebarContext,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        context.validate(ctx)?;
        let context = context.clone();
        self.root.configure(
            ctx,
            theme,
            ButtonProps {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                leading_icon: Some(PANEL_LEFT),
                trailing_icon: Some(PANEL_RIGHT),
                label: "Toggle Sidebar",
                ..Default::default()
            },
            ButtonEvents::new(move |e| {
                if let Some(callback) = &events.on_activate {
                    callback(e)?;
                }
                context.toggle()
            }),
        )?;
        // The source's sr-only text supplies a content fallback when the button has no Label.
        self.root.label.visible(false);
        let b = self.part.as_ref().unwrap().bindings();
        b.clear();
        let direction = self.direction.as_ref().unwrap().source();
        let ltr = direction.clone();
        self.root
            .leading
            .visible(&b.cell([ltr.dependency()], move || ltr.get_val() == Direction::Ltr));
        self.root
            .trailing
            .visible(&b.cell([direction.dependency()], move || {
                direction.get_val() == Direction::Rtl
            }));
        Ok(())
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct SidebarRail {
    #[child]
    root: WindowPortal<RailView>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    part: Option<Part>,
    #[default(Control::default())]
    control: Control,
}
#[component(hierarchy:root {button {line}},prepare:prepare)]
struct RailView {
    #[child]
    root: Empty,
    #[child]
    button: Rect,
    #[child]
    line: Rect,
    #[default(StateCell::new(CursorIcon::WResize))]
    cursor: StateCell<CursorIcon>,
}
impl RailView {
    fn prepare(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let cursor = self.cursor.get_val();
        if self.button.get_base().get_cursor() != Some(cursor) {
            self.button.cursor_icon(cursor);
        }
        Ok(())
    }
}
impl SidebarRail {
    /// The hosted button. Its ID is the target for an explicit Label.
    pub fn button_mut(&mut self) -> &mut Rect {
        self.root.content.button.as_mut()
    }

    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let part = Part::new(
            ctx,
            self.root.content.button.as_ref(),
            Kind::Part,
            "sidebar-rail",
        )?;
        part.set_source_element(crate::data::SourceElement::Button);
        self.part = Some(part);
        self.root
            .content
            .root
            .set_pointer_events(PointerEvents::None);
        self.root
            .content
            .button
            .set_pointer_events(PointerEvents::Auto);
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        panel: &SidebarPanelContext,
    ) -> gfx_ui::errors::Result<()> {
        let layout = panel.validate(ctx)?;
        self.root.configure_viewport(Some(&layout.viewport));
        let b = &self.bindings;
        b.clear();
        let state = layout.state.clone();
        let viewport = layout.viewport.clone();
        let metrics = layout.metrics.clone();
        self.root.visible(&b.cell([state.dependency()], {
            let state = state.clone();
            move || state.get_val().branch == Branch::Desktop
        }));
        let view = &mut self.root.content;
        view.button.drop_events(ctx)?;
        // The rail uses an authored aria-label, even when a Label forwards its click.
        LabelLink::use_native_reference(ctx, view.button.as_mut(), true, true)?;
        view.button
            .position(absolute())
            .inset_top(px(0.0))
            .width(px(16.0))
            .height(pct(100.0))
            .semantic_role(SemanticRole::Button)
            .accessible_name("Toggle Sidebar")
            .inset_left(&b.cell(
                [
                    state.dependency(),
                    viewport.dependency(),
                    metrics.dependency(),
                ],
                {
                    let state = state.clone();
                    move || {
                        let m = metrics.get_val();
                        LengthPercentageAuto::length(
                            match state.get_val().side {
                                SidebarSide::Left => m.width - m.offset,
                                SidebarSide::Right => viewport.get_val().0 - m.width + m.offset,
                            } - 8.0,
                        )
                    }
                },
            ));
        self.control
            .install(view.button.as_mut(), ctx, b, &StateCell::new(false));
        let context = layout.context.clone();
        view.button.on_activated(ctx, move |_| context.toggle());
        let handle = view.button.interaction_handle();
        handle.set_activation_target(true);
        handle.set_focus_target(true);
        handle.set_tab_stop(false);
        let s = state.clone();
        let cursor = view.cursor.clone();
        b.watch(&s, move |state| {
            let west = (state.side == SidebarSide::Left) == state.open;
            cursor.set_if_changed(if west {
                CursorIcon::WResize
            } else {
                CursorIcon::EResize
            });
        });
        let (t, s, c) = (
            theme.tokens.clone(),
            state.clone(),
            self.control.state.clone(),
        );
        view.button.color(b.value(
            [t.dependency(), s.dependency(), c.dependency()],
            move || {
                Brush::Solid(if s.get_val().offcanvas() && c.get_val().hovered {
                    t.get_val().sidebar
                } else {
                    Color::TRANSPARENT
                })
            },
        ));
        let (t, c) = (theme.tokens.clone(), self.control.state.clone());
        view.line
            .position(absolute())
            .inset_top(px(0.0))
            .width(px(2.0))
            .height(pct(100.0))
            .inset_left(&b.cell([state.dependency()], move || {
                LengthPercentageAuto::length(if state.get_val().offcanvas() {
                    16.0
                } else {
                    8.0
                })
            }))
            .color(b.value([t.dependency(), c.dependency()], move || {
                Brush::Solid(if c.get_val().hovered {
                    t.get_val().sidebar_border
                } else {
                    Color::TRANSPARENT
                })
            }))
            .exclude_from_semantics();
        view.line.set_pointer_events(PointerEvents::None);
        Ok(())
    }
}
