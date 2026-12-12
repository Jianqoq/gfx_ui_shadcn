//! Native Progress parts, using real logical ancestry and caller-authored content.
mod context;
mod format;
mod part;
mod reading;
mod skin;
mod value;
pub use crate::number_format::{
    NumberCompactDisplay, NumberCurrencyDisplay, NumberCurrencySign, NumberFormatOptions,
    NumberGrouping, NumberLocale, NumberLocaleMatcher, NumberNotation, NumberRoundingMode,
    NumberRoundingPriority, NumberSignDisplay, NumberStyle, NumberTrailingZeroDisplay,
    NumberUnitDisplay,
};
use crate::{bindings::Bindings, data::Provider, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, Text},
    ids::ElementId,
    layout::StyleExt,
    lib::taffy,
    macros::component,
    prelude::*,
    semantics::{SemanticRole, SemanticTargets},
    var::{Derived, DerivedCell, StateCell},
};
pub use reading::{ProgressReading, ProgressStatus};
use std::rc::Rc;
pub type ProgressFormatter = Rc<dyn Fn(ProgressReading) -> String>;
pub type ProgressAriaFormatter = Rc<dyn Fn(&str, Option<f64>) -> String>;
pub type ProgressValueFormatter = Rc<dyn Fn(&ProgressDisplay) -> String>;
#[derive(Clone, Debug, PartialEq)]
pub struct ProgressDisplay {
    pub reading: ProgressReading,
    pub formatted_value: String,
    pub value_text: String,
}
impl Default for ProgressDisplay {
    fn default() -> Self {
        Self {
            reading: ProgressReading::new(None, 0., 100.),
            formatted_value: String::new(),
            value_text: "indeterminate progress".into(),
        }
    }
}
impl ProgressDisplay {
    /// Base passes "indeterminate" to a custom Value renderer when the raw value is null.
    pub fn value_argument(&self) -> &str {
        if self.reading.value.is_none() {
            "indeterminate"
        } else {
            &self.formatted_value
        }
    }
}
#[derive(Clone)]
pub struct ProgressProps<'a> {
    pub accessible_name: Option<&'a str>,
    pub min: f64,
    pub max: f64,
    pub locale: NumberLocale,
    pub format: Option<NumberFormatOptions>,
    pub formatter: Option<ProgressFormatter>,
    /// Receives the formatted string and raw value, including ("", None) when indeterminate.
    pub aria_formatter: Option<ProgressAriaFormatter>,
    /// Overrides the published text, even when empty. The formatter still runs.
    pub value_text: Option<&'a str>,
}
impl Default for ProgressProps<'_> {
    fn default() -> Self {
        Self {
            accessible_name: None,
            min: 0.,
            max: 100.,
            locale: NumberLocale::default(),
            format: None,
            formatter: None,
            aria_formatter: None,
            value_text: None,
        }
    }
}
#[derive(Clone, Default)]
pub struct ProgressValueProps {
    pub formatter: Option<ProgressValueFormatter>,
    /// Author arbitrary native children and bind them to display(); only the generated text is hidden.
    pub custom: bool,
}
macro_rules! plain {
    ($name:ident,$kind:ident) => {
        #[component(hierarchy:root,initialize:initialize,prepare:prepare)]
        pub struct $name {
            #[child]
            pub root: DynChildren,
            #[default(None)]
            part: Option<part::Part>,
        }
        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                let part = part::Part::new(ctx, self.root.as_ref(), part::Kind::$kind)?;
                skin::initialize(ctx, &mut self.root, &part, part::Kind::$kind)?;
                self.part = Some(part);
                Ok(())
            }
            fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part.as_ref().unwrap().prepare(ctx, self.id())
            }
            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
            ) -> gfx_ui::errors::Result<()> {
                self.part.as_ref().unwrap().configure(ctx, theme)
            }
            pub fn display(&self) -> Derived<ProgressDisplay> {
                self.part.as_ref().unwrap().display()
            }
        }
    };
}
plain!(ProgressLabel, Label);
plain!(ProgressTrack, Track);
plain!(ProgressIndicator, Indicator);
#[component(hierarchy:root {text},initialize:initialize,prepare:prepare)]
pub struct ProgressValue {
    #[child]
    pub root: DynChildren,
    #[child]
    pub text: Text,
    #[default(None)]
    part: Option<part::Part>,
    #[default(None)]
    text_source: Option<Provider>,
}
impl ProgressValue {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let part = part::Part::new(ctx, self.root.as_ref(), part::Kind::Value)?;
        skin::initialize(ctx, &mut self.root, &part, part::Kind::Value)?;
        self.part = Some(part);
        self.root.semantics_handle().set_excluded(true);
        self.text_source = Some(Provider::children_host(ctx, self.text.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx, self.id())
    }
    pub fn display(&self) -> Derived<ProgressDisplay> {
        self.part.as_ref().unwrap().display()
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ProgressValueProps,
    ) -> gfx_ui::errors::Result<()> {
        let node = self.part.as_ref().unwrap();
        node.configure(ctx, theme)?;
        if props.custom {
            self.text.visible(false);
            return Ok(());
        }
        let text = value::bind(
            &node.bindings,
            &node.reading.display,
            props.formatter,
            node.reading.connected.clone(),
        );
        self.text.text(&text);
        self.text.visible(
            &node
                .bindings
                .cell([text.dependency()], move || !text.get_ref().is_empty()),
        );
        Ok(())
    }
}
#[component(hierarchy:root {track {indicator}},initialize:initialize,prepare:prepare)]
pub struct Progress {
    #[child]
    pub root: DynChildren,
    #[child]
    pub track: ProgressTrack,
    #[child]
    pub indicator: ProgressIndicator,
    #[default(None)]
    context: Option<context::Root>,
    #[default(None)]
    attributes: Option<Provider>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    source_order: Option<Rc<std::cell::Cell<Option<u64>>>>,
}
fn append_default_track(
    ctx: &mut BuildContext,
    owner: ElementId,
    track: ElementId,
) -> gfx_ui::errors::Result<bool> {
    let mut children = ctx.tree.children(owner)?;
    if children.last() == Some(&track) || !children.contains(&track) {
        return Ok(false);
    }
    // This is the source's appended generated child, not a layout offset or a rewrite of
    // caller order. Static and dynamically committed authored children keep their order.
    children.retain(|id| *id != track);
    children.push(track);
    ctx.tree.set_children(owner, &children)?;
    Ok(true)
}
impl Progress {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root.group_opacity(true);
        self.context = Some(context::Root::new(ctx, self.root.as_mut())?);
        self.attributes = Some(Provider::new(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())?;
        let root = self.context.as_ref().unwrap();
        skin::border(&mut self.root, &self.bindings, &root.model.theme);
        let flow = root.flow.source();
        let direction = self.bindings.cell([flow.dependency()], move || {
            flow.get_val().unwrap_or_default()
        });
        self.root
            .display(flex())
            .flex_direction(flex_row())
            .flex_wrap(taffy::FlexWrap::Wrap)
            .gap(px(12.))
            .layout_direction(&direction)
            .semantic_role(SemanticRole::ProgressBar);
        let labels = root.model.label.clone();
        self.root
            .semantic_labelled_by(SemanticTargets::computed(move || {
                labels.get_val().into_iter().collect()
            }));
        let status = root.model.status.clone();
        let attributes = self.bindings.value([status.dependency()], move || {
            part::attributes(part::Kind::Root, status.get_val())
        });
        self.attributes
            .as_ref()
            .unwrap()
            .bind(ctx, attributes.as_state())?;
        self.track.configure(ctx, &root.model.theme)?;
        self.indicator.configure(ctx, &root.model.theme)?;
        let owner = self.id();
        let track = self.track.id();
        let stamp = Rc::new(std::cell::Cell::new(None));
        self.source_order = Some(stamp.clone());
        ctx.on_layout_inputs_prepared(owner, move |ctx| {
            let revision = ctx.tree.structure_generation();
            if stamp.get() == Some(revision) {
                return Ok(false);
            }
            let children = ctx.tree.children(owner)?;
            let retry = children.last() != Some(&track) && children.contains(&track);
            if !retry {
                stamp.set(Some(revision));
            }
            Ok(retry)
        })?;
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let stamp = self.source_order.as_ref().unwrap().clone();
        if stamp.get() != Some(ctx.tree.structure_generation()) {
            append_default_track(ctx, self.id(), self.track.id())?;
            stamp.set(Some(ctx.tree.structure_generation()));
        }
        self.context.as_ref().unwrap().prepare(ctx)
    }
    pub fn reading(&self) -> DerivedCell<ProgressReading> {
        let source = self.context.as_ref().unwrap().model.display.clone();
        DerivedCell::computed_eq([source.dependency()], move || source.get_ref().reading)
    }
    pub fn display(&self) -> Derived<ProgressDisplay> {
        let source = self.context.as_ref().unwrap().model.display.clone();
        Derived::computed_eq([source.dependency()], move || {
            source.get_ref().as_ref().clone()
        })
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        value: &StateCell<Option<f64>>,
        props: ProgressProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let root = self.context.as_ref().unwrap();
        self.track.part.as_ref().unwrap().validate(ctx)?;
        self.indicator.part.as_ref().unwrap().validate(ctx)?;
        root.bind(ctx, theme, value, props)
    }
}
