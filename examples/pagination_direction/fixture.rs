use gfx_ui_shadcn::{
    button::ButtonEvents,
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        Brush, Color,
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        text::TextStyle,
        var::{State, StateCell},
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    pagination::{
        Pagination, PaginationContent, PaginationDirectionProps, PaginationEllipsis,
        PaginationItem, PaginationLink, PaginationLinkProps, PaginationNext, PaginationPrevious,
    },
    theme::Theme,
};

#[component(hierarchy:root)]
pub struct Scene {
    #[child]
    root: DirectionProvider<LayoutDirectionProvider<Panel>>,
    #[default(StateCell::default())]
    keyboard: StateCell<Direction>,
    #[default(StateCell::default())]
    outer: StateCell<LayoutDirection>,
    #[default(StateCell::default())]
    navigation: StateCell<LayoutDirection>,
    #[default(State::default())]
    parent_foreground: State<TextStyle>,
    #[default(State::default())]
    local_foreground: State<TextStyle>,
}

#[component(hierarchy:root {navigation {list {first {previous} number {current} more {ellipsis} last {next}}}})]
pub struct Panel {
    #[child]
    pub root: Rect,
    #[child]
    pub navigation: LayoutDirectionProvider<Pagination>,
    #[child]
    pub list: PaginationContent,
    #[child]
    first: PaginationItem,
    #[child]
    pub previous: PaginationPrevious,
    #[child]
    number: PaginationItem,
    #[child]
    pub current: PaginationLink,
    #[child]
    more: PaginationItem,
    #[child]
    pub ellipsis: PaginationEllipsis,
    #[child]
    last: PaginationItem,
    #[child]
    pub next: PaginationNext,
}

pub fn apply_phase(
    phase: &str,
    keyboard: &StateCell<Direction>,
    outer: &StateCell<LayoutDirection>,
    navigation: &StateCell<LayoutDirection>,
) {
    keyboard.set(if phase == "context" {
        Direction::Rtl
    } else {
        Direction::Ltr
    });
    outer.set(if matches!(phase, "inherited" | "reset") {
        LayoutDirection::Rtl
    } else {
        LayoutDirection::Ltr
    });
    navigation.set(if phase == "inherited" {
        LayoutDirection::Rtl
    } else {
        LayoutDirection::Ltr
    });
}

impl Scene {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        logical: bool,
    ) -> anyhow::Result<()> {
        self.root.configure(ctx, Some(&self.keyboard))?;
        self.root.root.configure(ctx, &self.outer)?;
        let pane = &mut self.root.root.root;
        pane.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .flex_direction(flex_column())
            .color(theme.tokens.get_val().background);
        pane.navigation.configure(ctx, &self.navigation)?;
        pane.navigation.root.configure(None);
        pane.list.configure(theme, None);
        for item in [
            &mut pane.first,
            &mut pane.number,
            &mut pane.more,
            &mut pane.last,
        ] {
            item.configure();
        }
        pane.current.configure(
            ctx,
            theme,
            PaginationLinkProps {
                label: "2",
                is_active: Some(&StateCell::new(true)),
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        ctx.provide_text_style(pane.more.id(), &self.parent_foreground)?;
        ctx.provide_text_style(pane.ellipsis.id(), &self.local_foreground)?;
        pane.more.automation_id("pagination-more");
        pane.ellipsis.configure(theme)?;
        let props = PaginationDirectionProps::default();
        if logical {
            pane.previous.configure_with_logical_sides(
                ctx,
                theme,
                props,
                ButtonEvents::default(),
            )?;
            pane.next
                .configure_with_logical_sides(ctx, theme, props, ButtonEvents::default())?;
        } else {
            pane.previous
                .configure(ctx, theme, props, ButtonEvents::default())?;
            pane.next
                .configure(ctx, theme, props, ButtonEvents::default())?;
        }
        for (element, id) in [
            (&mut pane.previous.root.root.root, "previous"),
            (&mut pane.current.root.root, "current"),
            (&mut pane.next.root.root.root, "next"),
        ] {
            element.automation_id(id);
        }
        Ok(())
    }

    #[allow(dead_code)]
    pub fn panel(&self) -> &Panel {
        &self.root.root.root
    }

    #[allow(dead_code)]
    pub fn set_phase(&self, phase: &str) {
        apply_phase(phase, &self.keyboard, &self.outer, &self.navigation);
    }

    #[allow(dead_code)]
    pub fn register_commands(&self, ctx: &mut BuildContext) -> anyhow::Result<()> {
        for phase in ["inherited", "reset"] {
            let keyboard = self.keyboard.clone();
            let outer = self.outer.clone();
            let navigation = self.navigation.clone();
            let command = gfx_ui_shadcn::gfx_ui::Command::new(
                format!("pagination.{phase}"),
                phase,
                move |_| {
                    apply_phase(phase, &keyboard, &outer, &navigation);
                    Ok(())
                },
            );
            ctx.register_command(self.id(), &command)?;
        }
        let parent_ink = Color::rgb(215, 32, 91);
        let local_ink = Color::rgb(23, 121, 234);
        let new_parent_ink = Color::rgb(171, 72, 29);
        for (phase, parent, local) in [
            ("fallback", None, None),
            ("ancestor", Some(parent_ink), None),
            ("local", Some(parent_ink), Some(local_ink)),
            ("ancestor-changed", Some(new_parent_ink), Some(local_ink)),
            ("revealed", Some(new_parent_ink), None),
            ("restored", None, None),
        ] {
            let parent_foreground = self.parent_foreground.clone();
            let local_foreground = self.local_foreground.clone();
            let command = gfx_ui_shadcn::gfx_ui::Command::new(
                format!("pagination.color.{phase}"),
                phase,
                move |_| {
                    parent_foreground.set(TextStyle {
                        color: parent.map(Brush::Solid),
                        ..Default::default()
                    });
                    local_foreground.set(TextStyle {
                        color: local.map(Brush::Solid),
                        ..Default::default()
                    });
                    Ok(())
                },
            );
            ctx.register_command(self.id(), &command)?;
        }
        Ok(())
    }
}
