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
    pub position: StateCell<(f32, f32)>,
    pub name: gfx_ui::var::State<String>,
}
impl Part {
    pub fn new(ordinal: usize) -> Self {
        Self {
            ordinal,
            id: Cell::new(None),
            size: Cell::new((0., 0.)),
            position: StateCell::new((0., 0.)),
            name: gfx_ui::var::State::default(),
        }
    }
}
#[derive(WidgetTrace)]
pub(super) struct Thumb {
    #[widget_trace]
    inner: Box<Rect>,
    model: Option<SliderContext>,
    part: Option<Rc<Part>>,
    theme: Option<Theme>,
    bindings: Bindings,
    hover: StateCell<bool>,
    configured: Option<(super::super::model::ThumbReading, Style)>,
}
fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Thumb>> {
    let inner = Rect::build(ctx)?;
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
    ) -> gfx_ui::errors::Result<()> {
        self.bindings.clear();
        self.inner.drop_events(ctx)?;
        self.model = Some(model.clone());
        self.part = Some(part.clone());
        self.theme = Some(theme.clone());
        part.id.set(Some(self.inner.id()));
        self.inner
            .position(absolute())
            .border_radius(BorderRadius::all(9999.))
            .color(Color::WHITE)
            .border_widths(gfx_ui::props::BorderWidths::all(1.));
        let position = part.position.clone();
        self.inner
            .inset_left(&self.bindings.cell([position.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentageAuto::length(position.get_val().0)
            }));
        let position = part.position.clone();
        self.inner
            .inset_top(&self.bindings.cell([position.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentageAuto::length(position.get_val().1)
            }));
        let tokens = theme.tokens.clone();
        let style = theme.style.clone();
        self.inner.border_color(self.bindings.value(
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
        self.inner.ring(
            &width,
            self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(crate::theme::alpha(tokens.get_val().ring, 0.5))
            }),
        );
        self.inner
            .semantic_role(SemanticRole::Slider)
            .accessible_name(&part.name);
        let hover = self.hover.clone();
        self.inner.on_hovered(ctx, move |_| {
            hover.set_if_changed(true);
            Ok(())
        });
        let hover = self.hover.clone();
        self.inner.on_hovered_out(ctx, move |_| {
            hover.set_if_changed(false);
            Ok(())
        });
        let ordinal = part.ordinal;
        let weak = model.clone();
        self.inner.on_keyboard_input(ctx, move |e, mods| {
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
        self.inner.on_set_value_requested(ctx, move |e| {
            let AutomationValue::Number(value) = e.event.value else {
                anyhow::bail!("Slider needs a numeric value")
            };
            weak.model()?.input(ordinal, value)?;
            Ok(())
        });
        self.inner.on_focused(ctx, |_| Ok(()));
        pointer.install_target(ctx, self.inner.as_mut(), model, Some(ordinal));
        Ok(())
    }
}
fn before(v: &mut Thumb, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
    if let (Some(model), Some(part), Some(theme)) = (&v.model, &v.part, &v.theme)
        && let Some(s) = model.model()?.thumb_reading(part.ordinal)?
    {
        let style = theme.style.get_val();
        if v.configured == Some((s, style)) {
            return v.inner.before_compute_layout(ctx, visible);
        }
        v.configured = Some((s, style));
        let size = if theme.style.get_val() == Style::Nova {
            12.
        } else {
            16.
        };
        v.inner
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
        v.inner.interaction_handle().set_focus_target(!s.disabled);
    }
    v.inner.before_compute_layout(ctx, visible)
}
fn after(v: &mut Thumb, _ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    if let Some(part) = &v.part {
        part.size.set(v.inner.get_base().get_size());
    }
    Ok(false)
}
fn hit(
    v: &Thumb,
    r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    c: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    v.inner.hit_test(r, p, c)
}
native_alias!([] Thumb => Rect, build:build, before:before, hit:hit, after:after);
