//! One responsive branch owns the content. Desktop gap, container and rail share one timeline.
use super::{
    model::SidebarContext,
    structure::{Branch, Kind, PanelState, Part, Scope, attributes},
};
use crate::{
    bindings::Bindings,
    data,
    dialog::{DialogDescription, DialogPortal},
    motion,
    owner::Owner,
    sheet::{Sheet, SheetEvents, SheetProps, SheetSide, SheetState, SheetTitle},
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynChildren, DynMutationOutcome, DynSlot, Empty, Rect},
    interaction::PointerEvents,
    layout::StyleExt,
    lib::taffy::{Dimension, LengthPercentage, LengthPercentageAuto, Overflow},
    macros::component,
    motion::{Ease, MotionPolicy},
    prelude::*,
    props::{BorderRadius, BorderWidths, RectShadow, RectShadowLayer},
    text::TextStyle,
    var::StateCell,
};
use std::{
    cell::Cell,
    rc::{Rc, Weak},
    time::Duration,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarSide {
    #[default]
    Left,
    Right,
}
impl SidebarSide {
    fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarVariant {
    #[default]
    Sidebar,
    Floating,
    Inset,
}
impl SidebarVariant {
    fn name(self) -> &'static str {
        match self {
            Self::Sidebar => "sidebar",
            Self::Floating => "floating",
            Self::Inset => "inset",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarCollapsible {
    #[default]
    Offcanvas,
    Icon,
    None,
}
impl SidebarCollapsible {
    fn name(self) -> &'static str {
        match self {
            Self::Offcanvas => "offcanvas",
            Self::Icon => "icon",
            Self::None => "none",
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct SidebarProps<'a> {
    pub side: SidebarSide,
    pub side_source: Option<&'a StateCell<SidebarSide>>,
    pub variant: SidebarVariant,
    pub variant_source: Option<&'a StateCell<SidebarVariant>>,
    pub collapsible: SidebarCollapsible,
    pub collapsible_source: Option<&'a StateCell<SidebarCollapsible>>,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Metrics {
    pub gap: f32,
    pub width: f32,
    pub offset: f32,
}
impl Metrics {
    fn new(state: PanelState, (full, icon): (f32, f32)) -> Self {
        match state.branch {
            Branch::Inline => Self {
                gap: full,
                width: full,
                offset: 0.0,
            },
            Branch::Mobile => Self {
                gap: 0.0,
                width: 0.0,
                offset: 0.0,
            },
            Branch::Desktop if state.offcanvas() => Self {
                gap: 0.0,
                width: full,
                offset: full,
            },
            Branch::Desktop if state.icon() => {
                let decorated = state.variant != SidebarVariant::Sidebar;
                let gap = icon + if decorated { 16.0 } else { 0.0 };
                Self {
                    gap,
                    width: gap + if decorated { 2.0 } else { 0.0 },
                    offset: 0.0,
                }
            }
            Branch::Desktop => Self {
                gap: full,
                width: full,
                offset: 0.0,
            },
        }
    }
}
impl motion::Value for Metrics {
    type Ramp = [(f32, f32); 3];
    fn prepare(start: Self, end: Self) -> Self::Ramp {
        [
            (start.gap, end.gap),
            (start.width, end.width),
            (start.offset, end.offset),
        ]
    }
    fn sample([gap, width, offset]: Self::Ramp, progress: f32) -> Self {
        Self {
            gap: <f32 as motion::Value>::sample(gap, progress),
            width: <f32 as motion::Value>::sample(width, progress),
            offset: <f32 as motion::Value>::sample(offset, progress),
        }
    }
}

pub(super) struct PanelLayout {
    owner: Rc<Owner>,
    pub context: SidebarContext,
    pub state: StateCell<PanelState>,
    pub metrics: StateCell<Metrics>,
    pub viewport: StateCell<(f32, f32)>,
}
#[derive(Clone)]
pub struct SidebarPanelContext(Weak<PanelLayout>);
impl SidebarPanelContext {
    pub fn provider(&self) -> anyhow::Result<SidebarContext> {
        self.0
            .upgrade()
            .map(|layout| layout.context.clone())
            .ok_or_else(|| anyhow::anyhow!("Sidebar panel has retired"))
    }
    pub(super) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<Rc<PanelLayout>> {
        let layout = self
            .0
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Sidebar panel has retired"))?;
        layout.owner.validate(ctx)?;
        Ok(layout)
    }
}

type Factory<W> = Rc<
    dyn for<'a> Fn(
        &mut Box<W>,
        &mut BuildContext<'a>,
        &SidebarPanelContext,
    ) -> gfx_ui::errors::Result<()>,
>;

struct Setup<W> {
    layout: Rc<PanelLayout>,
    theme: Theme,
    factory: Factory<W>,
}

#[component(hierarchy:root {gap body},initialize:initialize,prepare:prepare)]
pub struct Sidebar<W: Widget + StyleExt + WidgetTraceNode + 'static = DynChildren> {
    #[child]
    pub root: Rect,
    #[child]
    pub gap: Empty,
    #[child]
    body: DynSlot,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    owner: Option<Rc<Owner>>,
    #[default(None)]
    setup: Option<Setup<W>>,
    #[default(None)]
    mounted: Option<Branch>,
    #[default(Bindings::default())]
    bindings: Bindings,
}

impl<W: Widget + StyleExt + WidgetTraceNode + 'static> Sidebar<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Rc::new(Owner::new(ctx, self.root.as_ref(), "Sidebar")?));
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Panel, "sidebar")?);
        tag(ctx, self.gap.as_ref(), "sidebar-gap", false)?;
        self.bindings.attach(ctx, self.id())?;
        self.root.flex_direction(flex_column()).flex_shrink(0.0);
        self.gap.width(pct(100.0)).flex_grow(1.0);
        self.body
            .width(pct(100.0))
            .min_height(px(0.0))
            .flex_basis(px(0.0))
            .flex_direction(flex_column());
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)?;
        let Some(setup) = &self.setup else {
            return Ok(());
        };
        let branch = setup.layout.state.get_val().branch;
        if self.mounted == Some(branch) {
            return Ok(());
        }
        let (panel, theme, factory) = (
            SidebarPanelContext(Rc::downgrade(&setup.layout)),
            setup.theme.clone(),
            setup.factory.clone(),
        );
        let slot = self.body.handle();
        let (_, ticket) = match branch {
            Branch::Inline => slot.set_with::<Inline<W>, _>(move |body, ctx| {
                body.configure(ctx, &theme, &panel)?;
                factory(&mut body.content, ctx, &panel)
            }),
            Branch::Desktop => slot.set_with::<DialogPortal<Desktop<W>>, _>(move |portal, ctx| {
                let layout = panel.validate(ctx)?;
                portal.configure_viewport(Some(&layout.viewport));
                portal.content.configure(ctx, &theme, &layout)?;
                factory(&mut portal.content.content, ctx, &panel)
            }),
            Branch::Mobile => slot.set_with::<MobileSheet, _>(move |sheet, ctx| {
                sheet.configure(ctx, &theme, panel, factory)
            }),
        }
        .map_err(anyhow::Error::from)?;
        let reporter = ctx.error_reporter();
        ticket.on_complete(move |outcome| {
            if let DynMutationOutcome::Rejected { error, .. } = outcome {
                reporter.report(anyhow::anyhow!("Sidebar content could not mount: {error}"));
            }
        });
        self.mounted = Some(branch);
        Ok(())
    }

    pub fn configure<F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &SidebarContext,
        props: SidebarProps<'_>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        F: for<'a> Fn(
                &mut Box<W>,
                &mut BuildContext<'a>,
                &SidebarPanelContext,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        let model = context.validate(ctx)?;
        let owner = self.owner.as_ref().unwrap().clone();
        owner.validate(ctx)?;
        let bindings = &self.bindings;
        bindings.clear();
        let side = props
            .side_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.side));
        let variant = props
            .variant_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.variant));
        let collapse = props
            .collapsible_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.collapsible));
        let (mobile, open) = (model.mobile.clone(), model.desktop_open.clone());
        let state = bindings
            .cell(
                [
                    side.dependency(),
                    variant.dependency(),
                    collapse.dependency(),
                    mobile.dependency(),
                    open.dependency(),
                ],
                move || {
                    let collapsible = collapse.get_val();
                    let branch = if collapsible == SidebarCollapsible::None {
                        Branch::Inline
                    } else if mobile.get_val() {
                        Branch::Mobile
                    } else {
                        Branch::Desktop
                    };
                    PanelState {
                        branch,
                        side: side.get_val(),
                        variant: variant.get_val(),
                        collapsible,
                        open: open.get_val(),
                    }
                },
            )
            .as_state()
            .clone();
        let current = state.clone();
        let widths = model.widths.clone();
        let prior = Cell::new(current.get_val().branch);
        let motion = theme.motion.clone();
        let target = bindings.cell(
            [
                current.dependency(),
                widths.dependency(),
                motion.dependency(),
            ],
            move || {
                let state = current.get_val();
                let transition = if prior.replace(state.branch) == Branch::Desktop
                    && state.branch == Branch::Desktop
                    && motion.get_val() != MotionPolicy::Instant
                {
                    MotionPolicy::Animated(Duration::from_millis(200))
                } else {
                    MotionPolicy::Instant
                };
                (
                    Metrics::new(state, widths.get_val()),
                    transition,
                    Ease::Linear,
                )
            },
        );
        let metrics = motion::bind_target(ctx, self.id(), bindings, target.as_state());
        let current = metrics.clone();
        self.root
            .width(&bindings.cell([current.dependency()], move || {
                Dimension::length(current.get_val().gap)
            }));
        let current = state.clone();
        let inline = bindings.cell([current.dependency()], move || {
            current.get_val().branch == Branch::Inline
        });
        let show_gap = state.clone();
        self.gap
            .visible(&bindings.cell([show_gap.dependency()], move || {
                show_gap.get_val().branch == Branch::Desktop
            }));
        self.body
            .flex_grow(&bindings.cell([inline.as_state().dependency()], {
                let inline = inline.clone();
                move || if inline.get_val() { 1.0 } else { 0.0 }
            }));
        let part = self.part.as_ref().unwrap();
        part.bindings().clear();
        let current = state.clone();
        let scope = bindings.cell([current.dependency()], move || {
            Scope::Panel(current.get_val())
        });
        part.scope(scope.as_state());
        let current = state.clone();
        let tags = bindings.value([current.dependency()], move || {
            let state = current.get_val();
            let a = attributes("sidebar");
            if state.branch != Branch::Desktop {
                return a;
            }
            a.with("state", if state.open { "expanded" } else { "collapsed" })
                .with(
                    "collapsible",
                    if state.open {
                        ""
                    } else {
                        state.collapsible.name()
                    },
                )
                .with("variant", state.variant.name())
                .with("side", state.side.name())
        });
        part.attributes(ctx, tags.as_state())?;
        sidebar_text(ctx, self.id(), bindings, theme)?;
        self.setup = Some(Setup {
            layout: Rc::new(PanelLayout {
                owner,
                context: context.clone(),
                state,
                metrics,
                viewport: model.viewport.clone(),
            }),
            theme: theme.clone(),
            factory: Rc::new(factory),
        });
        self.mounted = None;
        Ok(())
    }
}

