use super::*;
use gfx_ui::{
    build::Widget, elements::Rect, layout::StyleExt, macros::component, prelude::*,
    testing::with_build_context, var::StateCell,
};
#[component(hierarchy:root {a b c})]
struct Rows {
    #[child]
    root: Rect,
    #[child]
    a: ComboboxItem,
    #[child]
    b: ComboboxItem,
    #[child]
    c: ComboboxItem,
}
#[component(hierarchy:root {empty list})]
struct Body {
    #[child]
    root: Rect,
    #[child]
    empty: ComboboxEmpty,
    #[child]
    list: ComboboxList<String, Rows>,
}
#[component(hierarchy:root {owner input})]
struct Host {
    #[child]
    root: Rect,
    #[child]
    owner: Combobox,
    #[child]
    input: ComboboxInput,
}
fn mounted_host(ctx: &mut gfx_ui::build::BuildContext) -> (Box<Host>, ComboboxState<String>) {
    ctx.font_system
        .db_mut()
        .load_font_data(crate::theme::FONT_INTER.to_vec());
    let theme = crate::theme::Theme::default();
    let mut host = Host::build(ctx).unwrap();
    host.root.width(pct(100.)).height(pct(100.)).pad(px(24.));
    ctx.provide_text_style(
        host.id(),
        gfx_ui::text::TextStyle {
            font_size: Some(14.),
            line_height: Some(20.),
            ..Default::default()
        },
    )
    .unwrap();
    let state = ComboboxState::new(None::<String>);
    host.owner
        .configure(ctx, &state, Default::default(), None, Some("en-US"))
        .unwrap();
    let context = host.owner.context();
    host.input
        .configure(
            ctx,
            &theme,
            &context,
            ComboboxInputProps {
                show_clear: true,
                ..Default::default()
            },
        )
        .unwrap();
    host.input.width(px(280.));
    let t = theme.clone();
    host.owner
        .set_content::<Body, _>(ctx, &theme, Default::default(), move |content, ctx, c| {
            let b = content.body_mut();
            b.empty.configure(ctx, &t, c, "No fruit found")?;
            b.list.configure(ctx, &t, c)?;
            let rows = b.list.body_mut();
            rows.root.flex_direction(flex_column());
            for (item, name) in [
                (&mut rows.a, "Apple"),
                (&mut rows.b, "Banana"),
                (&mut rows.c, "Blueberry"),
            ] {
                item.configure(
                    ctx,
                    &t,
                    c,
                    ComboboxItemProps {
                        value: name.to_owned(),
                        label: name,
                        disabled: Some(&StateCell::new(name == "Banana")),
                    },
                )?;
            }
            Ok(())
        })
        .unwrap();
    (host, state)
}
#[test]
fn native_combobox_open_input_popup_and_scroll_layout_reach_quiescence() {
    with_build_context(|ctx| {
        let (mut host, _state) = mounted_host(ctx);
        let context = host.owner.context();
        crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        context.open().unwrap();
        crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        let popup = context.model().unwrap().0.popup.get().unwrap();
        assert!(
            (ctx.tree.layout(popup).unwrap().size.width - 279.).abs() < 0.1,
            "clear part must not hide the authored trigger before it is mounted; popup width={}",
            ctx.tree.layout(popup).unwrap().size.width
        );
    });
}

#[test]
fn native_editor_history_is_owned_by_the_editor_when_combobox_observes_query_changes() {
    with_build_context(|ctx| {
        use crate::text_field::{Editor, Mode, TextChangeReason, TextFieldEvents, TextFieldState};
        let host = Host::build(ctx).unwrap();
        let state = ComboboxState::new(None::<String>);
        host.owner
            .configure(ctx, &state, Default::default(), None, Some("en-US"))
            .unwrap();
        let context = host.owner.context();
        let m = context.model().unwrap();
        let scope = crate::bindings::Bindings::default();
        let mut text = gfx_ui::elements::Text::build(ctx).unwrap();
        let input = TextFieldState {
            value: state.input_value.clone(),
            ..Default::default()
        };
        let editor = Editor::new(
            &scope,
            &input,
            text.editing_handle(),
            Mode::SingleLine,
            TextFieldEvents::new(move |e| {
                if !m.editor_input(e.value)? {
                    e.cancel();
                }
                Ok(())
            }),
        );
        editor.insert("b", TextChangeReason::Input).unwrap();
        editor.insert("l", TextChangeReason::Input).unwrap();
        assert_eq!(&*state.input_value.get_ref(), "bl");
        assert!(
            editor.undo(false).unwrap(),
            "Combobox must not publish over the native editing transaction and discard its undo history"
        );
        assert_eq!(&*state.input_value.get_ref(), "b");
        assert!(editor.undo(true).unwrap());
        assert_eq!(&*state.input_value.get_ref(), "bl");
    });
}

