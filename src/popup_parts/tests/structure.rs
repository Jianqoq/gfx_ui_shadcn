use crate::{
    alert_dialog::{
        AlertDialogContent, AlertDialogContentProps, AlertDialogDescription, AlertDialogFooter,
        AlertDialogHeader, AlertDialogMedia, AlertDialogOverlay, AlertDialogPortal,
        AlertDialogSize, AlertDialogTitle,
    },
    data::{Attributes, DataAttributes, Presence, Reading},
    dialog::{
        DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogOverlay, DialogPortal,
        DialogTitle,
    },
    sheet::{
        SheetContent, SheetContentProps, SheetDescription, SheetFooter, SheetHeader, SheetSide,
        SheetTitle,
    },
    style::Style,
    theme::{Mode, Theme},
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::Rect,
    layout::StyleExt,
    lib::taffy::{GridPlacement, LengthPercentage},
    macros::component,
    testing::{settled_semantic_snapshot, with_build_context},
    var::{State, StateCell},
};
use serde_json::Value;
use std::rc::Rc;

fn reports() -> Value {
    serde_json::from_str::<Value>(include_str!(
        "../../../tests/fixtures/popup-structure-browser.json"
    ))
    .unwrap()["reports"]
        .take()
}

fn slot(ctx: &mut BuildContext, part: &impl Widget, sample: &Value, key: &str) {
    let data = Reading::new(ctx, Rc::downgrade(&part.get_base().get_redraw_signal()));
    let expected = sample["slots"][key].as_str().unwrap();
    assert_eq!(
        data.value(ctx, part.id(), "slot").as_deref(),
        Some(expected),
        "{key}"
    );
}

fn surface<W: Widget + StyleExt + 'static>(
    ctx: &mut BuildContext,
    dialog: &DialogContent<W>,
    sample: &Value,
) {
    slot(ctx, dialog.root.content.popup.as_ref(), sample, "content");
    slot(ctx, dialog.root.surface.as_ref(), sample, "portal");
    slot(ctx, dialog.root.content.overlay.as_ref(), sample, "overlay");
    let data = Reading::new(ctx, Rc::downgrade(&dialog.get_base().get_redraw_signal()));
    for key in ["size", "side"] {
        assert_eq!(
            data.value(ctx, dialog.popup_id(), key).as_deref(),
            sample[key].as_str(),
            "{key}"
        );
    }
}

#[test]
fn popup_slots_and_live_side_or_size_follow_the_actual_surface() {
    with_build_context(|ctx| {
        let oracle = reports();
        let theme = Theme::default();
        let mut dialog = DialogContent::<Rect>::build(ctx).unwrap();
        dialog
            .configure(ctx, &theme, Default::default(), Default::default())
            .unwrap();
        surface(ctx, &dialog, &oracle["nova/dialog"]["default"]["none"]);
        let mut sheet = SheetContent::<Rect>::build(ctx).unwrap();
        let side = StateCell::new(SheetSide::Right);
        sheet
            .configure(
                ctx,
                &theme,
                SheetContentProps {
                    side_source: Some(&side),
                    ..Default::default()
                },
                Default::default(),
            )
            .unwrap();
        for (edge, name) in [
            (SheetSide::Right, "right"),
            (SheetSide::Top, "top"),
            (SheetSide::Left, "left"),
            (SheetSide::Bottom, "bottom"),
        ] {
            side.set(edge);
            surface(ctx, &sheet.root, &oracle["nova/sheet"][name]["none"]);
        }
        sheet
            .configure(ctx, &theme, Default::default(), Default::default())
            .unwrap();
        side.set(SheetSide::Left);
        surface(ctx, &sheet.root, &oracle["nova/sheet"]["right"]["none"]);
        let mut alert = AlertDialogContent::<Rect>::build(ctx).unwrap();
        let size = StateCell::new(AlertDialogSize::Default);
        alert
            .configure(
                ctx,
                &theme,
                AlertDialogContentProps {
                    size_source: Some(&size),
                    ..Default::default()
                },
            )
            .unwrap();
        for (value, name) in [
            (AlertDialogSize::Default, "default"),
            (AlertDialogSize::Sm, "sm"),
        ] {
            size.set(value);
            surface(ctx, &alert.root, &oracle["nova/alert"][name]["none"]);
        }
        alert.configure(ctx, &theme, Default::default()).unwrap();
        size.set(AlertDialogSize::Default);
        size.set(AlertDialogSize::Sm);
        surface(ctx, &alert.root, &oracle["nova/alert"]["default"]["none"]);
    })
}

#[test]
fn independently_composed_parts_keep_their_recipe_names() {
    with_build_context(|ctx| {
        let oracle = reports();
        let dialog = &oracle["nova/dialog"]["default"]["none"];
        let sheet = &oracle["nova/sheet"]["right"]["none"];
        let alert = &oracle["nova/alert"]["default"]["native"];
        macro_rules! part {
            ($sample:expr,$ty:ty,$name:literal) => {{
                let widget = <$ty>::build(ctx).unwrap();
                slot(ctx, widget.as_ref(), $sample, $name);
            }};
        }
        part!(dialog, DialogTitle, "title");
        part!(dialog, DialogDescription, "description");
        part!(dialog, DialogHeader, "header");
        part!(dialog, DialogFooter, "footer");
        part!(dialog, DialogOverlay, "overlay");
        part!(sheet, SheetTitle, "title");
        part!(sheet, SheetDescription, "description");
        part!(sheet, SheetHeader, "header");
        part!(sheet, SheetFooter, "footer");
        part!(alert, AlertDialogTitle, "title");
        part!(alert, AlertDialogDescription, "description");
        part!(alert, AlertDialogHeader, "header");
        part!(alert, AlertDialogFooter, "footer");
        part!(alert, AlertDialogMedia, "media");
        part!(alert, AlertDialogOverlay, "overlay");
        let d = DialogPortal::<Rect>::build(ctx).unwrap();
        let a = AlertDialogPortal::<Rect>::build(ctx).unwrap();
        slot(ctx, d.surface.as_ref(), dialog, "portal");
        slot(ctx, a.surface.as_ref(), alert, "portal");
    })
}

