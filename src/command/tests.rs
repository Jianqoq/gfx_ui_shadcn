use super::{model::Model, *};
use crate::{style::Style, test_frames::idle, theme::Mode};
use gfx_ui::{
    build::Widget,
    elements::DynChildrenHandle,
    input::{Key, ModifiersState, NamedKey},
    testing::with_build_context,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

fn palette(
    ctx: &mut BuildContext,
    state: &CommandState,
    props: CommandProps<'_>,
    events: CommandEvents,
) -> (Box<Command>, Rc<RefCell<Option<DynChildrenHandle>>>) {
    let theme = Theme::new(Mode::Light, Style::Nova);
    let mut root = Command::<DynChildren>::build(ctx).unwrap();
    root.configure(ctx, &theme, state, props, events).unwrap();
    let context = root.context();
    let rows = Rc::new(RefCell::new(None));
    let output = rows.clone();
    root.body_mut()
        .handle()
        .push_with::<CommandList, _>(move |list, ctx| {
            list.configure(ctx, &theme, &context, "")?;
            output.replace(Some(list.body_mut().handle()));
            Ok(())
        })
        .unwrap();
    idle(root.as_mut(), ctx, (400., 360.)).unwrap();
    (root, rows)
}

fn row(
    rows: &DynChildrenHandle,
    context: &CommandContext,
    props: CommandItemProps<'static>,
) -> gfx_ui::elements::DynChildId {
    let context = context.clone();
    rows.push_with::<CommandItem, _>(move |item, ctx| {
        item.configure(ctx, &Theme::new(Mode::Light, Style::Nova), &context, props)?;
        Ok(())
    })
    .unwrap()
    .0
}

fn names(model: &Model) -> Vec<String> {
    model
        .0
        .collection
        .borrow()
        .visible_items
        .iter()
        .map(|row| row.item().unwrap().value.clone())
        .collect()
}

fn key(model: &Model, ctx: &BuildContext, key: NamedKey, composing: bool) -> bool {
    model
        .key(ctx, &Key::Named(key), ModifiersState::empty(), composing)
        .unwrap()
}

#[test]
fn search_ranks_retained_items_and_skips_disabled_without_executing_highlight() {
    with_build_context(|ctx| {
        let state = CommandState::default();
        state.loop_navigation.set(true);
        let (mut root, rows) = palette(
            ctx,
            &state,
            CommandProps::default(),
            CommandEvents::default(),
        );
        let rows = rows.borrow().clone().unwrap();
        let context = root.context();
        let model = context.model().unwrap();
        let disabled = StateCell::new(true);
        let off = disabled.clone();
        let c = context.clone();
        rows.push_with::<CommandItem, _>(move |item, ctx| {
            item.configure(
                ctx,
                &Theme::new(Mode::Light, Style::Nova),
                &c,
                CommandItemProps {
                    disabled: Some(&off),
                    ..CommandItemProps::new("Calc")
                },
            )?;
            Ok(())
        })
        .unwrap();
        let selected = Rc::new(RefCell::new(Vec::new()));
        let run = selected.clone();
        row(
            &rows,
            &context,
            CommandItemProps {
                value: Some("calendar archive"),
                keywords: &["recent"],
                on_select: Some(Rc::new(move |value| {
                    run.borrow_mut().push(value.to_owned());
                    Ok(())
                })),
                ..CommandItemProps::new("Calendar archive")
            },
        );
        row(
            &rows,
            &context,
            CommandItemProps {
                value: Some("cal"),

                ..CommandItemProps::new("Calendar")
            },
        );
        idle(root.as_mut(), ctx, (400., 360.)).unwrap();
        assert_eq!(
            context.value().unwrap().as_deref(),
            Some("calendar archive")
        );
        state.search.set("cal".to_owned());
        let snapshot = idle(root.as_mut(), ctx, (400., 360.)).unwrap();
        assert_eq!(names(&model), ["Calc", "cal", "calendar archive"]);
        let options: Vec<_> = snapshot
            .nodes
            .iter()
            .filter(|node| node.role == gfx_ui::semantics::SemanticRole::ListBoxOption)
            .map(|node| node.name.as_deref().unwrap_or_default())
            .collect();
        assert_eq!(options, ["Calc", "Calendar", "Calendar archive"]);
        assert_eq!(context.value().unwrap().as_deref(), Some("cal"));
        assert!(key(&model, ctx, NamedKey::ArrowDown, false));
        assert_eq!(
            context.value().unwrap().as_deref(),
            Some("calendar archive")
        );
        assert!(selected.borrow().is_empty());
        assert!(!key(&model, ctx, NamedKey::Enter, true));
        assert!(selected.borrow().is_empty());
        assert!(key(&model, ctx, NamedKey::Enter, false));
        assert_eq!(&*selected.borrow(), &["calendar archive"]);
        assert!(key(&model, ctx, NamedKey::ArrowDown, false));
        assert_eq!(context.value().unwrap().as_deref(), Some("cal"));
        state.search.set("recent".into());
        idle(root.as_mut(), ctx, (400., 360.)).unwrap();
        assert_eq!(names(&model), ["calendar archive"]);
    });
}

#[test]
fn custom_filter_settles_reentrant_search_and_forced_rows_do_not_count_as_results() {
    with_build_context(|ctx| {
        let state = CommandState::default();
        let source = state.search.clone();
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        let (mut root, rows) = palette(
            ctx,
            &state,
            CommandProps {
                filter: Some(Rc::new(move |value, query, _| {
                    count.set(count.get() + 1);
                    if query == "old" {
                        source.set("new".into());
                    }
                    if value == query { 1. } else { 0. }
                })),
                ..Default::default()
            },
            CommandEvents::default(),
        );
        let rows = rows.borrow().clone().unwrap();
        let c = root.context();
        let empty_context = c.clone();
        rows.push_with::<CommandEmpty, _>(move |part, ctx| {
            part.configure(ctx, &empty_context, "Empty")?;

            Ok(())
        })
        .unwrap();
        row(&rows, &c, CommandItemProps::new("old"));
        row(&rows, &c, CommandItemProps::new("new"));
        let context = c.clone();
        rows.push_with::<CommandItem, _>(move |part, ctx| {
            part.configure(
                ctx,
                &Theme::new(Mode::Light, Style::Nova),
                &context,
                CommandItemProps {
                    force_mount: Some(&StateCell::new(true)),
                    ..CommandItemProps::new("pinned")
                },
            )?;
            Ok(())
        })
        .unwrap();
        idle(root.as_mut(), ctx, (400., 360.)).unwrap();
        state.search.set("old".into());
        idle(root.as_mut(), ctx, (400., 360.)).unwrap();
        assert_eq!(names(&c.model().unwrap()), ["new", "pinned"]);
        assert_eq!(c.value().unwrap().as_deref(), Some("new"));
        let previous_calls = calls.get();
        key(&c.model().unwrap(), ctx, NamedKey::ArrowDown, false);
        idle(root.as_mut(), ctx, (400., 360.)).unwrap();
        assert_eq!(calls.get(), previous_calls, "moving highlight reran search");
        state.search.set("none".into());
        let snapshot = idle(root.as_mut(), ctx, (400., 360.)).unwrap();
        assert_eq!(names(&c.model().unwrap()), ["pinned"]);
        assert!(
            snapshot
                .nodes
                .iter()
                .any(|node| node.name.as_deref() == Some("Empty"))
        );
    });
}

#[test]
fn external_value_can_replace_a_controlled_highlight_and_removal_retires_parts() {
    with_build_context(|ctx| {
        let state = CommandState::default();
        state.value.set(Some(" first ".into()));
        let journal = Rc::new(RefCell::new(Vec::new()));
        let output = journal.clone();
        let (mut root, rows) = palette(
            ctx,
            &state,
            CommandProps {
                controlled: true,
                ..Default::default()
            },
            CommandEvents {
                on_value_change: Some(Rc::new(move |value| {
                    output.borrow_mut().push(value.map(str::to_owned));
                    Ok(())
                })),
            },
        );
        let rows = rows.borrow().clone().unwrap();
        let c = root.context();
        row(&rows, &c, CommandItemProps::new("first"));
        let second = row(&rows, &c, CommandItemProps::new("second"));
        idle(root.as_mut(), ctx, (400., 360.)).unwrap();
        let model = c.model().unwrap();
        assert_eq!(c.value().unwrap().as_deref(), Some("first"));
        key(&model, ctx, NamedKey::ArrowDown, false);
        assert_eq!(c.value().unwrap().as_deref(), Some("second"));
        assert_eq!(state.value.get_ref().as_deref(), Some(" first "));
        assert_eq!(&*journal.borrow(), &[Some("second".into())]);
        state.value.set(Some("first".into()));
        idle(root.as_mut(), ctx, (400., 360.)).unwrap();
        assert_eq!(c.value().unwrap().as_deref(), Some("first"));
        key(&model, ctx, NamedKey::ArrowDown, false);
        let mut remove = rows.batch();
        remove.remove(second).unwrap();
        rows.submit(remove).unwrap();
        idle(root.as_mut(), ctx, (400., 360.)).unwrap();
        assert_eq!(names(&model), ["first"]);
        assert_eq!(c.value().unwrap().as_deref(), Some("first"));
        ctx.remove(root.id()).unwrap();
        assert!(c.value().is_err());
    });
}

#[test]
fn first_highlight_waits_for_preceding_group_factories() {
    with_build_context(|ctx| {
        let theme = Theme::new(Mode::Light, Style::Nova);
        let mut root = Command::<DynChildren>::build(ctx).unwrap();
        let journal = Rc::new(RefCell::new(Vec::new()));
        let events = journal.clone();
        root.configure(
            ctx,
            &theme,
            &CommandState::default(),
            CommandProps {
                controlled: true,
                ..Default::default()
            },
            CommandEvents {
                on_value_change: Some(Rc::new(move |value| {
                    events.borrow_mut().push(value.map(str::to_owned));
                    Ok(())
                })),
            },
        )
        .unwrap();
        let c = root.context();
        let command = c.clone();
        root.body_mut()
            .handle()
            .push_with::<CommandList, _>(move |list, ctx| {
                list.configure(ctx, &theme, &command, "")?;
                let rows = list.body_mut().handle();
                let group_context = command.clone();
                let group_theme = theme.clone();
                rows.push_with::<CommandGroup, _>(move |group, ctx| {
                    group.configure(
                        ctx,
                        &group_theme,
                        &group_context,
                        CommandGroupProps {
                            heading: "Group",
                            ..Default::default()
                        },
                    )?;
                    row(
                        &group.body_mut().handle(),
                        &group_context,
                        CommandItemProps::new("first"),
                    );
                    Ok(())
                })
                .unwrap();
                row(&rows, &command, CommandItemProps::new("later"));
                Ok(())
            })
            .unwrap();
        idle(root.as_mut(), ctx, (400., 360.)).unwrap();
        assert_eq!(c.value().unwrap().as_deref(), Some("first"));
        assert_eq!(&*journal.borrow(), &[Some("first".into())]);
    });
}

#[test]
fn arrow_up_without_a_matching_highlight_wraps_to_the_last_item() {
    with_build_context(|ctx| {
        let state = CommandState::default();
        state.value.set(Some("missing".into()));
        let (mut root, rows) = palette(
            ctx,
            &state,
            CommandProps {
                controlled: true,
                ..Default::default()
            },
            CommandEvents::default(),
        );
        let rows = rows.borrow().clone().unwrap();
        let context = root.context();
        let model = context.model().unwrap();
        row(&rows, &context, CommandItemProps::new("first"));
        row(&rows, &context, CommandItemProps::new("last"));
        idle(root.as_mut(), ctx, (400., 360.)).unwrap();
        assert!(model.active_id().is_none());
        key(&model, ctx, NamedKey::ArrowUp, false);
        assert!(model.active_id().is_none());
        state.loop_navigation.set(true);
        key(&model, ctx, NamedKey::ArrowUp, false);
        assert_eq!(context.value().unwrap().as_deref(), Some("last"));
    });
}

#[test]
fn an_unnamed_row_does_not_publish_an_empty_automatic_value() {
    with_build_context(|ctx| {
        let state = CommandState::default();
        let (mut root, rows) = palette(
            ctx,
            &state,
            CommandProps::default(),
            CommandEvents::default(),
        );
        let rows = rows.borrow().clone().unwrap();
        let context = root.context();
        row(&rows, &context, CommandItemProps::new(""));
        row(&rows, &context, CommandItemProps::new("named"));
        idle(root.as_mut(), ctx, (400., 360.)).unwrap();
        let model = context.model().unwrap();
        assert_eq!(context.value().unwrap(), None);
        assert_eq!(*state.value.get_ref(), None);
        key(&model, ctx, NamedKey::End, false);
        assert_eq!(context.value().unwrap().as_deref(), Some("named"));
    });
}
