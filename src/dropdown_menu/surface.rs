use super::{
    AnchorRect, DropdownMenuContext, DropdownMenuStatus, Placement, Position, PositionOffsets,
    Side, model::MenuRecipe,
};
use crate::{
    anchored::Collision,
    anchored_view::{AnchoredContentProps, AnchoredLayout},
    dialog::{DialogContext, PopupSurface, SurfaceSources},
    direction::Direction,
    native_alias::native_alias,
    scroll_area::{CssScrollbar, ScrollAreaContext, ScrollBar, ScrollBarProps, ScrollOrientation},
    style::Style,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynChildren, Rect},
    ids::ElementId,
    interaction::component_event::DismissSource,
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{Dimension, LengthPercentageAuto, Overflow},
    },
    macros::{WidgetTrace, component},
    prelude::*,
    props::{BorderRadius, RectShadow, RectShadowLayer},
    scene::scene_ctx::SceneCtx,
    semantics::{SemanticOrientation, SemanticRole},
    text::TextStyle,
    var::{State, StateCell, WatchHandle},
};

#[derive(Clone)]
pub(crate) struct SurfaceConfig {
    pub menu: DropdownMenuContext,
    pub nested: bool,
    pub(super) recipe: MenuRecipe,
    pub translucent: Option<StateCell<bool>>,
    pub position: StateCell<Position>,
    pub offsets: State<PositionOffsets>,
    pub viewport: StateCell<Option<(f32, f32)>>,
    pub layout_direction: StateCell<Direction>,
}
impl SurfaceConfig {
    fn has_css_scrollbar(&self) -> bool {
        cfg!(windows) && (self.recipe != MenuRecipe::Menubar || self.nested)
    }

    fn collision(&self) -> Collision {
        match (self.recipe, self.nested) {
            // Every official SubmenuRoot uses the popup fallback axis, including DropdownMenuSub.
            (_, true) => Collision::Popup,
            (MenuRecipe::Context, false) => Collision::ContextMenu,
            _ => Collision::Dropdown,
        }
    }
}

#[component(hierarchy:root {popup {viewport {scroller {body}} scrollbar}})]
struct Surface<C: Widget + StyleExt + 'static> {
    #[child]
    root: Rect,
    #[child]
    #[portal]
    #[view_transform]
    #[opacity]
    popup: Rect,
    #[child]
    viewport: Rect,
    #[child]
    #[view_transform]
    scroller: Rect,
    #[child]
    body: C,
    #[child]
    scrollbar: ScrollBar,
}

fn reveal_offset(top: f32, height: f32, offset: f32, viewport: f32) -> f32 {
    if top < offset || height >= viewport {
        top
    } else {
        offset.max(top + height - viewport)
    }
}

fn menu_scrollbar_inset(gutter: f32, has_scrollbar: bool) -> LengthPercentageAuto {
    LengthPercentageAuto::length(if has_scrollbar { gutter } else { 0.0 })
}