#[test]
fn shared_window_layers_publish_only_the_owning_recipes_portal_slot() {
    use crate::{
        context_menu::ContextMenuPortal, dropdown_menu::DropdownMenuPortal, menubar::MenubarPortal,
        toast::ToastPortal,
    };
    with_build_context(|ctx| {
        macro_rules! verify {
            ($ty:ty,$expected:expr) => {{
                let portal = <$ty>::build(ctx).unwrap();
                let data = Reading::new(ctx, Rc::downgrade(&portal.get_base().get_redraw_signal()));
                assert_eq!(data.value(ctx, portal.id(), "slot"), None);
                assert_eq!(
                    data.value(ctx, portal.surface.id(), "slot").as_deref(),
                    $expected
                );
            }};
        }
        verify!(ContextMenuPortal<Rect>, Some("context-menu-portal"));
        verify!(DropdownMenuPortal<Rect>, Some("dropdown-menu-portal"));
        verify!(MenubarPortal<Rect>, Some("menubar-portal"));
        verify!(ToastPortal<Rect>, Some("toast-portal"));
        verify!(crate::dialog::WindowPortal<Rect>, None);
    })
}

#[component(hierarchy:root {header {media wrapper {custom} portal title} sibling})]
struct Body {
    #[child]
    root: Rect,
    #[child]
    header: AlertDialogHeader,
    #[child]
    media: DataAttributes<AlertDialogMedia>,
    #[child]
    wrapper: Rect,
    #[child]
    custom: DataAttributes,
    #[child]
    portal: DialogPortal<DataAttributes>,
    #[child]
    title: AlertDialogTitle,
    #[child]
    sibling: DataAttributes,
}

#[test]
fn effective_media_slots_drive_the_real_header_tracks_and_title_column() {
    for (style, profile) in [(Style::Nova, "nova/alert"), (Style::Vega, "vega/alert")] {
        with_build_context(|ctx| {
            let theme = Theme::new(Mode::Light, style);
            let mut content = AlertDialogContent::<Body>::build(ctx).unwrap();
            let size = StateCell::new(AlertDialogSize::Default);
            content
                .configure(
                    ctx,
                    &theme,
                    AlertDialogContentProps {
                        size_source: Some(&size),
                        ..Default::default()
                    },
                )
                .unwrap();
            let body = &mut content.root.root.content.body;
            body.header
                .configure(ctx, &theme, Default::default())
                .unwrap();
            body.title
                .configure(ctx, &theme, "Review result", Default::default())
                .unwrap();
            body.media
                .root
                .configure(ctx, &theme, Default::default())
                .unwrap();
            let native = State::new(Attributes::default());
            let custom = State::new(Attributes::default());
            let sibling = State::new(Attributes::default());
            let portal = State::new(Attributes::default());
            body.media.configure(ctx, &native).unwrap();
            body.custom.configure(ctx, &custom).unwrap();
            body.sibling.configure(ctx, &sibling).unwrap();
            body.portal.content.configure(ctx, &portal).unwrap();
            body.custom.visible(false);
            body.sibling.visible(false);
            let present = StateCell::new(true);
            let _presence = Presence::new(ctx, body.wrapper.as_ref(), &present).unwrap();
            let header = body.header.id();
            let title = body.title.id();
            let oracle = &reports()[profile];
            let mut check = |size: &str, case: &str| {
                settled_semantic_snapshot(content.as_mut(), ctx, (960.0, 720.0)).unwrap();
                let sample = &oracle[size][case];
                let gap = sample["columnGap"].as_f64().unwrap() as f32;
                let column = match sample["titleColumn"].as_str().unwrap() {
                    "auto" => GridPlacement::Auto,
                    "2" => GridPlacement::Line(2.into()),
                    _ => unreachable!(),
                };
                assert_eq!(
                    ctx.tree.taffy_style(header).unwrap().gap.width,
                    LengthPercentage::length(gap),
                    "{profile} {size} {case}"
                );
                assert_eq!(
                    ctx.tree.taffy_style(title).unwrap().grid_column.start,
                    column,
                    "{profile} {size} {case}"
                );
            };
            let marker = || Attributes::default().with("slot", "alert-dialog-media");
            check("default", "native");
            native.set(Attributes::default().without("slot"));
            check("default", "removed");
            custom.set(marker());
            check("default", "custom");
            present.set(false);
            check("default", "none");
            present.set(true);
            check("default", "custom");
            custom.set(Attributes::default().with("slot", "unrelated"));
            sibling.set(marker());
            check("default", "sibling");
            sibling.set(Attributes::default());
            portal.set(marker());
            check("default", "portal");
            size.set(AlertDialogSize::Sm);
            custom.set(marker());
            check("sm", "custom");
            custom.set(Attributes::default());
            check("sm", "none");
            native.set(Attributes::default());
            check("sm", "native");
        })
    }
}
