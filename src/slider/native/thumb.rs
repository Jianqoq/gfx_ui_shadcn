//! Physical thumb identity remains stable when its logical value changes or swaps.
use super::*;
use gfx_ui::{
    ids::ElementId,
    input::{ElementState, Key, NamedKey},
    semantics::{AutomationValue, SemanticNumericRange, SemanticOrientation, SemanticRole},
};
use std::cell::Cell;
pub(super) struct Part {
    pub ordinal: usize,
    pub id: Cell<Option<ElementId>>,
    pub size: Cell<(f32, f32)>,
    pub content_size: Cell<(f32, f32)>,
    pub observe_resize: bool,
    pub ready: Cell<bool>,
    pub measurement: Cell<Option<layout::Measurement>>,
    pub visible: StateCell<bool>,
    pub position: StateCell<(f32, f32)>,
    pub name: gfx_ui::var::State<String>,
}
impl Part {
    pub fn new(ordinal: usize, observe_resize: bool) -> Self {
        Self {
            ordinal,
            id: Cell::new(None),
            size: Cell::new((0., 0.)),
            content_size: Cell::new((0., 0.)),
            observe_resize,
            ready: Cell::new(false),
            measurement: Cell::new(None),
            visible: StateCell::new(false),
            position: StateCell::new((0., 0.)),
            name: gfx_ui::var::State::default(),
        }
    }
}
#[component(hierarchy:root {hit_target})]
struct Surface {
    #[child]
    #[opacity]
    root: Rect,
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
    hover: StateCell<bool>,
    configured: Option<(super::super::model::ThumbReading, Style, bool)>,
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
        hover: StateCell::default(),
        configured: None,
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
        self.inner.root.drop_events(ctx)?;
        self.model = Some(model.clone());
        self.part = Some(part.clone());
        self.theme = Some(theme.clone());
        part.id.set(Some(self.inner.root.id()));
        self.inner
            .root
            .position(absolute())
            .border_radius(BorderRadius::all(9999.))
            .color(Color::WHITE)
            .border_widths(gfx_ui::props::BorderWidths::all(1.));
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
        let tokens = theme.tokens.clone();
        let style = theme.style.clone();
        self.inner.root.border_color(self.bindings.value(
            [tokens.dependency(), style.dependency()],
            move || {
                Brush::Solid(if style.get_val() == Style::Nova {
                    tokens.get_val().ring
                } else {
                    tokens.get_val().primary
                })
            },
        ));
        let hover = self.hover.clone();
        let style = theme.style.clone();
        let width = self
            .bindings
            .cell([hover.dependency(), style.dependency()], move || {
                if hover.get_val() {
                    if style.get_val() == Style::Nova {
                        3.
                    } else {
                        4.
                    }
                } else {
                    0.
                }
            });
        let tokens = theme.tokens.clone();
        self.inner.root.ring(
            &width,
            self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(crate::theme::alpha(tokens.get_val().ring, 0.5))
            }),
        );
        self.inner
            .root
            .semantic_role(SemanticRole::Slider)
            .accessible_name(&part.name);
        let hover = self.hover.clone();
        self.inner.root.on_hovered(ctx, move |_| {
            hover.set_if_changed(true);
            Ok(())
        });
        let hover = self.hover.clone();
        self.inner.root.on_hovered_out(ctx, move |_| {
            hover.set_if_changed(false);
            Ok(())
        });
        let ordinal = part.ordinal;
        let weak = model.clone();
        self.inner.root.on_keyboard_input(ctx, move |e, mods| {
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
            weak.model()?.key(ordinal, key, mods.shift_key())?;
            Ok(())
        });
        let weak = model.clone();
        self.inner.root.on_set_value_requested(ctx, move |e| {
            let AutomationValue::Number(value) = e.event.value else {
                anyhow::bail!("Slider needs a numeric value")
            };
            weak.model()?.input(ordinal, value)?;
            Ok(())
        });
        let focused = layers.clone();
        self.inner.root.on_focused(ctx, move |_| {
            focused.focus(ordinal);
            Ok(())
        });
        self.inner.root.on_blurred(ctx, move |_| {
            layers.blur();
            Ok(())
        });
        pointer.install_target(ctx, self.inner.root.as_mut(), model, Some(ordinal));
        Ok(())
    }
}
fn before(v: &mut Thumb, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
    if let (Some(model), Some(part), Some(theme)) = (&v.model, &v.part, &v.theme)
        && let Some(s) = model.model()?.thumb_reading(part.ordinal)?
    {
        let style = theme.style.get_val();
        let shown = part.visible.get_val();
        if v.configured == Some((s, style, shown)) {
            return v.inner.before_compute_layout(ctx, visible);
        }
        v.configured = Some((s, style, shown));
        v.inner.root.semantics_handle().set_excluded(!shown);
        let size = if theme.style.get_val() == Style::Nova {
            12.
        } else {
            16.
        };
        v.inner
            .root
            .width(px(size))
            .height(px(size))
            .semantic_value(s.value)
            .semantic_numeric_range(
                SemanticNumericRange::new(s.scale.min, s.scale.max).map_err(anyhow::Error::new)?,
            )
            .semantic_orientation(if s.orientation == SliderOrientation::Vertical {
                SemanticOrientation::Vertical
            } else {
                SemanticOrientation::Horizontal
            })
            .semantic_disabled(s.disabled);
        // The source div remains hoverable with its nested input disabled. Disable focus
        // and proposals separately, preserving the div's hover paint and pointer tracking.
        v.inner
            .root
            .interaction_handle()
            .set_focus_target(!s.disabled && shown);
    }
    v.inner.before_compute_layout(ctx, visible)
}
fn after(v: &mut Thumb, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    // Revoking a focus capability leaves Core's raw-input owner intact. An HTML-disabled
    // range instead blurs immediately; clear only our own owner while retaining div hover.
    if v.configured
        .is_some_and(|(s, _, shown)| s.disabled || !shown)
        && ctx.build_context().focused_element() == Some(v.inner.root.id())
    {
        ctx.request_clear_focus();
    }
    if let Some(part) = &v.part {
        let layout = ctx.tree.layout(v.inner.root.id())?;
        part.size.set((layout.size.width, layout.size.height));
        part.content_size.set(layout::content_size(layout));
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