#[test]
fn rejected_foreign_input_rebinding_keeps_existing_disabled_bindings() {
    with_build_context(|ctx| {
        ctx.font_system
            .db_mut()
            .load_font_data(crate::theme::FONT_INTER.to_vec());
        let theme = crate::theme::Theme::default();
        let mut a = Host::build(ctx).unwrap();
        a.root.width(px(900.)).height(px(650.));
        let state = ComboboxState::new(None::<String>);
        a.owner
            .configure(ctx, &state, Default::default(), None, Some("en-US"))
            .unwrap();
        a.input
            .configure(ctx, &theme, &a.owner.context(), Default::default())
            .unwrap();
        a.input.editor_mut().automation_id("owned-input");
        with_build_context(|other| {
            let b = Host::build(other).unwrap();
            b.owner
                .configure(
                    other,
                    &ComboboxState::new(None::<String>),
                    Default::default(),
                    None,
                    Some("en-US"),
                )
                .unwrap();
            assert_eq!(a.input.id(), b.input.id());
            assert!(
                a.input
                    .configure(other, &theme, &b.owner.context(), Default::default())
                    .is_err()
            );
        });
        state.disabled.set(true);
        let snapshot = crate::test_frames::idle(a.as_mut(), ctx, (900., 650.)).unwrap();
        assert!(
            snapshot
                .unique_node_by_automation_id("owned-input")
                .unwrap()
                .disabled,
            "rejected reconfiguration must not retire the existing input's bindings"
        );
    });
}
#[test]
fn foreign_item_configuration_rejects_matching_numeric_element_ids() {
    with_build_context(|ctx| {
        let theme = crate::theme::Theme::default();
        let a = Host::build(ctx).unwrap();
        let mut item = ComboboxItem::build(ctx).unwrap();
        a.owner
            .configure(
                ctx,
                &ComboboxState::new(None::<String>),
                Default::default(),
                None,
                Some("en-US"),
            )
            .unwrap();
        with_build_context(|other| {
            let b = Host::build(other).unwrap();
            let other_item = ComboboxItem::<String>::build(other).unwrap();
            b.owner
                .configure(
                    other,
                    &ComboboxState::new(None::<String>),
                    Default::default(),
                    None,
                    Some("en-US"),
                )
                .unwrap();
            assert_eq!(item.id(), other_item.id());
            assert!(
                item.configure(
                    other,
                    &theme,
                    &b.owner.context(),
                    ComboboxItemProps::new("Apple".to_owned(), "Apple")
                )
                .is_err()
            );
        });
    });
}

#[test]
fn native_virtual_highlight_exposes_the_controlled_popup_and_omits_filtered_out_rows() {
    with_build_context(|ctx| {
        let (mut host, state) = mounted_host(ctx);
        host.input.editor_mut().automation_id("combo-input");
        let context = host.owner.context();
        crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        context.open().unwrap();
        crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        let m = context.model().unwrap();
        let target = m.members()[0].id();
        m.set_active(Some(target), ComboboxChangeReason::Keyboard, None)
            .unwrap();
        let snapshot = crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        let input = snapshot
            .unique_node_by_automation_id("combo-input")
            .unwrap();
        assert_eq!(
            input.role,
            gfx_ui::semantics::SemanticRole::EditableComboBox
        );
        let active = snapshot.node(input.active_descendant.unwrap()).unwrap();
        assert_eq!(active.name.as_deref(), Some("Apple"));
        assert_eq!(input.controls.len(), 1);
        // Exercise the virtual-focus policy directly. UiAutomation::focus is a native
        // programmatic focus request, not a platform accessibility focus action.
        assert_eq!(
            m.members()[2].accessibility_focus().unwrap(),
            Some(host.input.editor_mut().id())
        );
        assert_eq!(context.active_item().unwrap().as_deref(), Some("Blueberry"));
        assert_eq!(*state.value.get_ref(), ComboboxSelection::Single(None));
        state.input_value.set("Blue".into());
        let snapshot = crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        let options = snapshot
            .nodes
            .iter()
            .filter(|n| n.role == gfx_ui::semantics::SemanticRole::ListBoxOption)
            .map(|n| n.name.as_deref().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(options, ["Blueberry"]);
    });
}