fn tag(
    ctx: &mut BuildContext,
    root: &impl Widget,
    slot: &'static str,
    sidebar: bool,
) -> gfx_ui::errors::Result<()> {
    let mut value = attributes(slot);
    if sidebar {
        value = value.with("sidebar", "sidebar");
    }
    let provider = data::Provider::new(ctx, root)?;
    provider.bind(ctx, &gfx_ui::var::State::new(value))?;
    // Data providers have an owner lease, and keep their live handle with their widget.
    ctx.on_unmount(root.id(), move |_| {
        drop(provider);
        Ok(())
    })?;
    Ok(())
}

fn sidebar_text(
    ctx: &mut BuildContext,
    id: gfx_ui::ids::ElementId,
    bindings: &Bindings,
    theme: &Theme,
) -> gfx_ui::errors::Result<()> {
    let t = theme.tokens.clone();
    ctx.provide_default_text_style(
        id,
        bindings.value([t.dependency()], move || TextStyle {
            family: Some(FONT_FAMILY),
            color: Some(Brush::Solid(t.get_val().sidebar_foreground)),
            ..Default::default()
        }),
    )?;
    Ok(())
}

#[component(hierarchy:root {content},initialize:initialize)]
struct Inline<W: Widget + StyleExt + 'static> {
    #[child]
    root: Rect,
    #[child]
    content: W,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: Widget + StyleExt + 'static> Inline<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        panel: &SidebarPanelContext,
    ) -> gfx_ui::errors::Result<()> {
        panel.validate(ctx)?;

        let tokens = theme.tokens.clone();
        self.root
            .width(pct(100.0))
            .flex_grow(1.0)
            .height(pct(100.0))
            .min_height(px(0.0))
            .flex_direction(flex_column())
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().sidebar)
            }));
        self.content
            .flex_grow(1.0)
            .min_height(px(0.0))
            .flex_direction(flex_column());
        Ok(())
    }
}

