//! One retained assembly shared by headless relations and physical mouse regressions.
use gfx_ui_shadcn::{
    accordion::*,
    collapsible::*,
    gfx_ui::{
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect, Text},
        errors::Result,
        ids::ElementId,
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationValue, SemanticValue},
        var::State,
    },
    label::{Label, LabelProps},
    select::*,
    tabs::*,
    theme::Theme,
    toggle::{Toggle, ToggleEvents, ToggleProps, ToggleState},
};
use std::collections::BTreeMap;

type Clicks = State<BTreeMap<&'static str, u32>>;

fn bind_label(
    ctx: &mut BuildContext,
    theme: &Theme,
    label: &mut Label,
    id: &str,
    target: Option<ElementId>,
) -> Result<()> {
    label.configure(
        ctx,
        theme,
        LabelProps {
            target,
            text: &format!("Label for {id}"),
            has_custom_content: target.is_none(),
            ..Default::default()
        },
    )?;
    label.automation_id(format!("label-{id}"));
    label.text.automation_id(format!("caption-{id}"));
    Ok(())
}

fn observe(ctx: &mut BuildContext, widget: &mut impl Widget, id: &'static str, clicks: &Clicks) {
    widget.automation_id(id);
    let clicks = clicks.clone();
    widget.on_activated(ctx, move |_| {
        clicks.update(|values| *values.entry(id).or_default() += 1);
        Ok(())
    });
}

#[component(hierarchy:row {label toggle})]
struct ToggleRow {
    #[child]
    row: Rect,
    #[child]
    label: Label,
    #[child]
    toggle: Toggle,
}

impl ToggleRow {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        id: &'static str,
        props: ToggleProps<'_>,
        disabled: bool,
        clicks: &Clicks,
    ) -> Result<()> {
        self.row
            .flex_direction(flex_column())
            .align_items(align_start());
        let state = ToggleState::default();
        state.disabled.set(disabled);
        self.toggle
            .configure(ctx, theme, &state, props, ToggleEvents::default())?;
        observe(ctx, self.toggle.as_mut(), id, clicks);
        bind_label(ctx, theme, self.label.as_mut(), id, Some(self.toggle.id()))
    }
}

#[component(hierarchy:root {trigger panel})]
struct AccordionBody {
    #[child]
    root: Rect,
    #[child]
    trigger: AccordionTrigger,
    #[child]
    panel: AccordionContent,
}

#[component(hierarchy:root {
    toggle
    disabled
    authored
    nonnative
    collapsible {collapse_label collapse_trigger collapse_panel}
    accordion {accordion_label accordion_item}
    select_row {select select_label select_trigger}
    tabs {tab_label tabs_list {other_tab named_tab} tab_panel}
})]
pub struct Fixture {
    #[child]
    root: Rect,
    #[child]
    toggle: Label,
    #[child]
    disabled: ToggleRow,
    #[child]
    authored: ToggleRow,
    #[child]
    nonnative: ToggleRow,
    #[child]
    collapsible: Collapsible,
    #[child]
    collapse_label: Label,
    #[child]
    collapse_trigger: CollapsibleTrigger,
    #[child]
    collapse_panel: CollapsibleContent,
    #[child]
    accordion: Accordion,
    #[child]
    accordion_label: Label,
    #[child]
    accordion_item: AccordionItem<AccordionBody>,
    #[child]
    select_row: Rect,
    #[child]
    select: Select,
    #[child]
    select_label: Label,
    #[child]
    select_trigger: SelectTrigger<String, SelectValue>,
    #[child]
    tabs: Tabs,
    #[child]
    tab_label: Label,
    #[child]
    tabs_list: TabsList,
    #[child]
    other_tab: TabsTrigger,
    #[child]
    named_tab: TabsTrigger,
    #[child]
    tab_panel: TabsContent,
    #[default(State::new(BTreeMap::new()))]
    clicks: Clicks,
}