fn scrollbar_side(has_scrollbar: bool) -> LengthPercentageAuto {
    if has_scrollbar {
        LengthPercentageAuto::length(0.0)
    } else {
        LengthPercentageAuto::auto()
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Fit {
    anchor: AnchorRect,
    viewport: (f32, f32),
    natural: (f32, f32),
    position: Position,
    direction: Direction,
    flow: Direction,
    collision: Collision,
}
impl Fit {
    fn height(self) -> anyhow::Result<f32> {
        let Self {
            anchor,
            viewport,
            natural,
            position,
            direction,
            flow,
            collision,
        } = self;
        if collision == Collision::ContextMenu {
            let bias = if position.side.vertical() { 1.0 } else { 0.0 };
            return Ok((viewport.1 - 10.0 - bias).max(0.0));
        }
        let placement = collision
            .resolve_without_arrow(
                anchor,
                (natural.0.into(), natural.1.into()),
                (viewport.0.into(), viewport.1.into()),
                position,
                direction,
                flow,
            )?
            .placement;
        let height = match placement.side {
            Side::Top => anchor.y - position.side_offset - 5.0,
            Side::Bottom => {
                f64::from(viewport.1) - anchor.y - anchor.height - position.side_offset - 5.0
            }
            _ => f64::from(viewport.1) - 10.0,
        };
        Ok(height.max(0.0) as f32)
    }
}

/// A native portal with a typed retained body. Width, clipping and positioning follow the
/// measured anchor and viewport without rebuilding rows.
#[derive(WidgetTrace)]
pub struct DropdownMenuContent<C: Widget + StyleExt + 'static = DynChildren> {
    #[widget_trace]
    inner: Box<Surface<C>>,
    layout: AnchoredLayout,
    boundary: crate::portal_boundary::Boundary,
    scroll: ScrollAreaContext,
    _scroll_binding: WatchHandle,
    scrollbar_gutter: StateCell<f32>,
    max_height: StateCell<LengthPercentageAuto>,
    available_space: StateCell<Option<(f32, f32)>>,
    fit: Option<Fit>,
    last_focused: Option<ElementId>,
    config: Option<SurfaceConfig>,
    anchor: Option<StateCell<Option<AnchorRect>>>,
}
/// A submenu uses the same portal parts with a separate, intrinsic-width recipe.
pub type DropdownMenuSubContent<C = DynChildren> = DropdownMenuContent<C>;

impl<C: Widget + StyleExt + 'static> DropdownMenuContent<C> {
    fn build_content(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let mut inner = Surface::<C>::build(ctx)?;
        let boundary =
            crate::portal_boundary::Boundary::new(ctx, inner.root.as_ref(), inner.popup.as_ref())?;
        let mut layout = AnchoredLayout::new(ctx, inner.root.as_mut())?;
        let available_space = layout.track_available_space();
        let scroll = ScrollAreaContext::new(ctx, inner.viewport.as_ref(), StateCell::default())?;
        let matrix = StateCell::new(Affine::IDENTITY);
        let scroll_binding = scroll.watch_scroll({
            let matrix = matrix.clone();
            move |snapshot| {
                matrix.set_if_changed(Affine::translate((0.0, -f64::from(snapshot.offset.1))));
            }
        });
        let max_height = StateCell::new(LengthPercentageAuto::auto());
        inner
            .root
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(px(0.0))
            .height(px(0.0))
            .overflow_x(Overflow::Clip)
            .overflow_y(Overflow::Clip)
            .color(Color::TRANSPARENT);
        inner
            .popup
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .flex_direction(flex_column())
            .translate(&layout.matrix())
            .semantic_role(SemanticRole::Menu)
            .semantic_orientation(SemanticOrientation::Vertical);
        inner
            .viewport
            .flex_direction(flex_column())
            .min_height(px(0.0))
            .max_height(&max_height)
            .overflow_x(Overflow::Hidden)
            .overflow_y(Overflow::Scroll)
            .clip_children(true)
            .semantic_clips_children(true)
            .color(Color::TRANSPARENT);
        inner
            .scroller
            .flex_direction(flex_column())
            .flex_shrink(0.0)
            .color(Color::TRANSPARENT)
            .translate(&matrix);
        inner.body.flex_direction(flex_column()).pad(px(4.0));
        let motion = scroll.clone();
        inner.viewport.on_wheel(ctx, move |e| {
            if !e.event.modifiers.control_key() {
                let (_, y) = e.remaining_delta();
                let (_, delta) = motion.scroll_by(0.0, -y * 40.0)?;
                e.consume_delta(0.0, -delta / 40.0);
            }
            Ok(())
        });
        let motion = scroll.clone();
        inner.viewport.on_scroll_by(ctx, move |e| {
            let (_, y) = e.remaining_delta();
            let (_, delta) = motion.scroll_by(0.0, -y)?;
            e.consume_delta(0.0, -delta);
            Ok(())
        });
        inner.popup.interaction_handle().set_focus_target(true);
        inner.popup.interaction_handle().set_tab_stop(false);
        Ok(Box::new(Self {
            inner,
            layout,
            boundary,
            scroll,
            _scroll_binding: scroll_binding,
            scrollbar_gutter: StateCell::new(0.0),
            max_height,
            available_space,
            fit: None,
            last_focused: None,
            config: None,
            anchor: None,
        }))
    }
    pub fn body_mut(&mut self) -> &mut Box<C> {
        &mut self.inner.body
    }
    pub fn surface_mut(&mut self) -> &mut Rect {
        self.inner.popup.as_mut()
    }
    pub fn popup_id(&self) -> ElementId {
        self.inner.popup.id()
    }
    pub fn placement(&self) -> StateCell<Option<Placement>> {
        self.layout.accepted.clone()
    }
    fn before(&mut self, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
        self.boundary.prepare(ctx)?;
        self.layout.prepare(ctx)?;
        self.inner.before_compute_layout(ctx, visible)
    }
    fn measured(&mut self, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
        let Some(config) = self.config.as_ref() else {
            return Ok(false);
        };
        let Some(model) = config.menu.model() else {
            return Ok(false);
        };
        let mut changed = self.layout.measure(ctx, self.inner.popup.as_ref())?;
        let natural = self.inner.body.get_base().get_size();
        let viewport = self.inner.viewport.get_base().get_size();
        let build = ctx.build_context();
        let has_callbacks = !config.offsets.get_ref().is_empty();
        if has_callbacks {
            // Read the dimensions from the same measured placement that evaluated the
            // author callbacks. A second solve from natural height would supply a size
            // the positioner never published once the scrollport had been capped.
            self.fit = None;
            if let Some((_, available)) = self.available_space.get_val() {
                let cap = LengthPercentageAuto::length(available);
                if self.max_height.get_val() != cap {
                    self.layout.continue_after_sizing();
                    self.max_height.set(cap);
                    changed = true;
                }
            }
        } else if let Some(anchor) = self.anchor.as_ref().and_then(StateCell::get_val) {
            let fit = Fit {
                anchor,
                viewport: config
                    .viewport
                    .get_val()
                    .or_else(|| build.viewport_size())
                    .unwrap_or((960.0, 720.0)),
                natural: (natural.0 + self.scrollbar_gutter.get_val(), natural.1),
                position: config.position.get_val(),
                direction: self.layout.direction().get_val(),
                flow: config.layout_direction.get_val(),
                collision: config.collision(),
            };
            if self.fit != Some(fit) {
                self.max_height
                    .set_if_changed(LengthPercentageAuto::length(fit.height()?));
                self.fit = Some(fit);
            }
        }
        changed |= self
            .scroll
            .measure_layout(viewport, (viewport.0, natural.1), None)?;
        // The desktop browser's overflow-y:auto rail reduces client width only while
        // content overflows. Placement and anchor sizing still use the outer popup box.
        let gutter =
            if config.has_css_scrollbar() && config.menu.is_open() && natural.1 > viewport.1 {
                CssScrollbar::Classic.thickness()
            } else {
                0.0
            };
        changed |= self.scrollbar_gutter.get_val() != gutter;
        self.scrollbar_gutter.set_if_changed(gutter);
        self.inner.scrollbar.enabled(gutter > 0.0);
        let focused = build.focused_element().filter(|id| model.is_row(*id));
        if self.last_focused != focused {
            self.last_focused = focused;
            if let Some(id) = focused {
                changed |= self.reveal(ctx, id)?;
            }
        }
        if let Some(edge) = model.entry.get()
            && matches!(
                config.menu.status(),
                DropdownMenuStatus::Entering | DropdownMenuStatus::Open
            )
        {
            let target = model.focus_edge(&ctx.build_context(), edge)?;
            if let Some(id) = target
                && ctx.request_focus(id, edge != super::model::EntryFocus::Popup)
            {
                if model.is_row(id) {
                    changed |= self.reveal(ctx, id)?;
                }
                model.entry.set(None);
            }
        }
        Ok(changed)
    }
    fn reveal(&self, ctx: &SceneCtx, id: ElementId) -> anyhow::Result<bool> {
        let mut top = 0.0;
        let snapshot = self.scroll.snapshot()?;
        for node in ctx.tree.node(id)?.ancestors() {
            if node.id() == self.inner.viewport.id() {
                return self.scroll.scroll_to(
                    0.0,
                    reveal_offset(
                        top,
                        ctx.tree.layout(id)?.size.height,
                        snapshot.offset.1,
                        snapshot.viewport.1,
                    ),
                );
            }
            top += ctx.tree.layout(node.id())?.location.y;
        }
        Ok(false)
    }
    fn projected(&mut self, _: &mut SceneCtx) -> gfx_ui::errors::Result<()> {
        self.layout.project(self.inner.popup.as_ref());
        Ok(())
    }
    fn hit(
        &self,
        out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.hit_test(out, point, clip)
    }
    fn portal_hit(
        &self,
        out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        point: (f32, f32),
    ) -> gfx_ui::errors::Result<bool> {
        if self.config.as_ref().is_some_and(|c| c.menu.is_open()) {
            self.inner.hit_test_portals(out, point)
        } else {
            Ok(false)
        }
    }
}
native_alias!([<C:Widget+StyleExt+'static>] DropdownMenuContent<C> => Surface<C>,
    build:DropdownMenuContent::build_content,before:DropdownMenuContent::before,hit:DropdownMenuContent::hit,
    after:DropdownMenuContent::measured,projected:DropdownMenuContent::projected,portal_hit:DropdownMenuContent::portal_hit);

impl DropdownMenuContent<DynChildren> {
    pub fn body(&self) -> gfx_ui::elements::DynChildrenHandle {
        self.inner.body.handle()
    }
}
impl<C: Widget + StyleExt + WidgetTraceNode + 'static> PopupSurface<()> for DropdownMenuContent<C> {
    type Config = SurfaceConfig;

    fn configure_surface(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &DialogContext,
        sources: SurfaceSources<'_>,
        config: &SurfaceConfig,
    ) -> gfx_ui::errors::Result<()> {
        let model = config.menu.validate(ctx)?;
        self.layout.set_collision(config.collision());
        // The source's exit keyframe fades and scales about the popup's transform origin.
        // Only the enter keyframe applies the side-dependent translation.
        self.layout
            .set_entry_slide(if config.recipe == MenuRecipe::Menubar {
                Some(model.dialog.state()?.open)
            } else {
                None
            });
        self.layout.configure(
            ctx,
            self.inner.root.as_mut(),
            self.inner.popup.as_mut(),
            AnchoredContentProps {
                anchor: sources.anchor,
                position: config.position.get_val(),
                position_source: Some(&config.position),
                offsets: Some(&config.offsets),
                progress: Some(sources.progress),
                viewport: None,
                layout_direction: Some(&config.layout_direction),
            },
            (0.0, 0.0),
            Some(&config.viewport),
        )?;
        let b = &self.layout.bindings;
        let id = self.popup_id();
        model.bind_popup(id, b);
        self.config = Some(config.clone());
        self.anchor = Some(sources.anchor.clone());
        let popup = &mut self.inner.popup;
        let nested = config.nested;
        if config.recipe == MenuRecipe::Context || nested {
            popup
                .width(Dimension::auto())
                .min_width(px(match config.recipe {
                    MenuRecipe::Dropdown => 96.0,
                    MenuRecipe::Context => 144.0,
                    MenuRecipe::Menubar => 128.0,
                }));
        } else {
            let minimum = if config.recipe == MenuRecipe::Menubar {
                144.0
            } else {
                128.0
            };
            let anchor = sources.anchor.clone();
            popup.width(&b.cell([anchor.dependency()], move || {
                Dimension::length(
                    anchor
                        .get_val()
                        .map_or(minimum, |a| (a.width as f32).max(minimum)),
                )
            }));
        }
        let tokens = theme.tokens.clone();
        if let Some(translucent) = &config.translucent {
            let blur = translucent.clone();
            popup.backdrop_blur(&b.cell([blur.dependency()], move || {
                if blur.get_val() { 40.0 } else { 0.0 }
            }));
            let saturation = translucent.clone();
            popup.backdrop_saturation(&b.cell([saturation.dependency()], move || {
                if saturation.get_val() { 1.5 } else { 1.0 }
            }));
            let translucent = translucent.clone();
            popup.color(
                b.value([tokens.dependency(), translucent.dependency()], move || {
                    let color = tokens.get_val().popover;
                    Brush::Solid(if translucent.get_val() {
                        alpha(color, 0.7)
                    } else {
                        color
                    })
                }),
            );
        } else {
            popup.color(b.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().popover)
            }));
        }
        let (tokens, style) = (theme.tokens.clone(), theme.style.clone());
        let radius = b.cell([tokens.dependency(), style.dependency()], move || {
            BorderRadius::all(
                tokens.get_val().radius
                    * if style.get_val() == Style::Nova {
                        1.0
                    } else {
                        0.8
                    },
            )
        });
        popup.border_radius(&radius);
        if config.has_css_scrollbar() {
            // Clip the viewport and the scrollbar together at the popup's corners.
            popup.clip_children(true);
            let (gutter, direction) = (
                self.scrollbar_gutter.clone(),
                config.layout_direction.clone(),
            );
            self.inner
                .viewport
                .border_radius(BorderRadius::all(0.0))
                .margin_left(&b.cell([gutter.dependency(), direction.dependency()], {
                    let (gutter, direction) = (gutter.clone(), direction.clone());
                    move || {
                        menu_scrollbar_inset(
                            gutter.get_val(),
                            direction.get_val() == Direction::Rtl,
                        )
                    }
                }))
                .margin_right(&b.cell([gutter.dependency(), direction.dependency()], {
                    let direction = direction.clone();
                    move || {
                        menu_scrollbar_inset(
                            gutter.get_val(),
                            direction.get_val() == Direction::Ltr,
                        )
                    }
                }));
            let scrollbar = &mut self.inner.scrollbar;
            scrollbar.configure(ctx, theme, &self.scroll, ScrollBarProps::default())?;
            scrollbar.use_css_skin(
                ctx,
                theme,
                ScrollOrientation::Vertical,
                CssScrollbar::Classic,
            )?;
            scrollbar
                .position(absolute())
                .inset_top(px(0.0))
                .inset_bottom(px(0.0))
                .inset_left(&b.cell([direction.dependency()], {
                    let direction = direction.clone();
                    move || scrollbar_side(direction.get_val() == Direction::Rtl)
                }))
                .inset_right(&b.cell([direction.dependency()], move || {
                    scrollbar_side(direction.get_val() == Direction::Ltr)
                }));
        } else {
            self.inner.viewport.border_radius(&radius);
        }
        let tokens = theme.tokens.clone();
        popup.shadows(b.value([tokens.dependency()], move || {
            let shadow = |y, blur, spread| {
                RectShadowLayer::new(
                    RectShadow::new(0.0, y, blur).outer().spread(spread),
                    Color::rgba(0, 0, 0, 0.1),
                )
            };
            let (first, second) = if nested {
                (shadow(10.0, 7.5, -3.0), shadow(4.0, 3.0, -4.0))
            } else {
                (shadow(4.0, 3.0, -1.0), shadow(2.0, 2.0, -2.0))
            };
            vec![
                RectShadowLayer::new(
                    RectShadow::new(0.0, 0.0, 0.0).outer().spread(1.0),
                    alpha(tokens.get_val().foreground, 0.1),
                ),
                first,
                second,
            ]
        }));
        let tokens = theme.tokens.clone();
        ctx.provide_default_text_style(
            id,
            b.value([tokens.dependency()], move || TextStyle {
                family: Some(crate::theme::FONT_FAMILY),
                font_size: Some(14.0),
                line_height: Some(20.0.into()),
                color: Some(Brush::Solid(tokens.get_val().popover_foreground)),
                ..Default::default()
            }),
        )?;
        let menu = config.menu.clone();
        popup.on_keyboard_input(ctx, move |e, modifiers| {
            if e.is_focused(id)
                && let Some(model) = menu.model()
            {
                model.keyboard(e, modifiers, None)?;
            }
            Ok(())
        });
        if nested {
            let menu = config.menu.clone();
            popup.on_dismiss_requested(ctx, move |event| {
                if event.event.source != DismissSource::OutsidePointer {
                    return Ok(());
                }
                // The native dismiss stack delivers only to its topmost popup. Close any
                // enclosing menus outside the same press while keeping the nearest hit ancestor.
                let mut current = menu.model();
                let mut outside = None;
                let pointer = event.pointer();
                while let Some(model) = current {
                    let parent = model
                        .parent
                        .borrow()
                        .as_ref()
                        .and_then(DropdownMenuContext::model);
                    let Some(parent) = parent else { break };
                    let state = parent.dialog.state()?;
                    if parent.popup.get().is_some_and(|id| pointer.is_within(id))
                        || (parent.parent.borrow().is_none()
                            && parent
                                .bar
                                .borrow()
                                .as_ref()
                                .and_then(super::bar::MenubarContext::model)
                                .is_some_and(|bar| pointer.is_within(bar.id)))
                        || state
                            .trigger
                            .get_val()
                            .is_some_and(|id| pointer.is_within(id))
                    {
                        break;
                    }
                    outside = Some(parent.clone());
                    current = Some(parent);
                }
                if let Some(model) = outside {
                    model.dialog.dismiss_from_event(event)?;
                }
                Ok(())
            });
            context.register_hover_popup(ctx, id, &self.layout.bounds, &self.layout.accepted, b)?;
            let link = context.clone();
            popup.on_hovered(ctx, move |_| link.hover_popup_enter(id));
            let link = context.clone();
            popup.on_hovered_out(ctx, move |e| link.hover_popup_leave(id, e.pointer()));
        }
        Ok(())
    }
    fn panel(&mut self) -> &mut Rect {
        self.inner.popup.as_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menubar_root_and_submenu_slide_only_on_entry() {
        use crate::{anchored::Align, dialog::Presentation};
        use gfx_ui::lib::peniko::kurbo::{Point, Vec2};

        gfx_ui::testing::with_build_context(|ctx| {
            for (nested, side, slide) in [
                (false, Side::Bottom, (0.0, -8.0)),
                (true, Side::Right, (-8.0, 0.0)),
            ] {
                let menu = crate::dropdown_menu::DropdownMenu::build(ctx).unwrap();
                let menu = menu.context();
                let dialog = menu.model().unwrap().dialog.clone();
                let state = dialog.state().unwrap();
                state.open.set(true);
                let progress = StateCell::new(1.0);
                let mut popup = DropdownMenuContent::<DynChildren>::build(ctx).unwrap();
                popup
                    .configure_surface(
                        ctx,
                        &Theme::default(),
                        &dialog,
                        SurfaceSources {
                            progress: &progress,
                            overlay_progress: &progress,
                            show_close: &StateCell::new(false),
                            presentation: &StateCell::new(Presentation::Dialog),
                            anchor: &StateCell::new(None),
                            anchor_clipped: &StateCell::default(),
                        },
                        &SurfaceConfig {
                            menu,
                            nested,
                            recipe: MenuRecipe::Menubar,
                            translucent: None,
                            position: StateCell::new(Position {
                                side,
                                ..Default::default()
                            }),
                            offsets: State::new(PositionOffsets::default()),
                            viewport: StateCell::new(None),
                            layout_direction: StateCell::new(Direction::Ltr),
                        },
                    )
                    .unwrap();
                // Keep placement and the transform origin fixed and sample the same Motion
                // progress for entry and exit. Scaling alone must keep the pivot stationary.
                let origin = Point::new(18.0, 8.0);
                popup.layout.accepted.set(Some(Placement {
                    x: 88.0,
                    y: 104.0,
                    side,
                    align: Align::Start,
                    origin: (origin.x, origin.y),
                    anchor_hidden: false,
                }));
                let matrix = popup.layout.matrix();
                let pivot = matrix.get_val() * origin;
                let half = 0.197597_f32;
                progress.set(half);
                let entry = matrix.get_val() * origin;
                let remaining = f64::from(1.0 - half);
                assert!(
                    entry.distance(pivot + Vec2::new(slide.0 * remaining, slide.1 * remaining))
                        < 1e-5
                );
                state.open.set(false);
                let exit = matrix.get_val();
                assert!(
                    (exit * origin).distance(pivot) < 1e-5,
                    "{side:?} exit slides"
                );
                assert!((exit.as_coeffs()[0] - (0.95 + 0.05 * f64::from(half))).abs() < 1e-5);
            }
        });
    }

    #[test]
    fn submenu_height_tracks_the_selected_fallback_axis() {
        let fit = Fit {
            anchor: AnchorRect {
                x: 94.0,
                y: 80.0,
                width: 12.0,
                height: 32.0,
            },
            viewport: (200.0, 300.0),
            natural: (144.0, 128.0),
            position: Position {
                side: Side::Right,
                align: crate::anchored::Align::Start,
                side_offset: 0.0,
                align_offset: 4.0,
            },
            direction: Direction::Ltr,
            flow: Direction::Ltr,
            collision: Collision::Popup,
        };
        // Neither side fits horizontally. An official submenu can fall below the row.
        gfx_ui::testing::with_build_context(|ctx| {
            let menu = crate::dropdown_menu::DropdownMenu::build(ctx).unwrap();
            let nested = SurfaceConfig {
                menu: menu.context(),
                nested: true,
                recipe: MenuRecipe::Dropdown,
                translucent: None,
                position: StateCell::new(fit.position),
                offsets: State::new(PositionOffsets::default()),
                viewport: StateCell::new(None),
                layout_direction: StateCell::new(Direction::Ltr),
            };
            assert_eq!(
                Fit {
                    collision: nested.collision(),
                    ..fit
                }
                .height()
                .unwrap(),
                183.0
            );
        });
        assert_eq!(
            Fit {
                collision: Collision::Dropdown,
                ..fit
            }
            .height()
            .unwrap(),
            290.0
        );
    }

    #[test]
    fn tall_content_uses_the_usable_side_and_reveal_aligns_an_oversized_row_to_the_top() {
        let fit = Fit {
            anchor: AnchorRect {
                x: 20.0,
                y: 150.0,
                width: 60.0,
                height: 32.0,
            },
            viewport: (400.0, 210.0),
            natural: (128.0, 420.0),
            position: Position::default(),
            direction: Direction::Ltr,
            flow: Direction::Ltr,
            collision: Collision::Dropdown,
        };
        assert_eq!(fit.height().unwrap(), 141.0);
        assert_eq!(reveal_offset(382.0, 28.0, 0.0, 141.0), 269.0);
        assert_eq!(reveal_offset(4.0, 28.0, 279.0, 141.0), 4.0);
        assert_eq!(reveal_offset(115.0, 152.0, 40.0, 141.0), 115.0);
    }
}