#[component(hierarchy:root {container {surface {content}}},initialize:initialize)]
struct Desktop<W: Widget + StyleExt + 'static> {
    #[child]
    root: Empty,
    #[child]
    container: Rect,
    #[child]
    surface: Rect,
    #[child]
    content: W,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: Widget + StyleExt + 'static> Desktop<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        tag(ctx, self.surface.as_ref(), "sidebar-inner", true)?;
        // The viewport carrier exists for layout and z-order only. The fixed panel itself is
        // the ordinary pointer target, so controls outside it remain reachable.
        self.root.set_pointer_events(PointerEvents::None);
        self.container.set_pointer_events(PointerEvents::Auto);
        Ok(())
    }
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        layout: &PanelLayout,
    ) -> gfx_ui::errors::Result<()> {
        let b = &self.bindings;
        let state = layout.state.clone();
        let tokens = theme.tokens.clone();
        let m = layout.metrics.clone();
        self.container
            .position(absolute())
            .inset_top(px(0.0))
            .height(pct(100.0))
            .flex_direction(flex_column())
            .width(&b.cell([m.dependency()], move || {
                Dimension::length(m.get_val().width)
            }));
        for side in [SidebarSide::Left, SidebarSide::Right] {
            let (s, m) = (state.clone(), layout.metrics.clone());
            let inset = b.cell([s.dependency(), m.dependency()], move || {
                if s.get_val().side == side {
                    LengthPercentageAuto::length(-m.get_val().offset)
                } else {
                    LengthPercentageAuto::auto()
                }
            });
            match side {
                SidebarSide::Left => self.container.inset_left(&inset),
                SidebarSide::Right => self.container.inset_right(&inset),
            };
        }
        let s = state.clone();
        self.container.pad(&b.cell([s.dependency()], move || {
            LengthPercentage::length(if s.get_val().variant == SidebarVariant::Sidebar {
                0.0
            } else {
                8.0
            })
        }));
        let s = state.clone();
        let border = b.cell([s.dependency()], move || {
            let s = s.get_val();
            if s.variant != SidebarVariant::Sidebar {
                BorderWidths::all(0.0)
            } else if s.side == SidebarSide::Left {
                BorderWidths::right(1.0)
            } else {
                BorderWidths::left(1.0)
            }
        });
        let s = state.clone();
        self.container
            .border_left(&b.cell([s.dependency()], move || {
                let s = s.get_val();
                LengthPercentage::length(f32::from(
                    s.variant == SidebarVariant::Sidebar && s.side == SidebarSide::Right,
                ))
            }));
        let s = state.clone();
        self.container
            .border_right(&b.cell([s.dependency()], move || {
                let s = s.get_val();
                LengthPercentage::length(f32::from(
                    s.variant == SidebarVariant::Sidebar && s.side == SidebarSide::Left,
                ))
            }));
        let t = tokens.clone();
        self.container
            .border_widths(&border)
            .border_color(b.value([t.dependency()], move || Brush::Solid(t.get_val().border)));
        let data = data::Provider::new(ctx, self.container.as_ref())?;
        let s = state.clone();
        data.bind(
            ctx,
            b.value([s.dependency()], move || {
                attributes("sidebar-container").with("side", s.get_val().side.name())
            })
            .as_state(),
        )?;
        ctx.on_unmount(self.container.id(), move |_| {
            drop(data);
            Ok(())
        })?;
        let t = tokens.clone();
        self.surface
            .width(pct(100.0))
            .min_height(px(0.0))
            .flex_grow(1.0)
            .flex_direction(flex_column())
            .color(b.value([t.dependency()], move || Brush::Solid(t.get_val().sidebar)));
        self.content
            .flex_grow(1.0)
            .min_height(px(0.0))
            .flex_direction(flex_column());
        let s = state.clone();
        let t = tokens.clone();
        self.surface
            .border_radius(&b.cell([s.dependency(), t.dependency()], move || {
                BorderRadius::all(if s.get_val().variant == SidebarVariant::Floating {
                    t.get_val().radius
                } else {
                    0.0
                })
            }));
        let s = state.clone();
        self.surface.ring(
            &b.cell([s.dependency()], move || {
                f32::from(s.get_val().variant == SidebarVariant::Floating)
            }),
            b.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().sidebar_border)
            }),
        );
        self.surface.shadows(b.value([state.dependency()], move || {
            if state.get_val().variant == SidebarVariant::Floating {
                small_shadow()
            } else {
                Vec::new()
            }
        }));
        Ok(())
    }
}

