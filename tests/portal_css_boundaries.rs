//! Actual public Portal constructors establish physical CSS scopes before first preparation.
use gfx_ui_shadcn::{
    combobox::ComboboxContent,
    dialog::DialogPortal,
    dropdown_menu::DropdownMenuContent,
    field::{FieldSet, GroupKind},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        ids::ElementId,
        testing::with_build_context,
        var::StateCell,
    },
    hover_card::HoverCardContent,
    input::{Input, InputEvents, InputProps, InputState},
    layout_direction::{LayoutDirection, LayoutDirectionProvider, use_layout_direction},
    navigation_menu::NavigationMenuPositioner,
    popover::PopoverContent,
    select::SelectContent,
    theme::Theme,
    tooltip::TooltipContent,
};
fn verify(ctx: &mut BuildContext, portal: ElementId, content: &impl Widget) {
    let roots: Vec<_> = ctx
        .tree
        .node(content.id())
        .unwrap()
        .ancestors()
        .take_while(|node| node.id() != portal)
        .filter(|node| ctx.tree.is_window_layout_root(node.id()))
        .map(|node| node.id())
        .collect();
    assert_eq!(
        roots.len(),
        1,
        "a public Portal lacks its real physical surface root"
    );
    assert!(
        ctx.tree.parent(roots[0]).unwrap().is_some(),
        "physical layout must preserve logical native ownership"
    );
    let mut outside = LayoutDirectionProvider::<FieldSet>::build(ctx).unwrap();
    outside.configure(ctx, LayoutDirection::Rtl).unwrap();
    let theme = Theme::default();
    ctx.provide_window_text_style(gfx_ui_shadcn::gfx_ui::text::TextStyle {
        font_size: Some(14.),
        ..Default::default()
    })
    .unwrap();
    ctx.provide_text_style(
        outside.id(),
        gfx_ui_shadcn::gfx_ui::text::TextStyle {
            font_size: Some(24.),
            ..Default::default()
        },
    )
    .unwrap();
    outside
        .root
        .configure(&theme, Some(&StateCell::new(true)), GroupKind::Default);
    ctx.tree
        .set_children(outside.root.content.id(), &[portal])
        .unwrap();
    let physical_text = ctx
        .text_style_reader(
            content.id(),
            gfx_ui_shadcn::gfx_ui::text::TextStyleScope::Ancestors,
        )
        .unwrap();
    assert_eq!(
        physical_text.source().get_ref().font_size,
        Some(14.),
        "a real source Portal inherited its logical owner's font"
    );
    let css = use_layout_direction(ctx, content).unwrap();
    css.prepare(ctx).unwrap();
    let mut input = Input::build(ctx).unwrap();
    input
        .configure(
            ctx,
            &theme,
            &InputState::new(""),
            InputProps::default(),
            InputEvents::default(),
        )
        .unwrap();
    let mut children = ctx.tree.children(content.id()).unwrap();
    children.push(input.id());
    ctx.tree.set_children(content.id(), &children).unwrap();
    input.before_compute_layout(ctx, true).unwrap();
    assert_eq!(
        (
            css.source().get_val(),
            !input.root.interaction_handle().is_enabled()
        ),
        (None, false),
        "a real source Portal inherited its logical owner's CSS direction or native FieldSet disability"
    );
}
macro_rules! portal_case {
    ($name:ident, $portal:ident: $ty:ty, $content:expr) => {
        #[test]
        fn $name() {
            with_build_context(|ctx| {
                let mut $portal = <$ty>::build(ctx).unwrap();
                let owner = $portal.id();
                verify(ctx, owner, $content);
            });
        }
    };
}
portal_case!(dialog, p: DialogPortal<Rect>, p.content.as_mut());
portal_case!(popover, p: PopoverContent<Rect>, p.body_mut().as_ref());
portal_case!(hover_card, p: HoverCardContent<Rect>, p.body_mut().as_ref());
portal_case!(select, p: SelectContent<String, Rect>, p.body_mut().as_ref());
portal_case!(tooltip, p: TooltipContent<Rect>, p.body_mut().as_ref());
portal_case!(combobox, p: ComboboxContent<String, Rect>, p.body_mut().as_ref());
portal_case!(dropdown_menu, p: DropdownMenuContent<Rect>, p.body_mut().as_ref());
portal_case!(navigation_menu, p: NavigationMenuPositioner, p.surface_mut());