impl WidgetInit for Fixture {
    type Args<'a> = Theme;

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, theme: Theme) -> anyhow::Result<()> {
        theme.motion.set(MotionPolicy::Instant);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .gap(px(8.))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.id())?;
        let clicks = self.clicks.clone();
        self.root
            .automation_id("counts")
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(serde_json::to_string(&*clicks.get_ref()).unwrap())
            }));

        bind_label(ctx, &theme, self.toggle.as_mut(), "toggle", None)?;
        let clicks = self.clicks.clone();
        let toggle_theme = theme.clone();
        self.toggle
            .content
            .handle()
            .push_with::<Toggle, _>(move |toggle, ctx| {
                toggle.configure(
                    ctx,
                    &toggle_theme,
                    &ToggleState::default(),
                    ToggleProps {
                        label: "Inner toggle",
                        ..Default::default()
                    },
                    ToggleEvents::default(),
                )?;
                observe(ctx, toggle.as_mut(), "toggle", &clicks);
                Ok(())
            })?;
        for (row, id, label, disabled, authored_name, native_button) in [
            (
                self.disabled.as_mut(),
                "toggle-disabled",
                "Disabled",
                true,
                None,
                true,
            ),
            (
                self.authored.as_mut(),
                "toggle-authored",
                "Inner authored",
                false,
                Some("Author name"),
                true,
            ),
            (
                self.nonnative.as_mut(),
                "toggle-nonnative",
                "Inner nonnative",
                false,
                None,
                false,
            ),
        ] {
            row.configure(
                ctx,
                &theme,
                id,
                ToggleProps {
                    label,
                    accessible_name: authored_name,
                    native_button,
                    ..Default::default()
                },
                disabled,
                &self.clicks,
            )?;
        }

        self.collapsible.configure(
            ctx,
            &CollapsibleState::default(),
            CollapsibleEvents::default(),
        )?;
        let collapse = self.collapsible.context();
        self.collapse_trigger
            .configure(ctx, &collapse, CollapsibleTriggerProps::default())?;
        self.collapse_trigger
            .content_mut()
            .handle()
            .push_with::<Text, _>(|text, _| {
                text.text("Inner collapse".to_owned());
                Ok(())
            })?;
        self.collapse_panel.configure::<Text, _>(
            ctx,
            &collapse,
            CollapsibleContentProps::default(),
            text("Open"),
        )?;
        observe(
            ctx,
            self.collapse_trigger.as_mut(),
            "collapsible",
            &self.clicks,
        );
        bind_label(
            ctx,
            &theme,
            self.collapse_label.as_mut(),
            "collapsible",
            Some(self.collapse_trigger.id()),
        )?;

        self.accordion
            .configure(ctx, &AccordionState::default(), AccordionEvents::default())?;
        self.accordion_item.configure(
            ctx,
            &theme,
            &self.accordion.context(),
            AccordionItemProps {
                value: Some("item"),
                ..Default::default()
            },
            AccordionItemEvents::default(),
        )?;
        let accordion_item = self.accordion_item.context();
        let body = self.accordion_item.content.as_mut();
        body.root.width(pct(100.)).flex_direction(flex_column());
        body.trigger.header_mut().width(pct(100.));
        body.trigger.configure(
            ctx,
            &theme,
            &accordion_item,
            AccordionTriggerProps {
                has_custom_content: true,
                ..Default::default()
            },
        )?;
        body.trigger
            .content_mut()
            .handle()
            .push_with::<Text, _>(|text, _| {
                text.text("Inner accordion".to_owned());
                Ok(())
            })?;
        body.panel.configure::<Text, _>(
            ctx,
            &theme,
            &accordion_item,
            AccordionContentProps::default(),
            text("Open"),
        )?;
        observe(ctx, body.trigger.button_mut(), "accordion", &self.clicks);
        bind_label(
            ctx,
            &theme,
            self.accordion_label.as_mut(),
            "accordion",
            Some(body.trigger.control_id()),
        )?;

        self.select_row
            .flex_direction(flex_column())
            .align_items(align_start());
        self.select
            .configure(ctx, &SelectState::default(), SelectEvents::default())?;
        let select = self.select.context();
        self.select_trigger
            .configure(ctx, &theme, &select, SelectTriggerProps::default())?;
        self.select_trigger
            .content_mut()
            .configure(ctx, &select, "Inner select")?;
        observe(ctx, self.select_trigger.as_mut(), "select", &self.clicks);
        bind_label(
            ctx,
            &theme,
            self.select_label.as_mut(),
            "select",
            Some(self.select_trigger.id()),
        )?;
        let item_theme = theme.clone();
        self.select.set_content::<DynChildren, _>(
            ctx,
            &theme,
            SelectContentProps {
                align_item_with_trigger: false,
                ..Default::default()
            },
            move |popup, _, context| {
                popup.popup_mut().automation_id("select-popup");
                let context = context.clone();
                let theme = item_theme.clone();
                popup
                    .body_mut()
                    .handle()
                    .push_with::<SelectItem, _>(move |item, ctx| {
                        item.configure(
                            ctx,
                            &theme,
                            &context,
                            SelectItemProps::new("one".to_owned(), "One"),
                        )?;
                        item.automation_id("select-option");
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            },
        )?;

        self.tabs
            .configure(ctx, &TabsState::new(Some(0)), TabsEvents::default())?;
        let tabs = self.tabs.context();
        self.tabs_list
            .configure(ctx, &theme, &tabs, &TabsListState::default(), None)?;
        let list = self.tabs_list.context()?;
        self.other_tab.configure(
            ctx,
            &theme,
            &list,
            TabsTriggerProps {
                value: 0,
                label: "Other",
                accessible_name: None,
                disabled: None,
            },
        )?;
        self.named_tab.configure(
            ctx,
            &theme,
            &list,
            TabsTriggerProps {
                value: 1,
                label: "Inner tab",
                accessible_name: None,
                disabled: None,
            },
        )?;
        self.tab_panel.configure::<Text, _>(
            ctx,
            &tabs,
            TabsContentProps::new(1),
            text("Selected"),
        )?;
        observe(ctx, self.named_tab.as_mut(), "tab", &self.clicks);
        bind_label(
            ctx,
            &theme,
            self.tab_label.as_mut(),
            "tab",
            Some(self.named_tab.id()),
        )?;
        Ok(())
    }
}

fn text(value: &'static str) -> impl Fn(&mut Box<Text>, &mut BuildContext) -> Result<()> {
    move |text, _| {
        text.text(value.to_owned());
        Ok(())
    }
}
