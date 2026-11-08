//! Base Progress keeps the authored value distinct from the indicator's normalized geometry.
use crate::{
    bindings::Bindings,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{Rect, Text},
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::BorderRadius,
    semantics::{SemanticNumericRange, SemanticRole},
    text::{FontFeatures, TextWeight, TextWrap},
    var::{DerivedCell, StateCell},
};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgressStatus {
    Indeterminate,
    Progressing,
    Complete,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProgressReading {
    pub value: Option<f64>,
    pub percent: Option<f64>,
    pub status: ProgressStatus,
}
impl ProgressReading {
    pub fn new(value: Option<f64>, min: f64, max: f64) -> anyhow::Result<Self> {
        Ok(Self::in_domain(value, SemanticNumericRange::new(min, max)?))
    }
    fn in_domain(value: Option<f64>, domain: SemanticNumericRange) -> Self {
        let finite = value.filter(|v| v.is_finite());
        Self {
            value,
            // Base normalizes only geometry. Preserve its operation order and IEEE-754
            // results; clamping here also changed value text and falsely reported completion.
            percent: finite
                .map(|value| (value - domain.min()) * 100.0 / (domain.max() - domain.min())),
            status: match finite {
                Some(value) if value == domain.max() => ProgressStatus::Complete,
                Some(_) => ProgressStatus::Progressing,
                None => ProgressStatus::Indeterminate,
            },
        }
    }
    pub fn formatted(self) -> String {
        match self.value {
            None => String::new(),
            Some(value) if value.is_nan() => "NaN%".into(),
            Some(f64::INFINITY) => "∞%".into(),
            Some(f64::NEG_INFINITY) => "-∞%".into(),
            Some(value) => format!("{:.0}%", value.round()),
        }
    }
}
pub type ProgressFormatter = Rc<dyn Fn(ProgressReading) -> String>;
#[derive(Clone)]
pub struct ProgressProps<'a> {
    pub label: &'a str,
    pub accessible_name: Option<&'a str>,
    pub min: f64,
    pub max: f64,
    pub show_value: bool,
    pub formatter: Option<ProgressFormatter>,
}
impl Default for ProgressProps<'_> {
    fn default() -> Self {
        Self {
            label: "",
            accessible_name: None,
            min: 0.0,
            max: 100.0,
            show_value: false,
            formatter: None,
        }
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct ProgressLabel {
    #[child]
    pub root: Text,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl ProgressLabel {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(&mut self, theme: &Theme, label: &str) {
        self.bindings.clear();
        let tokens = theme.tokens.clone();
        self.root
            .text(label.to_owned())
            .font_size(14.0)
            .line_height(20.0)
            .weight(TextWeight::MEDIUM)
            .family(FONT_FAMILY)
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().foreground)
            }));
        self.root.wrap(TextWrap::None);
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct ProgressValue {
    #[child]
    pub root: Text,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl ProgressValue {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        &mut self,
        theme: &Theme,
        reading: &DerivedCell<ProgressReading>,
        formatter: Option<ProgressFormatter>,
    ) {
        self.bindings.clear();
        let tokens = theme.tokens.clone();
        let reading = reading.clone();
        let text = self
            .bindings
            .value([reading.dependency()], move || match &formatter {
                Some(f) => f(reading.get_val()),
                None => reading.get_val().formatted(),
            });
        self.root
            .text(&text)
            .font_size(14.0)
            .line_height(20.0)
            .weight(TextWeight::NORMAL)
            .font_features(FontFeatures::tabular_numbers())
            .family(FONT_FAMILY)
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().muted_foreground)
            }));
        self.root.wrap(TextWrap::None);
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct ProgressIndicator {
    #[child]
    pub root: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl ProgressIndicator {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(&mut self, theme: &Theme, reading: &DerivedCell<ProgressReading>) {
        self.bindings.clear();
        let tokens = theme.tokens.clone();
        let reading = reading.clone();
        self.root
            .height(pct(100.0))
            .flex_shrink(1.0)
            .width(&self.bindings.cell([reading.dependency()], move || {
                // A negative/nonfinite CSS width is omitted, not replaced by a painted zero.
                reading
                    .get_val()
                    .percent
                    // Divide in f64 before narrowing; a finite ratio can have a percentage
                    // above f32::MAX. Reject unrepresentable native dimensions after conversion.
                    .map(|percent| (percent / 100.0) as f32)
                    .filter(|fraction| fraction.is_finite() && *fraction >= 0.0)
                    .map(gfx_ui::lib::taffy::Dimension::percent)
                    .unwrap_or_else(gfx_ui::lib::taffy::Dimension::auto)
            }))
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().primary)
            }));
    }
}
#[component(hierarchy:root {indicator},initialize:initialize)]
pub struct ProgressTrack {
    #[child]
    #[clip]
    pub root: Rect,
    #[child]
    pub indicator: ProgressIndicator,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl ProgressTrack {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(&mut self, theme: &Theme, reading: &DerivedCell<ProgressReading>) {
        self.bindings.clear();
        let tokens = theme.tokens.clone();
        let style = theme.style.clone();
        let height = self.bindings.cell([style.dependency()], move || {
            if style.get_val() == crate::style::Style::Nova {
                4.0
            } else {
                6.0
            }
        });
        let h = height.clone();
        self.root
            .height(&self.bindings.cell([h.dependency()], move || {
                gfx_ui::lib::taffy::Dimension::length(h.get_val())
            }))
            .width(pct(100.0))
            .flex_direction(flex_row())
            .flex_shrink(0.0)
            .border_radius(&self.bindings.cell([height.dependency()], move || {
                BorderRadius::all(height.get_val() / 2.0)
            }))
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().muted)
            }));
        self.indicator.configure(theme, reading);
    }
}
#[component(hierarchy:root {heading {label value} track},initialize:initialize)]
pub struct Progress {
    #[child]
    pub root: Rect,
    #[child]
    heading: Rect,
    #[child]
    pub label: ProgressLabel,
    #[child]
    pub value: ProgressValue,
    #[child]
    pub track: ProgressTrack,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl Progress {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        &mut self,
        theme: &Theme,
        value: &StateCell<Option<f64>>,
        props: ProgressProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let domain = SemanticNumericRange::new(props.min, props.max).map_err(anyhow::Error::new)?;
        let name = props.accessible_name.unwrap_or(props.label);
        self.bindings.clear();
        let source = value.clone();
        let reading = self.bindings.cell([source.dependency()], move || {
            ProgressReading::in_domain(source.get_val(), domain)
        });
        self.root
            .width(pct(100.0))
            .flex_direction(flex_column())
            .gap(px(12.0))
            .semantic_role(SemanticRole::ProgressBar)
            .accessible_name(name)
            .semantic_numeric_range(domain);
        self.heading
            .width(pct(100.0))
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_space_between())
            .gap(px(12.0))
            .visible(!props.label.is_empty() || props.show_value);
        self.label.configure(theme, props.label);
        self.label.visible(!props.label.is_empty());
        self.value.configure(theme, &reading, props.formatter);
        self.value.visible(props.show_value);
        self.track.configure(theme, &reading);
        let semantics = self.root.semantics_handle();
        self.bindings.watch(value, move |value| {
            let reading = ProgressReading::in_domain(value, domain);
            // Native automation requires finite numbers. Keep nonfinite authored inputs in
            // the reading/text, but clear the platform numeric value rather than inventing 0.
            match value.filter(|value| value.is_finite()) {
                Some(value) => semantics.set_value(value),
                None => semantics.clear_value(),
            }
            semantics.set_value_text(if value.is_none() {
                "indeterminate progress".to_owned()
            } else {
                reading.formatted()
            });
        });
        Ok(())
    }
}
