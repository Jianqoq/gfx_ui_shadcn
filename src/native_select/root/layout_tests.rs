//! Intrinsic sizing survives the zero-height measurement host and retained option changes.
use super::*;
use crate::{
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    native_select::{
        NativeSelectOptGroup, NativeSelectOptGroupProps, NativeSelectOption,
        NativeSelectOptionProps,
    },
    test_frames as frames,
};
use gfx_ui::{
    elements::TextSelection,
    input::{Key, ModifiersState, NamedKey},
    lib::cosmic_text::Cursor,
    testing::with_build_context,
};

#[component(hierarchy:root {select})]
struct DirectionScene {
    #[child]
    root: LayoutDirectionProvider<Rect>,
    #[child]
    select: NativeSelect<DirectionRows>,
}

#[component(hierarchy:root {a b c group})]
struct DirectionRows {
    #[child]
    root: Rect,
    #[child]
    a: NativeSelectOption,
    #[child]
    b: NativeSelectOption,
    #[child]
    c: NativeSelectOption,
    #[child]
    group: NativeSelectOptGroup<GroupRows>,
}

#[component(hierarchy:root {option})]
struct GroupRows {
    #[child]
    root: Rect,
    #[child]
    option: NativeSelectOption,
}

fn line_extent(text: &Text, len: usize) -> (f32, f32) {
    let line = text
        .range_rects(TextSelection::new(
            Some(Cursor::new(0, 0)),
            Some(Cursor::new(0, len)),
        ))
        .unwrap()[0];
    (line.0, line.0 + line.2)
}

#[component(hierarchy:root {select})]
struct LongPopupScene {
    #[child]
    root: LayoutDirectionProvider<Rect>,
    #[child]
    select: NativeSelect,
}

#[test]
fn a_scrollable_popup_aligns_its_inline_start_and_reserves_the_rail() {
    with_build_context(|ctx| {
        ctx.font_system
            .db_mut()
            .load_font_data(crate::theme::FONT_INTER.to_vec());
        let mut scene = LongPopupScene::build(ctx).unwrap();
        let direction = StateCell::new(LayoutDirection::Rtl);
        scene.root.configure(ctx, &direction).unwrap();
        scene.root.width(pct(100.)).height(pct(100.));
        let theme = Theme::default();
        theme.provide_text_style(ctx, scene.id()).unwrap();
        let state = NativeSelectState::default();
        scene
            .select
            .configure(
                ctx,
                &theme,
                &state,
                NativeSelectProps::default(),
                NativeSelectEvents::default(),
            )
            .unwrap();
        scene
            .select
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(24.));
        let context = scene.select.context();
        for index in 1..=40 {
            let owner = context.clone();
            scene
                .select
                .body_mut()
                .handle()
                .push_with::<NativeSelectOption, _>(move |option, ctx| {
                    option.configure(
                        ctx,
                        &owner,
                        NativeSelectOptionProps::new(
                            &index.to_string(),
                            &format!("Option {index:02}"),
                        ),
                    )
                })
                .unwrap();
        }
        let size = (760., 900.);
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        scene.select.model.toggle_open().unwrap();
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        let anchor = scene.select.inner.surface.get_base().world_bounds();
        let popup = scene.select.inner.list.root.get_base().world_bounds();
        let rail = scene.select.inner.list.rail_track.get_base().world_bounds();
        assert_eq!(popup.x1, anchor.x1);
        assert_eq!(popup.x0, anchor.x0 - 7.);
        assert_eq!(rail.x0, popup.x0 + 1.);

        scene.select.inset_left(px(2.));
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        let popup = scene.select.inner.list.root.get_base().world_bounds();
        assert_eq!(
            popup.x0, 2.,
            "the wider popup must fit beside the window edge"
        );
        assert_eq!(popup.width(), anchor.width() + 7.);

        scene.select.width(px(204.));
        context.set_scroll_top(180.).unwrap();
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        let popup = scene.select.inner.list.root.get_base().world_bounds();
        assert_eq!((popup.x0, popup.width()), (2., 204.));
        let scroll = context.scroll_snapshot().unwrap();
        direction.set(LayoutDirection::Ltr);
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        let rail = scene.select.inner.list.rail_track.get_base().world_bounds();
        assert_eq!(rail.x1, popup.x1 - 1.);
        assert_eq!(context.scroll_snapshot().unwrap(), scroll);
        assert_eq!(context.snapshot().unwrap().value, "1");

        scene
            .select
            .inset_left(px(24.))
            .width(Dimension::fit_content());
        direction.set(LayoutDirection::Rtl);
        let hidden = StateCell::new(true);
        let hidden_source = hidden.clone();
        let owner = context.clone();
        scene
            .select
            .body_mut()
            .handle()
            .push_with::<NativeSelectOption, _>(move |option, ctx| {
                option.configure(
                    ctx,
                    &owner,
                    NativeSelectOptionProps {
                        hidden: Some(&hidden_source),
                        ..NativeSelectOptionProps::new(
                            "other",
                            "A much wider option in the same menu",
                        )
                    },
                )
            })
            .unwrap();
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        let anchor = scene.select.inner.surface.get_base().world_bounds();
        let popup = scene.select.inner.list.root.get_base().world_bounds();
        assert_eq!(
            popup,
            gfx_ui::lib::peniko::kurbo::Rect::new(anchor.x0, popup.y0, anchor.x1, popup.y1)
        );

        hidden.set(false);
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        let popup = scene.select.inner.list.root.get_base().world_bounds();
        assert_eq!((popup.x0, popup.x1), (anchor.x0 - 7., anchor.x1));
        assert_eq!(context.snapshot().unwrap().value, "1");
    });
}

