//! Theme font/foreground preserves outer metrics, authored controls and late native descendants.
use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{DynSlot, Rect, Text},
        layout::StyleExt,
        macros::component,
        testing::{settled_semantic_snapshot, with_build_context},
        text::TextStyle,
    },
    theme::Theme,
};
#[component(hierarchy:root {plain explicit dynamic})]
struct Surface {
    #[child]
    root: Rect,
    #[child]
    plain: Text,
    #[child]
    explicit: Text,
    #[child]
    dynamic: DynSlot,
}
fn frame(
    surface: &mut Surface,
    ctx: &mut BuildContext,
) -> gfx_ui_shadcn::gfx_ui::semantics::AutomationSnapshot {
    for _ in 0..3 {
        settled_semantic_snapshot(surface, ctx, (400.0, 300.0)).unwrap();
    }
    settled_semantic_snapshot(surface, ctx, (400.0, 300.0)).unwrap()
}
#[test]
fn theme_foreground_scope_preserves_outer_metrics_authored_controls_and_late_text() {
    with_build_context(|ctx| {
        let outer = Rect::build(ctx).unwrap();
        let mut surface = Surface::build(ctx).unwrap();
        surface
            .root
            .display(gfx_ui_shadcn::gfx_ui::lib::taffy::Display::Block);
        ctx.tree.add_child(outer.id(), surface.id()).unwrap();
        ctx.provide_text_style(
            outer.id(),
            TextStyle {
                font_size: Some(30.0),
                line_height: Some(44.0.into()),
                ..Default::default()
            },
        )
        .unwrap();
        surface.plain.text("Unstyled body text".to_owned());
        surface
            .explicit
            .text("Authored control".to_owned())
            .font_size(18.0)
            .line_height(27.0);
        frame(&mut surface, ctx);
        assert_eq!(surface.plain.get_font_size(), 30.0);
        let theme = Theme::default();
        theme.provide_text_style(ctx, surface.id()).unwrap();
        frame(&mut surface, ctx);
        assert_eq!(surface.plain.get_font_size(), 30.0);
        assert_eq!(surface.plain.get_line_height(), 44.0);
        assert_eq!(surface.explicit.get_font_size(), 18.0);
        assert_eq!(surface.explicit.get_line_height(), 27.0);
        surface
            .dynamic
            .handle()
            .set_with::<Text, _>(|body, _| {
                body.text("Late native body".to_owned())
                    .automation_id("late-themed-text");
                Ok(())
            })
            .unwrap();
        let snapshot = frame(&mut surface, ctx);
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("late-themed-text")
                .unwrap()
                .bounds
                .height,
            44.0
        );
        let id = surface.plain.id();
        theme.provide_text_style(ctx, surface.id()).unwrap();
        frame(&mut surface, ctx);
        assert_eq!(surface.plain.id(), id);
        assert_eq!(surface.plain.get_font_size(), 30.0);
        let stale = outer.id();
        ctx.remove(stale).unwrap();
        assert!(theme.provide_text_style(ctx, stale).is_err());
    });
}
