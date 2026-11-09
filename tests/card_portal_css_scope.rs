//! CSS scopes stop at a physical Portal; React DirectionProvider context remains logical.
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    card::{CardHeader, CardSectionProps},
    dialog::DialogPortal,
    direction::{Direction, DirectionProvider, DirectionReading, use_direction},
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::with_build_context,
        var::StateCell,
    },
    layout_direction::{
        LayoutDirection, LayoutDirectionProvider, LayoutDirectionReading, use_layout_direction,
    },
    theme::Theme,
};
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
struct Query {
    #[child]
    root: Rect,
    #[default(None)]
    context: Option<DirectionReading>,
    #[default(None)]
    layout: Option<LayoutDirectionReading>,
}
impl Query {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.context = Some(use_direction(ctx, self.root.as_ref())?);
        self.layout = Some(use_layout_direction(ctx, self.root.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.context.as_ref().unwrap().prepare(ctx)?;
        self.layout.as_ref().unwrap().prepare(ctx)
    }
}
#[component(hierarchy:root {header {portal}})]
struct Host {
    #[child]
    root: DirectionProvider<LayoutDirectionProvider<Rect>>,
    #[child]
    header: CardHeader,
    #[child]
    portal: DialogPortal<Query>,
}
fn host(ctx: &mut BuildContext) -> Box<Host> {
    let mut host = Host::build(ctx).unwrap();
    host.root
        .configure(ctx, Some(&StateCell::new(Direction::Rtl)))
        .unwrap();
    host.root.root.configure(ctx, LayoutDirection::Rtl).unwrap();
    host.root.root.root.width(px(900.)).height(px(600.));
    host.header
        .configure(ctx, &Theme::default(), CardSectionProps::default())
        .unwrap();
    host.header.width(px(320.)).height(px(60.));
    host.portal
        .configure_viewport(Some(&StateCell::new((900., 600.))));
    host
}
#[test]
fn portal_preserves_react_direction_context_without_inheriting_owners_css_direction() {
    with_build_context(|ctx| {
        let mut host = host(ctx);
        frames::idle(host.as_mut(), ctx, (900., 600.)).unwrap();
        assert_eq!(
            host.portal
                .content
                .context
                .as_ref()
                .unwrap()
                .source()
                .get_val(),
            Direction::Rtl
        );
        assert_eq!(
            host.portal
                .content
                .layout
                .as_ref()
                .unwrap()
                .source()
                .get_val(),
            None,
            "CSS layout direction crossed the Portal together with logical React context"
        );
    });
}
