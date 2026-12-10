#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    command::{
        Command, CommandEvents, CommandGroup, CommandGroupProps, CommandInput, CommandInputEvents,
        CommandItem, CommandItemProps, CommandList, CommandProps, CommandShortcut, CommandState,
    },
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        ids::ElementId,
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::with_build_context,
        var::StateCell,
    },
    input::InputProps,
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};

#[component(hierarchy:root {shortcut})]
struct NoteBody {
    #[child]
    root: Rect,
    #[child]
    shortcut: CommandShortcut,
}

#[component(hierarchy:root {note profile})]
struct Rows {
    #[child]
    root: Rect,
    #[child]
    note: CommandItem<NoteBody>,
    #[child]
    profile: LayoutDirectionProvider<CommandItem>,
}

#[component(hierarchy:root {input list})]
struct Palette {
    #[child]
    root: Rect,
    #[child]
    input: CommandInput,
    #[child]
    list: CommandList<CommandGroup<Rows>>,
}

fn x(ctx: &BuildContext, id: ElementId) -> f32 {
    ctx.tree
        .node(id)
        .unwrap()
        .ancestors()
        .map(|node| node.location_in_parent().x)
        .sum()
}

fn right(ctx: &BuildContext, id: ElementId) -> f32 {
    x(ctx, id) + ctx.tree.size(id).unwrap().0
}

fn near(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 0.05, "{actual} != {expected}");
}

#[test]
fn command_follows_live_inline_direction_with_the_pinned_physical_margins() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let theme = Theme::new(Mode::Light, style);
            let mut scene = LayoutDirectionProvider::<Command<Palette>>::build(ctx).unwrap();
            let direction = StateCell::new(LayoutDirection::Ltr);
            let local_direction = StateCell::new(LayoutDirection::Ltr);
            scene.configure(ctx, &direction).unwrap();
            scene.width(px(400.));
            let state = CommandState::default();
            let command = scene.root.as_mut();
            command
                .configure(
                    ctx,
                    &theme,
                    &state,
                    CommandProps::default(),
                    CommandEvents::default(),
                )
                .unwrap();
            let context = command.context();
            let palette = command.body_mut();
            palette.root.flex_direction(flex_column());
            palette
                .input
                .configure(
                    ctx,
                    &theme,
                    &context,
                    InputProps::default(),
                    CommandInputEvents::default(),
                )
                .unwrap();
            let text = palette.input.editor.root.root.text.id();
            let viewport = palette.input.editor.root.root.viewport.id();
            let list = &mut palette.list;
            list.configure(ctx, &theme, &context, "Suggestions")
                .unwrap();
            let group = list.body_mut();
            group
                .configure(
                    ctx,
                    &theme,
                    &context,
                    CommandGroupProps {
                        heading: "Actions",
                        ..Default::default()
                    },
                )
                .unwrap();
            let heading = group.title.id();
            let rows = group.body_mut();
            rows.root.flex_direction(flex_column());
            let note = &mut rows.note;
            note.configure(ctx, &theme, &context, CommandItemProps::new("New note"))
                .unwrap();
            note.body
                .shortcut
                .configure(ctx, &theme, &context, "Ctrl N")
                .unwrap();
            let profile = &mut rows.profile;
            profile.configure(ctx, &local_direction).unwrap();
            let checked = StateCell::new(true);
            profile
                .root
                .configure(
                    ctx,
                    &theme,
                    &context,
                    CommandItemProps {
                        checked: Some(&checked),
                        ..CommandItemProps::new("Profile")
                    },
                )
                .unwrap();
            let profile_body = profile.root.body.handle();
            let ids = [
                palette.input.icon.id(),
                palette.input.editor.id(),
                heading,
                note.label.id(),
                note.body.shortcut.id(),
                note.id(),
                profile.root.label.id(),
                profile.root.check.id(),
                profile.id(),
            ];
            let [
                search,
                editor,
                heading,
                label,
                shortcut,
                row,
                checked_label,
                check,
                checked_row,
            ] = ids;

            for (outer, inner) in [
                (LayoutDirection::Ltr, LayoutDirection::Ltr),
                (LayoutDirection::Rtl, LayoutDirection::Rtl),
                (LayoutDirection::Rtl, LayoutDirection::Ltr),
                (LayoutDirection::Ltr, LayoutDirection::Ltr),
            ] {
                direction.set_if_changed(outer);
                local_direction.set_if_changed(inner);
                frames::idle(scene.as_mut(), ctx, (400., 360.)).unwrap();
                // The pinned Browser styles move the search SVG and heading. Their
                // CSS padding and the shortcut/check physical margin-left stay physical.
                if outer == LayoutDirection::Rtl {
                    near(x(ctx, search), 375.);
                    near(x(ctx, editor), 9.);
                    near(right(ctx, heading), 384.);
                    near(right(ctx, label), right(ctx, row) - 8.);
                    near(right(ctx, shortcut) + 8., x(ctx, label));
                } else {
                    near(x(ctx, search), 17.);
                    near(x(ctx, editor), 33.);
                    near(x(ctx, heading), 16.);
                    near(x(ctx, label), x(ctx, row) + 8.);
                    near(right(ctx, shortcut), right(ctx, row) - 8.);
                }
                if inner == LayoutDirection::Rtl {
                    near(right(ctx, checked_label), right(ctx, checked_row) - 8.);
                    near(right(ctx, check) + 8., x(ctx, checked_label));
                } else {
                    near(x(ctx, checked_label), x(ctx, checked_row) + 8.);
                    near(right(ctx, check), right(ctx, checked_row) - 8.);
                }
                assert_eq!(context.value().unwrap().as_deref(), Some("New note"));
                assert!(ids.iter().all(|&id| ctx.tree.has_node(id)));
            }

            direction.set(LayoutDirection::Rtl);
            local_direction.set(LayoutDirection::Rtl);
            let (badge, _) = profile_body
                .push_with::<Rect, _>(|badge, _| {
                    badge.width(px(16.)).height(px(16.));
                    Ok(())
                })
                .unwrap();
            frames::idle(scene.as_mut(), ctx, (400., 360.)).unwrap();
            near(right(ctx, check) + 8. + 16. + 8., x(ctx, checked_label));
            profile_body.remove(badge).unwrap();
            frames::idle(scene.as_mut(), ctx, (400., 360.)).unwrap();
            near(right(ctx, check) + 8., x(ctx, checked_label));

            state.should_filter.set(false);
            state.search.set("Profile".to_owned());
            frames::idle(scene.as_mut(), ctx, (400., 360.)).unwrap();
            near(right(ctx, text), right(ctx, viewport));
            state.search.set("Profile ".repeat(24));
            frames::idle(scene.as_mut(), ctx, (400., 360.)).unwrap();
            assert!(ctx.tree.size(text).unwrap().0 > ctx.tree.size(viewport).unwrap().0);
            assert!(x(ctx, text) < x(ctx, viewport));
            near(right(ctx, text), right(ctx, viewport));
        });
    }
}
