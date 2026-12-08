mod tooltip_visibility;

use super::{
    ChartGeometry, ChartLegend, ChartLegendOptions, ChartSpec, ChartStyle, ChartTooltip,
    ChartTooltipOptions,
    layout::{Layout, RetainedLayout, tooltip_position},
    paint,
};
use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{CanvasScene, CanvasView, Rect},
    input::{ElementState, Key, NamedKey},
    interaction::{KeyboardObserver, PointerEvents, WindowKeyEvent},
    layout::StyleExt,
    lib::{
        peniko::kurbo::{Affine, Point},
        taffy::{Dimension, Display, LengthPercentageAuto, Position},
    },
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    var::{Dependency, Derived, State, StateCell},
};
use std::rc::Rc;
use tooltip_visibility::TooltipVisibility;

#[derive(Clone)]
pub struct ChartPlotProps {
    pub spec: ChartSpec,
    pub legend: Option<ChartLegendOptions>,
    pub tooltip: Option<ChartTooltipOptions>,
    pub accessible_name: String,
}

impl ChartPlotProps {
    pub fn new(spec: ChartSpec) -> Self {
        Self {
            spec,
            legend: None,
            tooltip: Some(ChartTooltipOptions::default()),
            accessible_name: "Chart".into(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Tracking {
    #[default]
    Inactive,
    Pointer(Point),
    Keyboard {
        index: usize,
        active: bool,
    },
}

#[component(hierarchy:root {axes cursor canvas overlay legend tooltip},initialize:initialize)]
pub struct ChartPlot {
    #[child]
    pub root: Rect,
    #[child]
    pub axes: CanvasView,
    #[child]
    pub cursor: CanvasView,
    #[child]
    pub canvas: CanvasView,
    #[child]
    pub overlay: CanvasView,
    #[child]
    pub legend: ChartLegend,
    #[child]
    pub tooltip: ChartTooltip,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(State::new(None))]
    spec: State<Option<ChartSpec>>,
    #[default(StateCell::new((0.0, 0.0)))]
    size: StateCell<(f32, f32)>,
    #[default(StateCell::new(0.0))]
    legend_height: StateCell<f32>,
    #[default(StateCell::new((128.0, 0.0)))]
    tooltip_size: StateCell<(f32, f32)>,
    #[default(None)]
    layout: Option<State<RetainedLayout>>,
    #[default(TooltipVisibility::default())]
    tooltip_visibility: TooltipVisibility,
    #[default(None)]
    escape_observer: Option<KeyboardObserver>,
}

impl ChartPlot {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        let tooltip = self.tooltip_visibility.clone();
        self.escape_observer = Some(ctx.keyboard_observer(self.id(), move |event| {
            if let WindowKeyEvent::Input { input, .. } = event
                && input.state == ElementState::Pressed
                && input.logical_key == Key::Named(NamedKey::Escape)
            {
                tooltip.dismiss();
            }
            Ok(())
        })?);
        Ok(())
    }

    /// Replace the data without recreating the chart, pointer handler, or any surrounding widgets.
    pub fn set_spec(&self, spec: ChartSpec) -> gfx_ui::errors::Result<()> {
        spec.validate()?;
        self.spec.set_if_changed(Some(spec));
        Ok(())
    }

    pub fn geometry(&self) -> ChartGeometry {
        self.layout
            .as_ref()
            .map_or_else(ChartGeometry::default, |layout| {
                layout.get_ref().0.geometry.clone()
            })
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        style: &ChartStyle,
        props: ChartPlotProps,
    ) -> gfx_ui::errors::Result<()> {
        ctx.validate_owner(self.id())?;
        props.spec.validate()?;
        self.root.drop_events(ctx)?;
        self.legend.root.drop_events(ctx)?;
        self.tooltip.root.drop_events(ctx)?;
        self.bindings.clear();
        self.tooltip_visibility.reset();
        self.escape_observer.as_ref().unwrap().set_enabled(false);
        self.spec.set_if_changed(Some(props.spec));
        let tracking = StateCell::new(Tracking::Inactive);
        let legend_top = props.legend.as_ref().is_some_and(|options| options.at_top);
        let show_legend = props.legend.is_some();
        let measure = self.legend_height.clone();
        let size = self.size.clone();
        let tokens = style.theme.tokens.clone();
        let config = style.config.clone();
        let spec = self.spec.clone();
        let b = &self.bindings;
        let layout = b.value(
            [
                config.dependency(),
                tokens.dependency(),
                spec.dependency(),
                size.dependency(),
                measure.dependency(),
            ],
            move || {
                let spec = spec.get_ref();
                let config = config.get_ref();
                RetainedLayout(Rc::new(spec.as_ref().map_or_else(
                    Layout::default,
                    |spec| {
                        let height = if show_legend { measure.get_val() } else { 0.0 };
                        Layout::build(
                            spec,
                            size.get_val(),
                            (legend_top, height),
                            &config,
                            tokens.get_val(),
                        )
                    },
                )))
            },
        );
        self.layout = Some(layout.as_state().clone());
        let owner = self.id();
        let size = self.size.clone();
        self.root.on_layout_update(ctx, move |e| {
            size.set_if_changed(e.size(owner)?);
            Ok(())
        });
        self.root
            .semantic_role(SemanticRole::Region)
            .accessible_name(props.accessible_name);
        for canvas in [
            &mut self.axes,
            &mut self.cursor,
            &mut self.canvas,
            &mut self.overlay,
        ] {
            canvas
                .position(Position::Absolute)
                .inset_top(px(0.0))
                .inset_left(px(0.0))
                .width(pct(100.0))
                .height(pct(100.0))
                .exclude_from_semantics();
            canvas.set_pointer_events(PointerEvents::None);
        }
        let l = layout.clone();
        let t = style.theme.tokens.clone();
        self.axes.scene(scene(b, [l.dependency()], move || {
            paint::axes(l.get().0.clone(), t.get_val())
        }));
        let l = layout.clone();
        self.canvas.scene(scene(b, [l.dependency()], move || {
            paint::marks(l.get().0.clone())
        }));
        self.cursor.scene(CanvasScene::default());

        self.legend
            .root
            .display(if show_legend { flex() } else { Display::None });
        if let Some(options) = props.legend {
            let l = layout.clone();
            let entries = b.value([l.dependency()], move || l.get().0.legend.clone());
            self.legend
                .configure(ctx, style, entries.as_state(), options)?;
            let offset = |pick: fn(&ChartSpec) -> f64| {
                let spec = self.spec.clone();
                b.cell([spec.dependency()], move || {
                    LengthPercentageAuto::length(spec.get_ref().as_ref().map_or(0.0, pick) as f32)
                })
            };
            self.legend
                .root
                .position(Position::Absolute)
                .inset_left(&offset(|spec| spec.margins.left))
                .inset_right(&offset(|spec| spec.margins.right))
                .width(Dimension::auto());
            self.legend.root.set_pointer_events(PointerEvents::None);
            if !legend_top {
                self.legend
                    .root
                    .inset_top(auto())
                    .inset_bottom(&offset(|spec| spec.margins.bottom));
            } else {
                self.legend
                    .root
                    .inset_top(&offset(|spec| spec.margins.top))
                    .inset_bottom(auto());
            }
            let id = self.legend.root.id();
            let height = self.legend_height.clone();
            self.legend.root.on_layout_update(ctx, move |e| {
                height.set_if_changed(e.size(id)?.1);
                Ok(())
            });
        }
        self.tooltip.root.display(if props.tooltip.is_some() {
            flex()
        } else {
            Display::None
        });
        let Some(options) = props.tooltip else {
            self.overlay.scene(CanvasScene::default());
            self.root.interaction_handle().set_tab_stop(false);
            return Ok(());
        };
        self.root.interaction_handle().set_tab_stop(true);
        let show_cursor = options.cursor;
        let l = layout.clone();
        let pointer = tracking.clone();
        let selected = b.cell(
            [l.dependency(), pointer.dependency()],
            move || match pointer.get_val() {
                Tracking::Inactive | Tracking::Keyboard { active: false, .. } => None,
                Tracking::Pointer(point) => l.get().0.pointer(point),
                Tracking::Keyboard {
                    index,
                    active: true,
                } => l.get().0.at_index(index),
            },
        );
        let visibility = self.tooltip_visibility.clone();
        b.watch(selected.as_state(), move |selection| {
            visibility.update(selection.map(|selection| selection.anchor));
        });
        let shown = self.tooltip_visibility.bind(b);
        self.tooltip.root.visible(&shown);
        self.escape_observer.as_ref().unwrap().set_enabled(true);
        let s = selected.clone();
        let active = b.cell([s.dependency()], move || {
            s.get_val().map(|selection| selection.index)
        });
        let l = layout.clone();
        let a = active.clone();
        self.overlay
            .scene(scene(b, [l.dependency(), a.dependency()], move || {
                paint::highlight(l.get().0.clone(), a.get_val())
            }));
        if show_cursor {
            let l = layout.clone();
            let a = active.clone();
            let t = style.theme.tokens.clone();
            self.cursor
                .scene(scene(b, [l.dependency(), a.dependency()], move || {
                    paint::cursor(l.get().0.clone(), a.get_val(), t.get_val())
                }));
        }
        let l = layout.clone();
        let a = active.clone();
        let data = b.value([l.dependency(), a.dependency()], move || {
            let layout = l.get();
            layout
                .0
                .data(a.get_val().and_then(|index| layout.0.at_index(index)))
        });
        self.tooltip
            .configure(ctx, style, data.as_state(), options)?;
        let l = layout.clone();
        let s = selected.clone();
        let measure = self.tooltip_size.clone();
        self.tooltip
            .root
            .position(Position::Absolute)
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .translate(&b.cell(
                [l.dependency(), s.dependency(), measure.dependency()],
                move || {
                    let anchor = s.get_val().map_or(Point::ORIGIN, |selection| {
                        tooltip_position(
                            l.get().0.geometry.plot,
                            selection.anchor,
                            measure.get_val(),
                        )
                    });
                    Affine::translate((anchor.x, anchor.y))
                },
            ));
        let id = self.tooltip.root.id();
        let size = self.tooltip_size.clone();
        self.tooltip.root.on_layout_update(ctx, move |e| {
            size.set_if_changed(e.size(id)?);
            Ok(())
        });
        self.install_input(ctx, layout.as_state(), &tracking);
        Ok(())
    }

    fn install_input(
        &mut self,
        ctx: &mut BuildContext,
        layout: &State<RetainedLayout>,
        tracking: &StateCell<Tracking>,
    ) {
        let owner = self.id();
        let pointer = tracking.clone();
        self.root.on_mouse_move(ctx, move |e| {
            if let Some((x, y)) = e.global_pos(owner) {
                pointer.set_if_changed(Tracking::Pointer(Point::new(
                    f64::from(e.event.x - x),
                    f64::from(e.event.y - y),
                )));
            }
            Ok(())
        });
        let pointer = tracking.clone();
        self.root.on_hovered_out(ctx, move |_| {
            if matches!(pointer.get_val(), Tracking::Pointer(_)) {
                pointer.set_if_changed(Tracking::Inactive);
            }
            Ok(())
        });
        let focus = tracking.clone();
        let l = layout.clone();
        self.root.on_focused(ctx, move |e| {
            if e.event.focus_visible
                && focus.get_val() == Tracking::Inactive
                && let Some(selection) = l.get_ref().0.keyboard(None, true)
            {
                focus.set_if_changed(Tracking::Keyboard {
                    index: selection.index,
                    active: true,
                });
            }
            Ok(())
        });
        let focus = tracking.clone();
        self.root.on_blurred(ctx, move |_| {
            if let Tracking::Keyboard { index, .. } = focus.get_val() {
                focus.set_if_changed(Tracking::Keyboard {
                    index,
                    active: false,
                });
            }
            Ok(())
        });
        let key = tracking.clone();
        let l = layout.clone();
        self.root.on_keyboard_input(ctx, move |e, modifiers| {
            if e.event.state != ElementState::Pressed
                || !e.is_focused(owner)
                || modifiers.alt_key()
                || modifiers.control_key()
                || modifiers.super_key()
            {
                return Ok(());
            }
            let previous = match key.get_val() {
                Tracking::Keyboard { index, .. } => Some(index),
                Tracking::Pointer(point) => l
                    .get_ref()
                    .0
                    .pointer(point)
                    .map(|selection| selection.index),
                Tracking::Inactive => None,
            };
            let next = match e.event.logical_key {
                Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowRight) => {
                    let forward = e.event.logical_key == Key::Named(NamedKey::ArrowRight);
                    l.get_ref()
                        .0
                        .keyboard(previous, forward)
                        .map(|selection| Tracking::Keyboard {
                            index: selection.index,
                            active: true,
                        })
                }
                Key::Named(NamedKey::Enter) => previous.map(|index| Tracking::Keyboard {
                    index,
                    active: matches!(key.get_val(), Tracking::Keyboard { active: false, .. }),
                }),
                _ => None,
            };
            if let Some(next) = next {
                key.set_if_changed(next);
            }
            Ok(())
        });
    }
}

fn scene(
    bindings: &Bindings,
    inputs: impl IntoIterator<Item = Dependency>,
    compute: impl Fn() -> CanvasScene + 'static,
) -> Derived<CanvasScene> {
    let scene = Derived::computed(inputs, compute);
    let owned = scene.clone();
    bindings.on_retire(move || owned.clear_bindings());
    scene
}