pub(super) fn small_shadow() -> Vec<RectShadowLayer> {
    vec![
        RectShadowLayer::new(
            RectShadow::new(0.0, 1.0, 2.0).outer(),
            Color::rgba(0, 0, 0, 0.1),
        ),
        RectShadowLayer::new(
            RectShadow::new(0.0, 1.0, 1.0).outer(),
            Color::rgba(0, 0, 0, 0.1),
        ),
    ]
}

#[component(hierarchy:root {heading {title description} content},initialize:initialize)]
struct MobileBody<W: Widget + StyleExt + 'static> {
    #[child]
    root: Rect,
    #[child]
    #[opacity]
    heading: Rect,
    #[child]
    title: SheetTitle,
    #[child]
    description: DialogDescription,
    #[child]
    content: W,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: Widget + StyleExt + 'static> MobileBody<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.heading
            .position(absolute())
            .inset_top(px(0.0))
            .inset_left(px(0.0))
            .width(px(1.0))
            .height(px(1.0))
            .opacity(0.0)
            .overflow_x(Overflow::Clip)
            .overflow_y(Overflow::Clip)
            .clip_children(true);
        Ok(())
    }
}

#[component(hierarchy:root,initialize:initialize)]
struct MobileSheet {
    #[child]
    root: Sheet,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl MobileSheet {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }

