mod model;
use super::{
    QuestionnaireContext, QuestionnaireItemSnapshot, QuestionnaireStatusHandler,
    answer::{Answer, AnswerLease},
    model::Model,
};
use crate::{bindings::Bindings, owner::Owner, style::Style, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    ids::ElementId,
    layout::StyleExt,
    lib::taffy::{Display, LengthPercentage},
    macros::component,
    prelude::*,
    semantics::{SemanticRole, SemanticTargets},
    var::StateCell,
};
pub(super) use model::{Item, TextPart};
use std::rc::{Rc, Weak};

#[derive(Clone, Default)]
pub struct QuestionnaireItemProps<'a> {
    pub name: &'a str,
    pub disabled: StateCell<bool>,
    pub invalid: StateCell<bool>,
    pub required: StateCell<bool>,
    pub multiple: StateCell<bool>,
    pub on_status_change: Option<QuestionnaireStatusHandler>,
}
#[derive(Clone)]
pub struct QuestionnaireItemContext(Weak<Item>);
impl QuestionnaireItemContext {
    pub(super) fn item(&self) -> anyhow::Result<Rc<Item>> {
        self.0
            .upgrade()
            .filter(|item| item.live())
            .ok_or_else(|| anyhow::anyhow!("QuestionnaireItem has retired"))
    }
    pub fn snapshot(&self) -> anyhow::Result<QuestionnaireItemSnapshot> {
        Ok(self.item()?.view.get_val())
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct QuestionnaireItem {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    item: Option<Rc<Item>>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    owner: Option<Owner>,
}
impl QuestionnaireItem {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "QuestionnaireItem")?);
        self.bindings.attach(ctx, self.id())
    }
    pub fn context(&self) -> anyhow::Result<QuestionnaireItemContext> {
        Ok(QuestionnaireItemContext(Rc::downgrade(
            self.item
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("QuestionnaireItem is not configured"))?,
        )))
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &QuestionnaireContext,
        props: QuestionnaireItemProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        if props.name.trim().is_empty() {
            return Err(anyhow::anyhow!("QuestionnaireItem needs a name").into());
        }
        let model = context.model()?;
        model.owner.validate(ctx)?;
        self.owner.as_ref().unwrap().validate(ctx)?;
        let item = if let Some(item) = &self.item
            && item.live()
            && item.name == props.name
            && item.model.ptr_eq(&Rc::downgrade(&model))
        {
            item.clone()
        } else {
            let item = Item::new(ctx, self.root.as_ref(), &model, props.name)?;
            if let Some(previous) = self.item.replace(item.clone()) {
                previous.retire();
            }
            model.register_item(&item);
            item
        };
        item.configure(props);
        self.root.drop_events(ctx)?;
        super::model::keyboard::install(self.root.as_mut(), ctx, &model, false);
        self.bindings.clear();
        let state = item.view.clone();
        let active = self
            .bindings
            .cell([state.dependency()], move || state.get_val().active);
        let state = active.clone();
        let display = self.bindings.cell([state.dependency()], move || {
            if state.get_val() {
                Display::Flex
            } else {
                Display::None
            }
        });
        let style = theme.style.clone();
        let gap = self.bindings.cell([style.dependency()], move || {
            LengthPercentage::length(if style.get_val() == Style::Nova {
                16.0
            } else {
                20.0
            })
        });
        let state = item.view.clone();
        let invalid = self
            .bindings
            .cell([state.dependency()], move || state.get_val().invalid);
        let state = item.view.clone();
        let required = self
            .bindings
            .cell([state.dependency()], move || state.get_val().required);
        let title = item.title.clone();
        let descriptions = item.descriptions.clone();
        self.root
            .width(pct(100.0))
            .min_width(px(0.0))
            .display(&display)
            .visible(&active)
            .flex_direction(flex_column())
            .gap(&gap)
            .semantic_role(SemanticRole::Group)
            .semantic_required(&required)
            .semantic_invalid(&invalid)
            .semantic_labelled_by(SemanticTargets::computed(move || title.get_ref().clone()))
            .semantic_described_by(SemanticTargets::computed(move || {
                descriptions.get_ref().clone()
            }));
        let handle = self.root.interaction_handle();
        handle.set_focus_target(true);
        handle.set_tab_stop(false);
        Ok(())
    }
}
