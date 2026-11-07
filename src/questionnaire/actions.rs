use super::{
    QuestionnaireContext,
    model::{Action, keyboard},
};
use crate::{
    bindings::Bindings,
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    style::Style,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    interaction::ActivationKeys,
    layout::StyleExt,
    lib::taffy::{self, Display, GridPlacement, GridTemplateComponent, LengthPercentageAuto, Line},
    macros::component,
    prelude::*,
    var::StateCell,
};
use std::rc::Rc;

#[component(hierarchy:root,initialize:initialize)]
pub struct QuestionnaireActions {
    #[child]
    pub root: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl QuestionnaireActions {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        questionnaire: &QuestionnaireContext,
    ) -> gfx_ui::errors::Result<()> {
        let model = questionnaire.model()?;
        model.owner.validate(ctx)?;
        ctx.validate_owner(self.id())?;
        self.bindings.clear();
        let narrow = model.narrow.clone();
        let style = theme.style.clone();
        let height = self
            .bindings
            .cell([narrow.dependency(), style.dependency()], move || {
                LengthPercentageAuto::length(if narrow.get_val() {
                    44.0
                } else if style.get_val() == Style::Nova {
                    32.0
                } else {
                    36.0
                })
            });
        let auto = GridTemplateComponent::Single(taffy::TrackSizingFunction {
            min: taffy::MinTrackSizingFunction::auto(),
            max: taffy::MaxTrackSizingFunction::auto(),
        });
        self.root
            .display(Display::Grid)
            .width(pct(100.0))
            .min_width(px(0.0))
            .min_height(&height)
            .gap(px(8.0))
            .align_items(align_center())
            .grid_template_columns(vec![
                GridTemplateComponent::Single(taffy::TrackSizingFunction {
                    min: taffy::MinTrackSizingFunction::length(0.0),
                    max: taffy::MaxTrackSizingFunction::fr(1.0),
                }),
                auto.clone(),
                auto,
            ]);
        Ok(())
    }
}

#[derive(Clone, Copy, Default)]
pub struct QuestionnaireActionProps<'a> {
    pub label: Option<&'a str>,
    pub variant: Option<ButtonVariant>,
    pub size: ButtonSize,
    pub disabled: Option<&'a StateCell<bool>>,
}

fn placement(index: i16) -> Line<GridPlacement> {
    Line {
        start: GridPlacement::Line(index.into()),
        end: GridPlacement::Auto,
    }
}

macro_rules! action {
    ($name:ident, $action:ident, $label:literal, $variant:ident, $column:literal) => {
        #[component(hierarchy:root,initialize:initialize)]
        pub struct $name {
            #[child]
            pub root: Button,
            #[default(Bindings::default())]
            bindings: Bindings,
        }
        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.bindings.attach(ctx, self.id())
            }
            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
                questionnaire: &QuestionnaireContext,
                props: QuestionnaireActionProps<'_>,
            ) -> gfx_ui::errors::Result<()> {
                let model = questionnaire.model()?;
                model.owner.validate(ctx)?;
                let weak = Rc::downgrade(&model);
                self.root.configure(
                    ctx,
                    theme,
                    ButtonProps {
                        label: props.label.unwrap_or($label),
                        variant: props.variant.unwrap_or(ButtonVariant::$variant),
                        size: props.size,
                        disabled: props.disabled,
                        activation_keys: ActivationKeys::Space,
                        ..Default::default()
                    },
                    ButtonEvents::new(move |event| {
                        if let Some(model) = weak.upgrade() {
                            model.act(&event.build_context()?, Action::$action)?;
                        }
                        Ok(())
                    }),
                )?;
                keyboard::install(self.root.root.as_mut(), ctx, &model, true);
                self.bindings.clear();
                let state = model.snapshot.clone();
                let shown = self.bindings.cell([state.dependency()], move || {
                    let s = state.get_val();
                    match Action::$action {
                        Action::Previous => s.total > 1 && !s.first,
                        Action::Skip => s.required == Some(false),
                        Action::Next => s.total > 1 && !s.last,
                        Action::Submit => s.total > 0 && s.last,
                        Action::Confirm => false,
                    }
                });
                let source = shown.clone();
                let display = self.bindings.cell([source.dependency()], move || {
                    if source.get_val() {
                        Display::Flex
                    } else {
                        Display::None
                    }
                });
                let narrow = model.narrow.clone();
                let height = self.bindings.cell([narrow.dependency()], move || {
                    LengthPercentageAuto::length(if narrow.get_val() { 44.0 } else { 0.0 })
                });
                self.root
                    .root
                    .display(&display)
                    .visible(&shown)
                    .min_height(&height)
                    .grid_row(placement(1))
                    .grid_column(placement($column))
                    .justify_self(Some(if $column == 1 {
                        align_start()
                    } else {
                        align_end()
                    }));
                Ok(())
            }
        }
    };
}
action!(QuestionnairePrevious, Previous, "Previous", Outline, 1);
action!(QuestionnaireSkip, Skip, "Skip", Outline, 2);
action!(QuestionnaireNext, Next, "Next", Default, 3);
action!(QuestionnaireSubmit, Submit, "Submit", Default, 3);