#[test]
fn native_select_text_follows_live_inline_direction_in_each_display_mode() {
    with_build_context(|ctx| {
        ctx.font_system
            .db_mut()
            .load_font_data(crate::theme::FONT_INTER.to_vec());
        let mut scene = DirectionScene::build(ctx).unwrap();
        let theme = Theme::default();
        let direction = StateCell::new(LayoutDirection::Ltr);
        scene.root.configure(ctx, &direction).unwrap();
        scene.root.width(pct(100.)).height(pct(100.));
        theme.provide_text_style(ctx, scene.id()).unwrap();
        let state = NativeSelectState::single("b");
        scene
            .select
            .configure(
                ctx,
                &theme,
                &state,
                NativeSelectProps::default(),
                NativeSelectEvents::default(),
            )
            .unwrap();
        scene
            .select
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(24.))
            .width(px(204.));
        let owner = scene.select.context();
        let rows = scene.select.body_mut();
        for (row, label, value) in [
            (&mut rows.a, "Apple", "a"),
            (&mut rows.b, "Banana", "b"),
            (&mut rows.c, "Cherry", "c"),
        ] {
            row.configure(ctx, &owner, NativeSelectOptionProps::new(value, label))
                .unwrap();
        }
        rows.group
            .configure(
                ctx,
                &owner,
                NativeSelectOptGroupProps {
                    label: "Citrus",
                    ..Default::default()
                },
            )
            .unwrap();
        rows.group
            .body_mut()
            .option
            .configure(ctx, &owner, NativeSelectOptionProps::new("lemon", "Lemon"))
            .unwrap();
        let option_id = rows.a.id();
        let size = (520., 320.);
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        let caption_clip = scene.select.inner.value_clip.get_base().world_bounds();
        let icon = scene.select.inner.arrow.get_base().world_bounds();
        let caption = &scene.select.inner.value;
        assert!((line_extent(caption, 6).0 - caption_clip.x0 as f32).abs() < 0.03);

        direction.set(LayoutDirection::Rtl);
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        let caption = &scene.select.inner.value;
        let right = line_extent(caption, 6).1;
        assert!(
            (right - caption_clip.x1 as f32).abs() < 0.03,
            "RTL caption should finish at {}, found {right}",
            caption_clip.x1
        );
        assert_eq!(scene.select.inner.arrow.get_base().world_bounds(), icon);
        assert_eq!(owner.snapshot().unwrap().value, "b");

        scene.select.model.toggle_open().unwrap();
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        let rows = scene.select.body_mut();
        assert!((line_extent(&rows.a.text, 5).1 - caption_clip.x1 as f32).abs() < 0.03);
        assert_eq!(rows.a.id(), option_id);
        owner.close().unwrap();

        state.multiple.set(true);
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        let rows = scene.select.body_mut();
        let bounds = rows.a.root.get_base().world_bounds();
        assert!((line_extent(&rows.a.text, 5).1 - bounds.x1 as f32).abs() < 0.03);
        let group_right = rows.group.root.get_base().world_bounds().x1 as f32;
        assert!((line_extent(&rows.group.heading, 6).1 - (group_right - 2.)).abs() < 0.03);
        let grouped = &rows.group.body_mut().option;
        assert_eq!(grouped.root.get_base().world_bounds().x1, bounds.x1);
        assert!((line_extent(&grouped.text, 5).1 - (group_right - 20.)).abs() < 0.03);
        assert_eq!(owner.snapshot().unwrap().value, "b");

        direction.set(LayoutDirection::Ltr);
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        let rows = scene.select.body_mut();
        assert!((line_extent(&rows.a.text, 5).0 - bounds.x0 as f32).abs() < 0.03);
        let grouped = &rows.group.body_mut().option;
        assert_eq!(grouped.root.get_base().world_bounds().x0, bounds.x0);
        assert!((line_extent(&grouped.text, 5).0 - (bounds.x0 + 20.) as f32).abs() < 0.03);
        assert_eq!(rows.a.id(), option_id);
    });
}