    fn configure<W: Widget + StyleExt + WidgetTraceNode + 'static>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        panel: SidebarPanelContext,
        factory: Factory<W>,
    ) -> gfx_ui::errors::Result<()> {
        let layout = panel.validate(ctx)?;
        let model = layout.context.validate(ctx)?;
        let state = SheetState::controlled(model.mobile_open.clone());
        let current = layout.state.clone();
        let side = self.bindings.cell([current.dependency()], move || {
            match current.get_val().side {
                SidebarSide::Left => SheetSide::Left,
                SidebarSide::Right => SheetSide::Right,
            }
        });
        let viewport = layout.viewport.clone();
        let panel_state = layout.state.clone();
        let theme = theme.clone();
        let skin = theme.clone();
        let provider = layout.context.clone();
        self.root.configure_content::<MobileBody<W>, _>(
            ctx,
            &theme,
            &state,
            SheetProps {
                side_source: Some(side.as_state()),
                show_close_button: false,
                ..Default::default()
            },
            SheetEvents::new(move |open, _| provider.set_open_mobile(open)),
            move |content, ctx, dialog| {
                content.root.configure_viewport(Some(&viewport));
                let surface = &mut *content.root.content;
                let body = &mut surface.body;
                let b = &body.bindings;
                let t = skin.tokens.clone();
                // The installed directional Sheet utilities outrank the Sidebar width class.
                // Use the rendered rule even though the component declares a nominal 18rem.
                let v = viewport.clone();
                let width = b.cell([v.dependency()], move || {
                    let width = v.get_val().0;
                    Dimension::length(if width < 640.0 { width * 0.75 } else { 384.0 })
                });
                let s = panel_state.clone();
                let left_border = b.cell([s.dependency()], move || {
                    LengthPercentage::length(f32::from(s.get_val().side == SidebarSide::Right))
                });
                let s = panel_state.clone();
                let right_border = b.cell([s.dependency()], move || {
                    LengthPercentage::length(f32::from(s.get_val().side == SidebarSide::Left))
                });
                surface
                    .popup
                    .width(&width)
                    .max_width(auto())
                    .border_left(&left_border)
                    .border_right(&right_border)
                    .semantic_modal(true)
                    .accessible_name("Sidebar")
                    .color(b.value([t.dependency()], move || Brush::Solid(t.get_val().sidebar)));
                let popup = surface.popup.as_ref();
                sidebar_text(ctx, popup.id(), b, &skin)?;
                let data = data::Provider::new(ctx, popup)?;
                data.bind(
                    ctx,
                    &gfx_ui::var::State::new(
                        attributes("sidebar")
                            .with("sidebar", "sidebar")
                            .with("mobile", "true"),
                    ),
                )?;
                ctx.on_unmount(popup.id(), move |_| {
                    drop(data);
                    Ok(())
                })?;
                body.root.height(pct(100.0)).flex_grow(1.0).gap(px(0.0));
                body.content
                    .width(pct(100.0))
                    .flex_grow(1.0)
                    .min_height(px(0.0))
                    .flex_direction(flex_column());
                body.title.configure_in(ctx, &skin, "Sidebar", dialog)?;
                body.description.configure_in(
                    ctx,
                    &skin,
                    "Displays the mobile sidebar.",
                    dialog,
                )?;
                factory(&mut body.content, ctx, &panel)
            },
        )
    }
}
