use super::*;
use crate::{
    data::Reading,
    dropdown_menu::{
        DropdownMenu, DropdownMenuRadioGroup, DropdownMenuRadioState, model::MenuRecipe,
    },
};
use gfx_ui::testing::with_build_context;
use serde_json::Value;

fn assert_row(ctx: &mut BuildContext, row: &impl Widget, sample: &Value) {
    let data = Reading::new(ctx, Rc::downgrade(&row.get_base().get_redraw_signal()));
    assert!(sample.is_object());
    for key in [
        "slot",
        "variant",
        "inset",
        "checked",
        "unchecked",
        "highlighted",
        "disabled",
        "popup-open",
    ] {
        let field = if key == "popup-open" {
            "popupOpen"
        } else {
            key
        };
        assert_eq!(
            data.value(ctx, row.id(), key).as_deref(),
            sample[field].as_str(),
            "{key} in {sample}"
        );
    }
}

#[test]
fn menu_rows_follow_their_recipe_and_live_state_without_replacing_the_widget() {
    let browser: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/menu-actions-browser.json"
    ))
    .unwrap();
    for (recipe, family) in [
        (MenuRecipe::Dropdown, "dropdown"),
        (MenuRecipe::Context, "context"),
        (MenuRecipe::Menubar, "bar"),
    ] {
        let samples = &browser["reports"][family];
        with_build_context(|ctx| {
            let theme = Theme::default();
            let root = DropdownMenu::build(ctx).unwrap();
            let menu = root.context();
            menu.model().unwrap().recipe.set(recipe);
            let mut item = DropdownMenuItem::build(ctx).unwrap();
            let disabled = StateCell::new(true);
            item.configure(
                ctx,
                &theme,
                &menu,
                DropdownMenuItemProps {
                    inset: true,
                    variant: DropdownMenuItemVariant::Destructive,
                    disabled: Some(&disabled),
                    ..DropdownMenuItemProps::new("Remove")
                },
                Default::default(),
            )
            .unwrap();
            assert_row(ctx, item.as_ref(), &samples["remove"]);
            item.configure(
                ctx,
                &theme,
                &menu,
                DropdownMenuItemProps::new("Save"),
                Default::default(),
            )
            .unwrap();
            disabled.set(false);
            disabled.set(true);
            item.focused.set(true);
            assert_row(ctx, item.as_ref(), &samples["command"]);
            let mut check = DropdownMenuCheckboxItem::build(ctx).unwrap();
            let state = DropdownMenuCheckboxState::default();
            check
                .configure(
                    ctx,
                    &theme,
                    &menu,
                    DropdownMenuItemProps::new("Grid"),
                    &state,
                    Default::default(),
                )
                .unwrap();
            assert_row(ctx, check.as_ref(), &samples["grid"]);
            state.checked.set(true);
            assert_row(ctx, check.as_ref(), &samples["gridBlurred"]);
            let mut group = DropdownMenuRadioGroup::<&str>::build(ctx).unwrap();
            let sort = DropdownMenuRadioState::new(Some("name"));
            group
                .configure(ctx, &menu, &sort, Default::default())
                .unwrap();
            assert_row(ctx, group.as_ref(), &samples["sort"]);
            let mut item = DropdownMenuRadioItem::build(ctx).unwrap();
            item.configure(
                ctx,
                &theme,
                &group.context(),
                "date",
                DropdownMenuItemProps::new("Date"),
            )
            .unwrap();
            assert_row(ctx, item.as_ref(), &samples["date"]);
            sort.value.set(Some("date"));
            assert_row(ctx, item.as_ref(), &samples["dateBlurred"]);
            assert!(
                item.configure(
                    ctx,
                    &theme,
                    &group.context(),
                    "name",
                    DropdownMenuItemProps::new(" ")
                )
                .is_err()
            );
            sort.value.set(Some("name"));
            assert_row(ctx, item.as_ref(), &samples["date"]);
            sort.value.set(Some("date"));
            sort.disabled.set(true);
            assert_row(ctx, group.as_ref(), &samples["locked"]);
            assert_row(ctx, item.as_ref(), &samples["red"]);
            let replacement = DropdownMenuRadioState::new(Some("name"));
            group
                .configure(ctx, &menu, &replacement, Default::default())
                .unwrap();
            sort.disabled.set(false);
            sort.disabled.set(true);
            assert_row(ctx, item.as_ref(), &samples["date"]);
            let own = StateCell::new(true);
            item.configure(
                ctx,
                &theme,
                &group.context(),
                "date",
                DropdownMenuItemProps {
                    disabled: Some(&own),
                    ..DropdownMenuItemProps::new("Date")
                },
            )
            .unwrap();
            replacement.value.set(Some("date"));
            replacement.disabled.set(true);
            replacement.disabled.set(false);
            assert_row(ctx, item.as_ref(), &samples["red"]);
            own.set(false);
            assert_row(ctx, item.as_ref(), &samples["dateBlurred"]);
        });
    }
}

#[test]
fn submenu_trigger_tracks_expansion_separately_from_row_focus() {
    let browser: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/menu-actions-browser.json"
    ))
    .unwrap();
    with_build_context(|ctx| {
        let child = DropdownMenu::build(ctx).unwrap();
        let kind = Kind::Submenu {
            child: child.context(),
            hover: Default::default(),
        };
        let item = DropdownMenuItem::build(ctx).unwrap();
        let open = StateCell::new(false);
        for (recipe, family) in [
            (MenuRecipe::Dropdown, "dropdown"),
            (MenuRecipe::Context, "context"),
            (MenuRecipe::Menubar, "bar"),
        ] {
            let samples = &browser["reports"][family];
            item.bindings.clear();
            item.bind_attributes(
                ctx,
                recipe,
                &kind,
                &DropdownMenuItemProps::new("More"),
                &StateCell::new(false),
                &open,
            )
            .unwrap();
            assert_row(ctx, item.as_ref(), &samples["more"]);
            open.set(true);
            assert_row(ctx, item.as_ref(), &samples["expanded"]);
            open.set(false);
        }
    })
}