#[test]
fn an_open_popup_follows_its_anchor_to_the_side_with_room() {
    with_build_context(|ctx| {
        let mut scene = test_scene::setup(ctx, &NativeSelectState::default());
        scene
            .select
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(24.));
        let size = (520., 320.);
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        scene.select.model.toggle_open().unwrap();
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        let bounds = scene.select.inner.list.root.get_base().world_bounds();
        assert_eq!((bounds.y0, bounds.y1), (56., 133.));

        let item = scene.select.body_mut().b.id();
        scene.select.inset_top(px(260.));
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        let bounds = scene.select.inner.list.root.get_base().world_bounds();
        assert_eq!((bounds.y0, bounds.y1), (183., 260.));
        assert_eq!(scene.select.body_mut().b.id(), item);

        scene.select.inset_top(px(38.));
        frames::idle(scene.as_mut(), ctx, (520., 120.)).unwrap();
        let bounds = scene.select.inner.list.root.get_base().world_bounds();
        assert_eq!((bounds.y0, bounds.y1), (70., 120.));
        let owner_width = scene.select.inner.surface.get_base().world_bounds().width();
        assert_eq!(bounds.width(), owner_width + 15.);
        let context = scene.select.context();
        let scroll = context.scroll_snapshot().unwrap();
        assert_eq!((scroll.content_extent, scroll.viewport_extent), (75., 48.));
        context.set_scroll_top(100.).unwrap();
        frames::idle(scene.as_mut(), ctx, (520., 120.)).unwrap();
        assert_eq!(context.scroll_snapshot().unwrap().offset, 27.);
        assert_eq!(scene.select.body_mut().b.id(), item);
        for key in [NamedKey::End, NamedKey::Enter] {
            scene
                .select
                .model
                .key(&Key::Named(key), ModifiersState::empty())
                .unwrap();
            frames::idle(scene.as_mut(), ctx, (520., 120.)).unwrap();
        }
        assert_eq!(context.snapshot().unwrap().value, "c");
        assert!(!context.is_open().unwrap());
    });
}

#[test]
fn inline_width_tracks_visible_options_without_dropping_hidden_selected_values() {
    with_build_context(|ctx| {
        let mut scene = test_scene::setup(ctx, &NativeSelectState::multiple(vec!["b".into()]));
        let owner = scene.select.context();
        let hidden = StateCell::new(false);
        let row = &mut scene.select.body_mut().b;
        let id = row.id();
        row.configure(
            ctx,
            &owner,
            NativeSelectOptionProps {
                hidden: Some(&hidden),
                ..NativeSelectOptionProps::new("b", "The longest option in the list")
            },
        )
        .unwrap();
        let mut width = || {
            frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
            assert_eq!(scene.select.body_mut().b.id(), id);
            assert_eq!(owner.snapshot().unwrap().selected_values, ["b"]);
            scene.select.get_base().get_size().0
        };
        let full = width();
        hidden.set(true);
        assert!(width() < full - 40.);
        hidden.set(false);
        assert!((width() - full).abs() < 0.03);
    });
}

#[test]
fn zero_height_measurement_keeps_intrinsic_width_live_when_an_option_label_changes() {
    with_build_context(|ctx| {
        let mut scene = test_scene::setup(ctx, &NativeSelectState::default());
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        assert_eq!(scene.select.inner.measure_host.get_size().1, 0.);
        let id = scene.select.id();
        let before = scene.select.get_base().get_size().0;
        let owner = scene.select.context();
        scene
            .select
            .body_mut()
            .a
            .configure(
                ctx,
                &owner,
                NativeSelectOptionProps::new("a", "An extraordinarily long option label"),
            )
            .unwrap();
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        let expanded = scene.select.get_base().get_size().0;
        assert!(
            expanded > before + 40.,
            "retained label growth must resize the native owner despite its zero-height measurement host: {before} -> {expanded}"
        );
        scene
            .select
            .body_mut()
            .a
            .configure(ctx, &owner, NativeSelectOptionProps::new("a", "Apple"))
            .unwrap();
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        assert!((scene.select.get_base().get_size().0 - before).abs() < 0.03);
        assert_eq!(scene.select.id(), id);
        assert_eq!(scene.select.inner.measure_host.get_size().1, 0.);
    });
}
