use gfx_ui_shadcn::{
    combobox::{
        Combobox, ComboboxEvents, ComboboxItem, ComboboxItemProps, ComboboxItemSurface,
        ComboboxItemWithRoot, ComboboxState,
    },
    gfx_ui::{
        build::{Opacitable, RenderCtx, Widget},
        elements::Rect,
        errors::Result,
        macros::component,
        testing::{layout_node_count, pointer_handler_counts, with_build_context},
    },
    theme::Theme,
};

#[test]
fn reconfiguring_an_option_preserves_its_caller_owned_handler() {
    with_build_context(|ctx| {
        let owner = Combobox::<String>::build(ctx).unwrap();
        let mut item = ComboboxItem::<String>::build(ctx).unwrap();
        owner
            .configure(
                ctx,
                &ComboboxState::new(None::<String>),
                ComboboxEvents::default(),
                None,
                None,
            )
            .unwrap();
        item.root.on_hovered_out(ctx, |_| Ok(()));
        for label in ["Apple", "Renamed Apple"] {
            item.configure(
                ctx,
                &Theme::default(),
                &owner.context(),
                ComboboxItemProps::new("apple".to_owned(), label),
            )
            .unwrap();
            assert_eq!(
                pointer_handler_counts(ctx, item.id()).hovered_out,
                2,
                "the caller and the current option each own one leave handler"
            );
        }
    });
}

#[component(hierarchy:root {other})]
struct SplitSurface {
    #[child]
    root: Rect,
    #[child]
    other: Rect,
}

impl Opacitable for SplitSurface {
    fn begin_opacity(&mut self, ctx: &mut RenderCtx<'_>) -> Result<bool> {
        self.root.begin_opacity(ctx)
    }

    fn end_opacity(&mut self, ctx: &mut RenderCtx<'_>) -> Result<()> {
        self.root.end_opacity(ctx)
    }
}

impl ComboboxItemSurface for SplitSurface {
    fn combobox_item_surface_mut(&mut self) -> &mut Rect {
        &mut self.other
    }
}

#[test]
fn an_option_rejects_a_paint_surface_with_a_different_identity() {
    with_build_context(|ctx| {
        let before = layout_node_count(ctx);
        assert!(ComboboxItemWithRoot::<SplitSurface>::build(ctx).is_err());
        assert_eq!(layout_node_count(ctx), before);
    });
}
