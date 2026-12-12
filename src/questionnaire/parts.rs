use super::{
    QuestionnaireChoiceContext, QuestionnaireContext, QuestionnaireItemContext,
    QuestionnaireSnapshot, item::TextPart,
};
use crate::{
    bindings::Bindings,
    owner::Owner,
    style::Style,
    theme::{FONT_FAMILY, Theme, Tokens},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Text},
    layout::StyleExt,
    lib::taffy::{Display, LengthPercentageAuto},
    macros::component,
    prelude::*,
    semantics::{SemanticNumericRange, SemanticRole},
    text::{TextStyle, TextWeight, TextWrapStyle},
    var::VarArg,
};

macro_rules! part {
    ($name:ident => $root:ident $(, $wrap:ident)?) => {
        #[component(hierarchy:root,initialize:initialize)]
        pub struct $name {
            #[child]
            pub root: $root,
            #[default(Bindings::default())]
            bindings: Bindings,
            #[default(None)]
            owner: Option<Owner>,
        }
        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.owner = Some(Owner::new(ctx, self.root.as_ref(), stringify!($name))?);
                $(
                    ctx.provide_default_text_style(
                        self.id(),
                        TextStyle {
                            wrap_style: Some(TextWrapStyle::$wrap),
                            ..Default::default()
                        },
                    )?;
                )?
                self.bindings.attach(ctx, self.id())
            }
        }
    };
}
part!(QuestionnaireProgress => Text);
// The source applies text-pretty to these parts. Keep it as a recipe so authored
// wrap styles still win and the shared text layout owns line breaking.
part!(QuestionnaireTitle => Text, Pretty);
part!(QuestionnaireDescription => Text, Pretty);
part!(QuestionnaireError => Text);
part!(QuestionnaireChoiceDescription => Text);
part!(QuestionnaireChoices => DynChildren);

pub(super) fn paint(
    theme: &Theme,
    bindings: &Bindings,
    pick: fn(Tokens) -> Color,
) -> gfx_ui::var::Derived<Brush> {
    let t = theme.tokens.clone();
    bindings.value([t.dependency()], move || Brush::Solid(pick(t.get_val())))
}

fn step_label(reading: QuestionnaireSnapshot) -> String {
    format!("Question {} of {}", reading.current, reading.total)
}

impl QuestionnaireProgress {
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        questionnaire: &QuestionnaireContext,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_with_formatter(ctx, theme, questionnaire, step_label)
    }
    pub fn configure_with_formatter(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        questionnaire: &QuestionnaireContext,
        format: impl Fn(QuestionnaireSnapshot) -> String + 'static,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let model = questionnaire.model()?;
        model.owner.validate(ctx)?;
        self.bindings.clear();
        let state = model.snapshot.clone();
        let text = self.bindings.value([state.dependency()], move || {
            let state = state.get_val();
            if state.total > 0 {
                format(state)
            } else {
                String::new()
            }
        });
        let state = model.snapshot.clone();
        let semantics = self.root.semantics_handle();
        self.bindings.watch(&state, move |state| {
            if let Ok(range) = SemanticNumericRange::new(1.0, state.total as f64) {
                semantics.set_numeric_range(range);
                semantics.set_value(state.current as f64);
                // The source keeps the generated spoken step label when callers replace its text.
                semantics.set_value_text(step_label(state));
            } else {
                semantics.clear_numeric_range();
                semantics.clear_value();
                semantics.clear_value_text();
            }
        });
        self.root
            .text(text.clone())
            .family(FONT_FAMILY)
            .font_size(12.0)
            .line_height(16.0)
            .weight(TextWeight::MEDIUM)
            .color(paint(theme, &self.bindings, |t| t.muted_foreground))
            .min_height(px(16.0))
            // 14ch at 12px in the pinned Inter font with tabular figures.
            .min_width(px(108.4375))
            .align_self(Some(align_start()))
            .semantic_role(SemanticRole::ProgressBar)
            .accessible_name("Questionnaire progress");
        Ok(())
    }
}

