//! Standalone Content geometry evidence; Root, Provider and Trigger input are a separate gate.
use gfx_ui_shadcn::{
    button::ButtonEvents,
    dialog::{DialogAction, DialogActionState, DialogButton, DialogButtonProps},
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        props::BorderRadius,
        text::TextStyle,
        var::StateCell,
    },
    style::Style,
    theme::{FONT_FAMILY, Mode, Theme},
    tooltip::*,
};
#[component(hierarchy:root)]
pub struct Scene {
    #[child]
    pub root: DirectionProvider<gfx_ui::elements::DynChildren>,
}
#[component(hierarchy:root {trigger content})]
struct Row {
    #[child]
    root: Rect,
    #[child]
    trigger: DialogButton,
    #[child]
    content: TooltipContent<Text>,
}
pub const SIDES: [(Side, &str); 6] = [
    (Side::Top, "top"),
    (Side::Bottom, "bottom"),
    (Side::Left, "left"),
    (Side::Right, "right"),
    (Side::InlineStart, "inline-start"),
    (Side::InlineEnd, "inline-end"),
];
impl Scene {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        style: Style,
        mode: Mode,
        rtl: bool,
        flow: Direction,
    ) -> gfx_ui::errors::Result<()> {
        let theme = Theme::new(mode, style);
        self.root.configure(
            ctx,
            Some(&StateCell::new(if rtl {
                Direction::Rtl
            } else {
                Direction::Ltr
            })),
        )?;
        self.root.width(pct(100.0)).height(pct(100.0));
        self.root.root.surface_mut().color(
            theme
                .tokens
                .map_state(|t| gfx_ui::Brush::Solid(t.background)),
        );
        // This declaration represents the physical document body, including its Portals.
        ctx.provide_window_text_style(theme.tokens.map_state(|t| TextStyle {
            family: Some(FONT_FAMILY),
            font_size: Some(14.0),
            line_height: Some(20.0.into()),
            color: Some(gfx_ui::Brush::Solid(t.foreground)),
            ..Default::default()
        }))?;
        for (i, (side, name)) in SIDES.into_iter().enumerate() {
            for (j, (align, align_name)) in [
                (Align::Start, "start"),
                (Align::Center, "center"),
                (Align::End, "end"),
            ]
            .into_iter()
            .enumerate()
            {
                let theme = theme.clone();
                self.root
                    .root
                    .handle()
                    .push_with(move |row: &mut Box<Row>, ctx| {
                        let x = 60.0 + j as f32 * 180.0;
                        let y = 80.0 + i as f32 * 115.0;
                        let id = format!("{name}-{align_name}");
                        row.root
                            .position(absolute())
                            .inset_left(px(x))
                            .inset_top(px(y))
                            .width(px(100.0))
                            .height(px(32.0));
                        row.trigger.configure_action(
                            ctx,
                            &theme,
                            DialogButtonProps {
                                label: "Trigger",
                                ..Default::default()
                            },
                            DialogActionState {
                                disabled: &StateCell::new(false),
                                expanded: None,
                                has_popup: false,
                            },
                            ButtonEvents::default(),
                        )?;
                        row.trigger
                            .width(px(100.0))
                            .height(px(32.0))
                            .automation_id(format!("{id}-trigger"));
                        row.trigger
                            .root
                            .border_radius(BorderRadius::all(8.0))
                            .color(
                                theme
                                    .tokens
                                    .map_state(|t| gfx_ui::Brush::Solid(t.secondary)),
                            );
                        row.trigger.root.justify_content(justify_center());
                        // These are the fixture's authored CSS anchor bounds, also checked in every native capture.
                        let anchor = StateCell::new(Some(AnchorRect {
                            x: x.into(),
                            y: y.into(),
                            width: 100.0,
                            height: 32.0,
                        }));
                        row.content.configure(
                            ctx,
                            &theme,
                            TooltipContentProps {
                                layout_direction: Some(&StateCell::new(flow)),
                                position: Position {
                                    side,
                                    align,
                                    ..Default::default()
                                },
                                ..TooltipContentProps::new(&anchor)
                            },
                        )?;
                        row.content.inner.popup.automation_id(format!("{id}-popup"));
                        row.content
                            .body_mut()
                            .text("Tooltip".to_owned())
                            .automation_id(format!("{id}-text"));
                        row.content
                            .inner
                            .arrow
                            .automation_id(format!("{id}-popup-arrow"));
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
            }
        }
        Ok(())
    }
}
