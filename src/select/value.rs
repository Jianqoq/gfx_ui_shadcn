//! Select Value renders on the authored root and publishes its committed measured bounds.
use super::{SelectContext, SelectSelection, model::Model};
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider, SourceElement},
    owner::Owner,
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::Text,
    layout::StyleExt,
    macros::WidgetTrace,
    prelude::*,
    scene::scene_ctx::SceneCtx,
    text::{TextOverflow, TextWrap},
    var::{State, StateCell},
};

/// A single publication of the typed selection and Base UI's Value placeholder state.
#[derive(Clone, Debug, PartialEq)]
pub struct SelectValueState<T> {
    pub value: SelectSelection<T>,
    pub placeholder: bool,
}

impl<T> Default for SelectValueState<T> {
    fn default() -> Self {
        Self {
            value: SelectSelection::Single(None),
            placeholder: true,
        }
    }
}

/// Source identity and additional data attributes of an authored Value root.
#[derive(Clone, Copy)]
pub struct SelectValueRootProps<'a> {
    pub source_element: SourceElement,
    pub attributes: Option<&'a State<Attributes>>,
}

impl Default for SelectValueRootProps<'_> {
    fn default() -> Self {
        Self {
            source_element: SourceElement::Other,
            attributes: None,
        }
    }
}

/// Live, part-owned bindings for caller-provided Value content.
pub struct SelectValueContext<'a, T> {
    bindings: &'a Bindings,
    state: State<SelectValueState<T>>,
    semantic_value: &'a mut Option<State<String>>,
}

impl<T: Clone + PartialEq + 'static> SelectValueContext<'_, T> {
    pub fn bind<V: Copy + PartialEq + 'static>(
        &self,
        compute: impl Fn(&SelectValueState<T>) -> V + 'static,
    ) -> StateCell<V> {
        let state = self.state.clone();
        self.bindings
            .cell([state.dependency()], move || compute(&state.get_ref()))
            .as_state()
            .clone()
    }

    pub fn bind_value<V: PartialEq + 'static>(
        &self,
        compute: impl Fn(&SelectValueState<T>) -> V + 'static,
    ) -> State<V> {
        let state = self.state.clone();
        self.bindings
            .value([state.dependency()], move || compute(&state.get_ref()))
            .as_state()
            .clone()
    }

    /// Supply the text announced as the value of the owning native ComboBox.
    pub fn set_semantic_value(&mut self, value: State<String>) {
        *self.semantic_value = Some(value);
    }
}

type ValueGeometry = StateCell<Option<crate::anchored::AnchorRect>>;
type PublishGeometry = Box<dyn FnOnce(&BuildContext) -> anyhow::Result<()>>;

/// The standard text Value.
pub type SelectValue = SelectValueWithRoot<Text>;

/// Value backed by the caller's own widget, with its composed bounds used for popup alignment.
#[derive(WidgetTrace)]
pub struct SelectValueWithRoot<W: Widget + StyleExt + WidgetTraceNode + 'static> {
    #[widget_trace]
    inner: Box<W>,
    owner: Owner,
    source: Provider,
    bindings: Bindings,
    geometry: ValueGeometry,
    publish_geometry: Option<PublishGeometry>,
    visible: bool,
}

