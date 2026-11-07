use super::{QuestionnaireContext, QuestionnaireEvents, QuestionnaireProps, model::Model};
use crate::{bindings::Bindings, native_alias::native_alias, style::Style, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, DynChildrenHandle},
    hit_test::result::BoxHitTestResult,
    interaction::spatial_index::ClipRegion,
    layout::StyleExt,
    lib::taffy::LengthPercentage,
    macros::WidgetTrace,
    prelude::*,
    scene::scene_ctx::SceneCtx,
    semantics::SemanticRole,
};
use std::{collections::HashSet, rc::Rc};

#[derive(WidgetTrace)]
pub struct Questionnaire {
    #[widget_trace]
    inner: Box<DynChildren>,
    model: Rc<Model>,
    bindings: Bindings,
}
fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Questionnaire>> {
    let mut inner = DynChildren::build(ctx)?;
    inner
        .width(pct(100.0))
        .min_width(px(0.0))
        .flex_direction(flex_column())
        .semantic_role(SemanticRole::Group);
    let model = Model::new(ctx, inner.as_ref())?;
    let bindings = Bindings::default();
    bindings.attach(ctx, inner.id())?;
    Ok(Box::new(Questionnaire {
        inner,
        model,
        bindings,
    }))
}
fn before(
    root: &mut Questionnaire,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    // The build context may precede the window's first sizing transaction. Read the actual
    // logical viewport during prepare so the first frame uses the same breakpoint as resize.
    if let Some((width, _)) = ctx.viewport_size() {
        root.model.narrow.set_if_changed(width < 640.0);
    }
    root.model.prepare(ctx)?;
    root.inner.before_compute_layout(ctx, visible)
}
fn after(root: &mut Questionnaire, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    root.model.flush_focus(ctx);
    Ok(false)
}
fn hit(
    root: &Questionnaire,
    result: &mut BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    root.inner.hit_test(result, point, clip)
}
native_alias!([] Questionnaire => DynChildren, build:build, before:before, hit:hit, after:after);

impl Questionnaire {
    pub fn context(&self) -> QuestionnaireContext {
        self.model.context()
    }
    pub fn handle(&self) -> DynChildrenHandle {
        self.inner.handle()
    }
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        props: QuestionnaireProps,
        events: QuestionnaireEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.model.owner.validate(ctx)?;
        let mut names = HashSet::new();
        if let Some(items) = &props.items {
            for item in items {
                if item.name.trim().is_empty() || !names.insert(&item.name) {
                    return Err(anyhow::anyhow!(
                        "Questionnaire item definitions must have unique nonempty names"
                    )
                    .into());
                }
                let mut choices = HashSet::new();
                if !item
                    .choices
                    .iter()
                    .all(|choice| choices.insert(&choice.value))
                {
                    return Err(anyhow::anyhow!(
                        "Questionnaire choice definitions must have unique values in {}",
                        item.name
                    )
                    .into());
                }
            }
        }
        self.bindings.clear();
        let style = theme.style.clone();
        self.inner
            .gap(&self.bindings.cell([style.dependency()], move || {
                LengthPercentage::length(if style.get_val() == Style::Nova {
                    16.0
                } else {
                    24.0
                })
            }));
        self.model.configure(props, events);
        Ok(())
    }
}
