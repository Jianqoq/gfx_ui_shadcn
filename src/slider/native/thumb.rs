//! Physical thumb identity remains stable when its logical value changes or swaps.
use super::*;
use gfx_ui::{
    ids::ElementId,
    input::{ElementState, Key, NamedKey},
    semantics::{
        AutomationValue, SemanticNumericRange, SemanticOrientation, SemanticRole, SemanticTargets,
        SemanticsHandle,
    },
};
use std::cell::{Cell, OnceCell};
mod input;
mod skin;
pub(super) struct ThumbDirection {
    pub target: DirectionTarget,
    pub reading: DirectionReading,
}

pub(super) struct Part {
    pub ordinal: usize,
    pub direction: OnceCell<ThumbDirection>,
    pub id: Cell<Option<ElementId>>,
    pub target: Cell<Option<ElementId>>,
    pub size: Cell<(f32, f32)>,
    pub content_size: Cell<(f32, f32)>,
    pub observe_resize: Cell<bool>,
    pub inset: Cell<Option<bool>>,
    pub ready: Cell<bool>,
    pub measurement: Cell<Option<layout::Measurement>>,
    pub visible: StateCell<bool>,
    pub position: StateCell<(f32, f32)>,
    labelled_by: RefCell<Option<SemanticTargets>>,
    semantics: RefCell<Option<SemanticsHandle>>,
    pub hover: StateCell<bool>,
    pub pressed: StateCell<bool>,
}
impl Part {
    pub fn set_labelled_by(&self, labels: Option<SemanticTargets>) {
        if let Some(semantics) = self.semantics.borrow().as_ref() {
            match &labels {
                Some(labels) => semantics.set_labelled_by(labels.clone()),
                None => semantics.clear_labelled_by(),
            }
        }
        self.labelled_by.replace(labels);
    }
    fn install_semantics(&self, semantics: SemanticsHandle) {
        self.semantics.replace(Some(semantics));
        let labels = self.labelled_by.borrow().clone();
        self.set_labelled_by(labels);
    }
    pub fn new(ordinal: usize, observe_resize: bool) -> Self {
        Self {
            ordinal,
            direction: OnceCell::new(),
            id: Cell::new(None),
            target: Cell::new(None),
            size: Cell::new((0., 0.)),
            content_size: Cell::new((0., 0.)),
            observe_resize: Cell::new(observe_resize),
            inset: Cell::new(None),
            ready: Cell::new(false),
            measurement: Cell::new(None),
            visible: StateCell::new(false),
            position: StateCell::new((0., 0.)),
            labelled_by: RefCell::default(),
            semantics: RefCell::default(),
            hover: StateCell::default(),
            pressed: StateCell::default(),
        }
    }
}
#[component(hierarchy:root {numeric visual {hit_target}})]
struct Surface {
    #[child]
    #[opacity]
    root: Rect,
    #[child]
    numeric: input::ValueInput,
    #[child]
    visual: Rect,
    #[child]
    hit_target: Rect,
}
#[derive(WidgetTrace)]
pub(super) struct Thumb {
    #[widget_trace]
    inner: Box<Surface>,
    model: Option<SliderContext>,
    part: Option<Rc<Part>>,
    theme: Option<Theme>,
    bindings: Bindings,
    configured: Option<(super::super::model::ThumbReading, Style, bool)>,
    value_text_revision: Option<u64>,
}
fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Thumb>> {
    let inner = Surface::build(ctx)?;
    let bindings = Bindings::default();
    bindings.attach(ctx, inner.id())?;
    Ok(Box::new(Thumb {
        inner,
        model: None,
        part: None,
        theme: None,
        bindings,
        configured: None,
        value_text_revision: None,
    }))
}
impl Thumb {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        model: SliderContext,
        pointer: Rc<pointer::Pointer>,
        part: Rc<Part>,
        layers: layers::Layers,
    ) -> gfx_ui::errors::Result<()> {
        self.bindings.clear();
        self.inner.visual.drop_events(ctx)?;
        self.inner.numeric.surface_mut().drop_events(ctx)?;
        self.model = Some(model.clone());
        self.value_text_revision = None;
        let root = self.inner.root.as_ref();
        let direction = ThumbDirection {
            target: DirectionTarget::new(ctx, root)?,
            reading: use_direction(ctx, root)?,
        };
        let keyboard_direction = direction.reading.source();
        part.direction
            .set(direction)
            .map_err(|_| anyhow::anyhow!("Slider thumb already has a retained root"))?;
        self.part = Some(part.clone());
        self.theme = Some(theme.clone());
        part.id.set(Some(self.inner.numeric.id()));
        part.target.set(Some(self.inner.visual.id()));
        self.inner
            .root
            .position(absolute())
            .border_radius(BorderRadius::all(9999.))
            .color(Color::TRANSPARENT);
        self.inner
            .visual
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .width(pct(100.))
            .height(pct(100.))
            .border_radius(BorderRadius::all(9999.))
            .color(Color::WHITE)
            .border_widths(gfx_ui::props::BorderWidths::all(1.));
        self.inner
            .numeric
            .surface_mut()
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .width(pct(100.))
            .height(pct(100.))
            .color(Color::TRANSPARENT);
        // CSS visibility keeps the measured box. Core's visible(false) removes its layout;
        // keep layout mounted and gate opacity, input and semantics together instead.
        let visible = part.visible.clone();
        self.inner
            .root
            .opacity(&self.bindings.cell([visible.dependency()], move || {
                if visible.get_val() { 1. } else { 0. }
            }));
        let position = part.position.clone();
        self.inner
            .root
            .inset_left(&self.bindings.cell([position.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentageAuto::length(position.get_val().0)
            }));
        let position = part.position.clone();
        self.inner
            .root
            .inset_top(&self.bindings.cell([position.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentageAuto::length(position.get_val().1)
            }));
        // Nova's ::after enlarges pointer coverage without changing the measured thumb.
        // A real transparent child preserves inherited clips/transforms and the original
        // pointer coordinates; clamping a hit point would corrupt the drag's grab offset.
        let style = theme.style.clone();
        self.inner
            .hit_target
            .position(absolute())
            .inset_left(px(-8.))
            .inset_right(px(-8.))
            .inset_top(px(-8.))
            .inset_bottom(px(-8.))
            .color(Color::TRANSPARENT)
            .exclude_from_semantics()
            .visible(
                &self
                    .bindings
                    .cell([style.dependency()], move || style.get_val() == Style::Nova),
            );
        skin::bind(
            &mut self.inner.visual,
            &self.bindings,
            theme,
            &part.hover,
            &part.pressed,
            &pointer.hover_capture,
            part.ordinal,
        );
        // The window observer owns physical :active. A secondary button pressed after an
        // outside first button is not a new PointerDown, even if native MouseDown hits us.
        let range = self.inner.numeric.surface_mut();
        range.semantic_role(SemanticRole::Slider);
        // Only the retained range input participates in HTML Label discovery and focus.
        LabelLink::use_native_reference(ctx, range, true, false)?;
        range
            .semantics_handle()
            .set_associated_label_policy(gfx_ui::semantics::AssociatedLabelPolicy::NativeFallback);
        part.install_semantics(range.semantics_handle());
        let hover = part.hover.clone();
        self.inner.visual.on_hovered(ctx, move |_| {
            hover.set_if_changed(true);
            Ok(())
        });
        let hover = part.hover.clone();
        self.inner.visual.on_hovered_out(ctx, move |_| {
            hover.set_if_changed(false);
            Ok(())
        });
        let ordinal = part.ordinal;
        let weak = model.clone();
        self.inner
            .numeric
            .surface_mut()
            .on_keyboard_input(ctx, move |e, mods| {
                if e.event.state != ElementState::Pressed {
                    return Ok(());
                }
                let key = match e.event.logical_key {
                    Key::Named(NamedKey::ArrowUp) => super::super::SliderKey::Up,
                    Key::Named(NamedKey::ArrowDown) => super::super::SliderKey::Down,
                    Key::Named(NamedKey::ArrowLeft) => super::super::SliderKey::Left,
                    Key::Named(NamedKey::ArrowRight) => super::super::SliderKey::Right,
                    Key::Named(NamedKey::PageUp) => super::super::SliderKey::PageUp,
                    Key::Named(NamedKey::PageDown) => super::super::SliderKey::PageDown,
                    Key::Named(NamedKey::Home) => super::super::SliderKey::Home,
                    Key::Named(NamedKey::End) => super::super::SliderKey::End,
                    _ => return Ok(()),
                };
                weak.model()?
                    .key(ordinal, key, mods.shift_key(), keyboard_direction.get_val())?;
                Ok(())
            });
        let weak = model.clone();
        self.inner
            .numeric
            .surface_mut()
            .on_set_value_requested(ctx, move |e| {
                let AutomationValue::Number(value) = e.event.value else {
                    anyhow::bail!("Slider needs a numeric value")
                };
                weak.model()?.input(ordinal, value)?;
                Ok(())
            });
        let focused = layers.clone();
        self.inner.numeric.surface_mut().on_focused(ctx, move |_| {
            focused.focus(ordinal);
            Ok(())
        });
        self.inner.numeric.surface_mut().on_blurred(ctx, move |_| {
            layers.blur();
            Ok(())
        });
        pointer.install_target(ctx, self.inner.visual.as_mut(), model, Some(ordinal));
        Ok(())
    }
}
fn before(v: &mut Thumb, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
    if let (Some(context), Some(part), Some(theme)) = (&v.model, &v.part, &v.theme) {
        part.direction
            .get()
            .expect("configured Thumb owns a direction reading")
            .reading
            .prepare(ctx)?;
        let model = context.model()?;
        let reading = model.thumb_reading(part.ordinal)?;
        // A locale can change readable text while the numeric/geometry cache stays valid.
        let revision = model.value_text_revision();
        if v.value_text_revision != Some(revision) {
            let semantics = v.inner.numeric.semantics_handle();
            match model.value_text(part.ordinal) {
                Some(text) => {
                    semantics.set_value_text(text);
                }
                None => {
                    semantics.clear_value_text();
                }
            }
            v.value_text_revision = Some(revision);
        }
        if let Some(s) = reading {
            let style = theme.style.get_val();
            let shown = part.visible.get_val();
            if v.configured == Some((s, style, shown)) {
                return v.inner.before_compute_layout(ctx, visible);
            }
            v.configured = Some((s, style, shown));
            v.inner.root.semantics_handle().set_excluded(!shown);
            let size = if style == Style::Nova { 12. } else { 16. };
            v.inner.root.width(px(size)).height(px(size));
            v.inner
                .numeric
                .surface_mut()
                .semantic_value(s.value)
                .semantic_numeric_range(
                    SemanticNumericRange::new(s.scale.min, s.scale.max)
                        .map_err(anyhow::Error::new)?,
                )
                .semantic_orientation(if s.orientation == SliderOrientation::Vertical {
                    SemanticOrientation::Vertical
                } else {
                    SemanticOrientation::Horizontal
                })
                .semantic_disabled(s.disabled);
            // The div remains hoverable with its nested input disabled. Keep numeric focus
            // availability independent of pointer paint and of the readable-value channel.
            v.inner
                .numeric
                .surface_mut()
                .interaction_handle()
                .set_focus_target(!s.disabled && shown);
        }
    }
    v.inner.before_compute_layout(ctx, visible)
}
fn after(v: &mut Thumb, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    // Revoking a focus capability leaves Core's raw-input owner intact. An HTML-disabled
    // range instead blurs immediately; clear only our own owner while retaining div hover.
    if v.configured
        .is_some_and(|(s, _, shown)| s.disabled || !shown)
        && ctx.build_context().focused_element() == Some(v.inner.numeric.id())
    {
        ctx.request_clear_focus();
    }
    if let Some(part) = &v.part {
        let layout = ctx.tree.layout(v.inner.root.id())?;
        part.size.set((layout.size.width, layout.size.height));
        part.content_size
            .set(layout::content_size(ctx.tree.layout(v.inner.visual.id())?));
        part.ready.set(true);
    }
    Ok(false)
}
fn hit(
    v: &Thumb,
    r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    c: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    if v.part.as_ref().is_none_or(|part| !part.visible.get_val()) {
        return Ok(false);
    }
    v.inner.hit_test(r, p, c)
}
native_alias!([] Thumb => Surface, build:build, before:before, hit:hit, after:after);

#[cfg(test)]
mod tests;