impl<W: Widget + StyleExt + WidgetTraceNode + 'static> SelectValueWithRoot<W> {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let inner = W::build(ctx)?;
        let owner = Owner::new(ctx, inner.as_ref(), "Select Value")?;
        let source = Provider::slot(ctx, inner.as_ref(), "select-value")?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        Ok(Box::new(Self {
            inner,
            owner,
            source,
            bindings,
            geometry: ValueGeometry::new(None),
            publish_geometry: None,
            visible: true,
        }))
    }

    pub fn rendered_root(&self) -> &W {
        self.inner.as_ref()
    }

    pub fn rendered_root_mut(&mut self) -> &mut W {
        self.inner.as_mut()
    }

    /// Install the authored contents and bind them to the live Root selection.
    pub fn configure_rendered<T: Clone + PartialEq + 'static>(
        &mut self,
        ctx: &BuildContext,
        context: &SelectContext<T>,
        props: SelectValueRootProps<'_>,
        render: impl FnOnce(&mut W, &mut SelectValueContext<'_, T>),
    ) -> gfx_ui::errors::Result<()> {
        let model = self.configure_source(ctx, context, props)?;
        let mut semantic_value = None;
        self.inner
            .flex_direction(flex_row())
            .align_items(align_center());
        render(
            self.inner.as_mut(),
            &mut SelectValueContext {
                bindings: &self.bindings,
                state: model.value_state(),
                semantic_value: &mut semantic_value,
            },
        );
        self.publish_when_committed(model, semantic_value);
        Ok(())
    }

    fn configure_source<T: Clone + PartialEq + 'static>(
        &mut self,
        ctx: &BuildContext,
        context: &SelectContext<T>,
        props: SelectValueRootProps<'_>,
    ) -> gfx_ui::errors::Result<Model<T>> {
        self.owner.validate(ctx)?;
        let model = context.model()?;
        model.validate(ctx)?;
        self.bindings.clear();
        self.source.set_source_element(Some(props.source_element));
        let empty = model.view().empty;
        let authored = props.attributes.cloned();
        let inputs =
            std::iter::once(empty.dependency()).chain(authored.as_ref().map(State::dependency));
        let attributes = self.bindings.value(inputs, move || {
            let mut attributes = Attributes::default().with("slot", "select-value");
            if empty.get_val() {
                attributes = attributes.with("placeholder", "");
            }
            if let Some(authored) = &authored {
                attributes.overlay(&authored.get_ref());
            }
            attributes
        });
        self.source.bind(ctx, attributes.as_state())?;
        Ok(model)
    }

    fn publish_when_committed<T: Clone + PartialEq + 'static>(
        &mut self,
        model: Model<T>,
        semantic_value: Option<State<String>>,
    ) {
        let (id, geometry, bindings) = (self.id(), self.geometry.clone(), self.bindings.clone());
        // Candidate roots may be rejected by their container. Only committed traversal assigns
        // the Value's geometry and accessible text to the owning Select.
        self.publish_geometry = Some(Box::new(move |ctx| {
            model.register_value(ctx, id, &geometry, semantic_value, &bindings)
        }));
    }

    fn before(&mut self, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
        if let Some(publish) = self.publish_geometry.take() {
            publish(ctx)?;
        }
        self.visible = self.inner.before_compute_layout(ctx, visible)?;
        if !self.visible {
            self.geometry.set_if_changed(None);
        }
        Ok(self.visible)
    }

    fn measured(&mut self, _: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
        if self.visible {
            let b = self.inner.get_base().world_bounds();
            self.geometry
                .set_if_changed(Some(crate::anchored::AnchorRect {
                    x: b.x0,
                    y: b.y0,
                    width: b.width(),
                    height: b.height(),
                }));
        }
        Ok(false)
    }

    fn hit(
        &self,
        out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        p: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.hit_test(out, p, clip)
    }
}

impl SelectValueWithRoot<Text> {
    pub fn configure<T: Clone + PartialEq + 'static>(
        &mut self,
        ctx: &mut BuildContext,
        context: &SelectContext<T>,
        placeholder: &str,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_optional(ctx, context, Some(placeholder))
    }

    /// Use standard label resolution with an optional placeholder.
    pub fn configure_optional<T: Clone + PartialEq + 'static>(
        &mut self,
        ctx: &BuildContext,
        context: &SelectContext<T>,
        placeholder: Option<&str>,
    ) -> gfx_ui::errors::Result<()> {
        let model = self.configure_source(ctx, context, SelectValueRootProps::default())?;
        let view = model.view();
        let placeholder = placeholder.map(str::to_owned);
        let accessible = placeholder.is_none().then(|| view.text.clone());
        let text = self.bindings.value(
            [view.text.dependency(), view.show_placeholder.dependency()],
            move || {
                if view.show_placeholder.get_val()
                    && let Some(placeholder) = &placeholder
                {
                    return placeholder.clone();
                }
                view.text.get_ref().clone()
            },
        );
        self.inner.text(&text).overflow(TextOverflow::Clip);
        self.inner.wrap(TextWrap::None);
        self.publish_when_committed(model, accessible);
        Ok(())
    }

    /// Render caller-supplied text for every selection, including an empty one.
    pub fn configure_with<T: Clone + PartialEq + 'static>(
        &mut self,
        ctx: &BuildContext,
        context: &SelectContext<T>,
        format: impl Fn(&SelectValueState<T>) -> String + 'static,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_rendered(
            ctx,
            context,
            SelectValueRootProps::default(),
            |root, value| {
                let text = value.bind_value(format);
                root.text(&text)
                    .overflow(TextOverflow::Clip)
                    .wrap(TextWrap::None);
                value.set_semantic_value(text);
            },
        )
    }
}

crate::native_alias::native_alias!([<W:Widget+StyleExt+WidgetTraceNode+'static>]SelectValueWithRoot<W> => W,build:Self::construct,before:Self::before,hit:Self::hit,after:Self::measured);
