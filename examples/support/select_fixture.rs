//! The same closed trigger cases as the pinned browser fixture; popup acceptance is separate.
#[path = "select_dynamic_fixture.rs"]
mod dynamic;
#[path = "select_hidden_items_fixture.rs"]
pub(crate) mod hidden_items;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{DynChildren, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        text::TextWeight,
    },
    select::*,
    style::Style,
    theme::{Mode, Theme},
};
const FRUITS: [&str; 6] = ["apple", "apricot", "banana", "blueberry", "cherry", "long"];
#[component(hierarchy:root {description select trigger})]
pub struct Case {
    #[child]
    pub(super) root: DynChildren,
    #[child]
    pub(super) description: Text,
    #[child]
    pub select: Select<String>,
    #[child]
    pub trigger: SelectTrigger<String, SelectValue>,
}
fn label(value: &str) -> String {
    match value {
        "apple" => "Apple",
        "apricot" => "Apricot",
        "banana" => "Banana",
        "blueberry" => "Blueberry",
        "cherry" => "Cherry",
        "long" => "A very long selection label with details",
        v if v.starts_with("option-") => {
            return format!("Option {}", v.trim_start_matches("option-"));
        }
        v => v,
    }
    .into()
}
impl Case {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        spec: &serde_json::Value,
        prefix: &str,
    ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        self.configure_with_final_focus(ctx, theme, spec, prefix, SelectFinalFocus::Auto)
    }

    pub fn configure_with_final_focus(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        spec: &serde_json::Value,
        prefix: &str,
        final_focus: SelectFinalFocus,
    ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        let name = spec["id"].as_str().unwrap();
        let id = format!("{prefix}-{name}");
        self.root
            .flex_direction(flex_column())
            .align_items(align_start())
            .width(px(220.))
            .gap(px(8.))
            .automation_id(format!("{id}-case"));
        self.description
            .text(name.to_owned())
            .font_size(12.)
            .line_height(16.)
            .weight(TextWeight::NORMAL);
        let mut state = if spec["multiple"] == true {
            SelectState::multiple_with(
                spec["value"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|v| v.as_str())
                    .map(str::to_owned)
                    .collect(),
                |v: &String| label(v),
            )
        } else {
            SelectState::single_with(spec["value"].as_str().map(str::to_owned), |v: &String| {
                label(v)
            })
        };
        if spec["controlled"] == true {
            state = SelectState::controlled_with(state.value.clone(), |v: &String| label(v));
        }
        state.disabled.set(spec["disabled"] == true);
        state.modal.set(spec["modal"].as_bool().unwrap_or(true));
        state.read_only.set(spec["readOnly"] == true);
        state.invalid.set(spec["invalid"] == true);
        let cancel_value = spec["cancelValue"] == true;
        let cancel_open = spec["cancelOpen"] == true;
        let reports = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let output = gfx_ui_shadcn::gfx_ui::var::State::new("[]".to_owned());
        self.root.semantic_value(&output);
        let report = std::rc::Rc::new(
            move |kind: &str, value: serde_json::Value, reason: SelectChangeReason| {
                reports.borrow_mut().push(
                    serde_json::json!({"kind":kind,"value":value,"reason":format!("{reason:?}")}),
                );
                output.set(serde_json::to_string(&*reports.borrow()).unwrap());
            },
        );
        let value_report = report.clone();
        self.select.configure(
            ctx,
            &state,
            SelectEvents {
                on_value_change: Some(std::rc::Rc::new(move |value, e| {
                    let value = match value {
                        SelectSelection::Single(value) => serde_json::json!(value),
                        SelectSelection::Multiple(values) => serde_json::json!(values),
                    };
                    value_report("value", value, e.reason);
                    if cancel_value {
                        e.cancel();
                    }
                    Ok(())
                })),
                on_open_change: Some(std::rc::Rc::new(move |open, e| {
                    report("open", serde_json::json!(open), e.reason);
                    if cancel_open {
                        e.cancel();
                    }
                    Ok(())
                })),
                ..Default::default()
            },
        )?;
        let menu_id = id.clone();
        let long = spec["longList"] == true;
        let calculated_offsets = spec["calculatedOffsets"] == true;
        let theme_for_menu = theme.clone();
        let mut props = SelectContentProps {
            align_item_with_trigger: spec["alignItemWithTrigger"]
                .as_bool()
                .unwrap_or_else(|| std::env::var("SHADCN_SELECT_ALIGN").as_deref() != Ok("false")),
            ..Default::default()
        };
        props.position.side = match spec["side"].as_str() {
            Some("top") => Side::Top,
            Some("right") => Side::Right,
            Some("left") => Side::Left,
            _ => Side::Bottom,
        };
        let hide = &spec["hideBeforeOpen"];
        let visibility = (spec["hiddenItems"] == true || hide.is_array())
            .then(|| hidden_items::Controls::register(ctx, self.root.id(), &id, FRUITS))
            .transpose()?;
        if let Some(visibility) = &visibility
            && let (Some(target), Some(property)) = (hide[0].as_str(), hide[1].as_str())
        {
            visibility.hide(target, property)?;
        }
        self.select
            .set_content::<Menu, _>(ctx, theme, props, move |content, ctx, context| {
                content.set_final_focus(final_focus.clone());
                if calculated_offsets {
                    content.position_offsets().set(
                        PositionOffsets::default()
                            .with_side(|candidate| {
                                candidate.anchor.height / 2.
                                    + if candidate.side == Side::Top { 8. } else { 20. }
                                    + if candidate.positioner.height < 300. {
                                        12.
                                    } else {
                                        0.
                                    }
                            })
                            .with_align(|candidate| {
                                candidate.positioner.width / 10.
                                    + if candidate.side == Side::Top { -5. } else { 5. }
                            }),
                    );
                }
                content
                    .popup_mut()
                    .automation_id(format!("{menu_id}-content"));
                content.body_mut().configure(
                    ctx,
                    &theme_for_menu,
                    context,
                    &menu_id,
                    long,
                    visibility.as_ref(),
                )
            })?;
        let context = self.select.context();
        self.trigger.configure(
            ctx,
            theme,
            &context,
            SelectTriggerProps {
                size: if spec["size"] == "sm" {
                    SelectSize::Sm
                } else {
                    SelectSize::Default
                },
                accessible_name: Some(name),
                ..Default::default()
            },
        )?;
        self.trigger
            .width(px(220.))
            .automation_id(format!("{id}-trigger"));
        self.trigger
            .content_mut()
            .configure(ctx, &context, "Choose fruit")?;
        self.trigger
            .content_mut()
            .automation_id(format!("{id}-value"));
        Ok(())
    }
}
pub fn populate(root: &mut DynChildren, style: Style) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    root.surface_mut()
        .color(gfx_ui_shadcn::gfx_ui::Color::WHITE);
    root.flex_direction(flex_row())
        .width(px(1040.))
        .height(px(1100.));
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("../../tests/fixtures/select-cases.json")).unwrap();
    for (prefix, mode) in [("light", Mode::Light), ("dark", Mode::Dark)] {
        if std::env::var("SHADCN_SELECT_MODE").is_ok_and(|m| m != prefix) {
            continue;
        }
        let theme = Theme::new(mode, style);
        theme
            .motion
            .set(gfx_ui_shadcn::gfx_ui::motion::MotionPolicy::Instant);
        let cases = cases.clone();
        root.handle()
            .push_with::<DynChildren, _>(move |column, ctx| {
                column
                    .width(px(520.))
                    .height(px(1100.))
                    .flex_shrink(0.)
                    .flex_direction(flex_column())
                    .align_items(align_start())
                    .gap(px(20.))
                    .pad_left(px(24.))
                    .pad_right(px(24.))
                    .pad_top(px(24.))
                    .pad_bottom(px(24.));
                column
                    .surface_mut()
                    .color(theme.tokens.get_val().background);
                theme.provide_text_style(ctx, column.id())?;
                for spec in cases.as_array().unwrap() {
                    if std::env::var("SHADCN_SELECT_CASE").is_ok_and(|name| spec["id"] != name) {
                        continue;
                    }
                    let mut spec = spec.clone();
                    if let Ok(value) = std::env::var("SHADCN_SELECT_VALUE") {
                        spec["value"] = serde_json::Value::String(value);
                    }
                    let theme = theme.clone();
                    column
                        .handle()
                        .push_with::<Case, _>(move |case, ctx| {
                            case.configure(ctx, &theme, &spec, prefix)
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
    }
    Ok(())
}

#[component(hierarchy:root {group {heading items separator}})]
pub struct Menu {
    #[child]
    pub(super) root: DynChildren,
    #[child]
    group: SelectGroup,
    #[child]
    heading: SelectLabel,
    #[child]
    items: DynChildren,
    #[child]
    separator: SelectSeparator,
}
impl Menu {
    pub(crate) fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &SelectContext<String>,
        id: &str,
        long: bool,
        visibility: Option<&hidden_items::Controls>,
    ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        self.root
            .width(pct(100.))
            .flex_direction(flex_column())
            .gap(px(0.));
        self.group
            .width(pct(100.))
            .flex_shrink(0.)
            .automation_id(format!("{id}-group"));
        if let Some(visibility) = visibility {
            visibility.bind(self.group.as_mut(), "group");
        }
        self.heading
            .configure(ctx, theme, &self.group.context(), "Fruits")?;
        self.heading.automation_id(format!("{id}-label"));
        self.separator.configure(ctx, theme)?;
        self.separator.automation_id(format!("{id}-separator"));
        self.items
            .width(pct(100.))
            .flex_direction(flex_column())
            .gap(px(0.));
        if long && std::env::var_os("SHADCN_SELECT_DYNAMIC").is_some() {
            return dynamic::configure(ctx, &mut self.root, &self.items, theme, context, id);
        }
        let values: Vec<String> = if long {
            (0..60).map(|i| format!("option-{i}")).collect()
        } else {
            FRUITS.into_iter().map(str::to_owned).collect()
        };
        for value in values {
            let label = if long {
                format!("Option {}", value.trim_start_matches("option-"))
            } else {
                label(&value)
            };
            let theme = theme.clone();
            let context = context.clone();
            let id = format!("{id}-{value}");
            let visibility = visibility.cloned();
            self.items
                .handle()
                .push_with::<SelectItem<String>, _>(move |item, ctx| {
                    if let Some(visibility) = visibility {
                        visibility.bind(item.as_mut(), &value);
                    }
                    let disabled = gfx_ui_shadcn::gfx_ui::var::StateCell::new(value == "apricot");
                    item.configure(
                        ctx,
                        &theme,
                        &context,
                        SelectItemProps {
                            value,
                            label: &label,
                            disabled: Some(&disabled),
                        },
                    )?;
                    item.automation_id(id);
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
        }
        Ok(())
    }
}