impl QuestionnaireTitle {
    pub fn configure<'a>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        question: &QuestionnaireItemContext,
        text: impl Into<VarArg<'a, String>>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let item = question.item()?;
        item.register_text(ctx, self.id(), TextPart::Title)?;
        self.bindings.clear();
        let style = theme.style.clone();
        let weight = self.bindings.cell([style.dependency()], move || {
            if style.get_val() == Style::Nova {
                TextWeight::MEDIUM
            } else {
                TextWeight::SEMIBOLD
            }
        });
        let style = theme.style.clone();
        let line = self.bindings.cell([style.dependency()], move || {
            if style.get_val() == Style::Nova {
                22.0
            } else {
                24.0
            }
        });
        // The browser's legend is outside the fieldset's flex formatting context. Its
        // conditional margin consumes the title-to-body gap only when there is no description.
        let description = item.has_description.clone();
        let style = theme.style.clone();
        let margin =
            self.bindings
                .cell([description.dependency(), style.dependency()], move || {
                    LengthPercentageAuto::length(if description.get_val() {
                        if style.get_val() == Style::Nova {
                            -16.0
                        } else {
                            -20.0
                        }
                    } else {
                        0.0
                    })
                });
        self.root
            .text(text)
            .family(FONT_FAMILY)
            .font_size(16.0)
            .line_height(&line)
            .weight(&weight)
            .color(paint(theme, &self.bindings, |t| t.foreground))
            .margin_bottom(&margin)
            .align_self(Some(align_start()))
            .semantic_role(SemanticRole::Heading);
        Ok(())
    }
}

impl QuestionnaireDescription {
    pub fn configure<'a>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        question: &QuestionnaireItemContext,
        text: impl Into<VarArg<'a, String>>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        question
            .item()?
            .register_text(ctx, self.id(), TextPart::Description)?;
        self.bindings.clear();
        self.root
            .text(text)
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .color(paint(theme, &self.bindings, |t| t.muted_foreground))
            .semantic_role(SemanticRole::Paragraph);
        Ok(())
    }
}

impl QuestionnaireChoiceDescription {
    pub fn configure<'a>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        choice: &QuestionnaireChoiceContext,
        text: impl Into<VarArg<'a, String>>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        choice.register(ctx, self.id())?;
        self.bindings.clear();
        self.root
            .text(text)
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(19.25)
            .color(paint(theme, &self.bindings, |t| t.muted_foreground));
        Ok(())
    }
}

impl QuestionnaireError {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        question: &QuestionnaireItemContext,
        text: Option<&str>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let item = question.item()?;
        item.register_text(ctx, self.id(), TextPart::Error)?;
        self.bindings.clear();
        let state = item.view.clone();
        let shown = self
            .bindings
            .cell([state.dependency()], move || state.get_val().invalid);
        let source = shown.clone();
        let display = self.bindings.cell([source.dependency()], move || {
            if source.get_val() {
                Display::Flex
            } else {
                Display::None
            }
        });
        let state = item.view.clone();
        let text = text.map(str::to_owned);
        let text = self.bindings.value([state.dependency()], move || {
            text.clone().unwrap_or_else(|| {
                if state.get_val().required {
                    "Choose an answer to continue.".into()
                } else {
                    "Choose an answer or skip this question.".into()
                }
            })
        });
        let style = theme.style.clone();
        let margin = self.bindings.cell([style.dependency()], move || {
            LengthPercentageAuto::length(if style.get_val() == Style::Nova {
                8.0
            } else {
                0.0
            })
        });
        self.root
            .text(text)
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .display(&display)
            .visible(&shown)
            .margin_top(&margin)
            .color(paint(theme, &self.bindings, |t| t.destructive))
            .semantic_role(SemanticRole::Alert);
        Ok(())
    }
}

impl QuestionnaireChoices {
    pub fn configure(&mut self, ctx: &BuildContext, theme: &Theme) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        self.bindings.clear();
        let style = theme.style.clone();
        let gap = self.bindings.cell([style.dependency()], move || {
            gfx_ui::lib::taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                8.0
            } else {
                12.0
            })
        });
        self.root
            .width(pct(100.0))
            .min_width(px(0.0))
            .flex_direction(flex_column())
            .gap(&gap);
        Ok(())
    }
}
