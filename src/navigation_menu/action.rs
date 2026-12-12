//! Native trigger and link with the installed recipes.
mod skin;
use super::{
    AnchorRect, NavigationMenuContentContext, NavigationMenuContext, NavigationMenuItemContext,
    content::PanelStyle, model::MemberKind,
};
use crate::{
    bindings::Bindings,
    data,
    direction::{Direction, DirectionReading, use_direction},
    native_alias::native_alias,
    scoped,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{Rect, Svg, SvgDocument, Text},
    input::{CursorIcon, ElementState, Key, NamedKey},
    interaction::{ActivationKeys, component_event::Activated},
    layout::StyleExt,
    lib::peniko::kurbo::Affine,
    macros::{WidgetTrace, component},
    prelude::*,
    scene::{event_ctx::EventCtx, scene_ctx::SceneCtx},
    semantics::SemanticRole,
    var::{State, StateCell},
};
pub use skin::{NavigationMenuTriggerStyle, navigation_menu_trigger_style};
use std::rc::Rc;

const CHEVRON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#;

#[derive(Clone, Copy)]
pub struct NavigationMenuTriggerProps<'a> {
    pub accessible_name: &'a str,
    pub disabled: Option<&'a StateCell<bool>>,
    pub style: NavigationMenuTriggerStyle,
}

impl<'a> NavigationMenuTriggerProps<'a> {
    pub fn new(accessible_name: &'a str) -> Self {
        Self {
            accessible_name,
            disabled: None,
            style: navigation_menu_trigger_style(),
        }
    }
}

#[doc(hidden)]
#[component(hierarchy:root {body icon}, initialize:initialize)]
pub struct TriggerView<W: Widget + StyleExt + 'static> {
    #[child]
    #[opacity]
    pub root: Rect,
    #[child]
    pub body: W,
    #[child]
    #[view_transform]
    icon: Svg,
    #[default(None)]
    source_element: Option<data::Provider>,
}

impl<W: Widget + StyleExt + 'static> TriggerView<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let source = data::Provider::button(ctx, self.root.as_ref())?;
        source.bind(
            ctx,
            &State::new(data::Attributes::default().with("slot", "navigation-menu-trigger")),
        )?;
        self.source_element = Some(source);
        self.root
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center())
            .semantic_role(SemanticRole::Button);
        self.icon
            .width(px(12.0))
            .height(px(12.0))
            .margin_left(px(4.0))
            .flex_shrink(0.0);
        self.icon.semantics_handle().set_excluded(true);
        Ok(())
    }
}

#[derive(WidgetTrace)]
pub struct NavigationMenuTrigger<W: Widget + StyleExt + 'static = Text> {
    #[widget_trace]
    pub inner: Box<TriggerView<W>>,
    bindings: Bindings,
    skin: skin::ActionSkin,
    geometry: Option<GeometryCallback>,
    direction: DirectionReading,
}
type GeometryCallback = Rc<dyn Fn(Option<AnchorRect>)>;

impl<W: Widget + StyleExt + 'static> NavigationMenuTrigger<W> {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let inner = TriggerView::build(ctx)?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        let direction = use_direction(ctx, inner.root.as_ref())?;
        Ok(Box::new(Self {
            inner,
            bindings,
            skin: skin::ActionSkin::default(),
            geometry: None,
            direction,
        }))
    }

    pub fn configure<T: Clone + PartialEq + 'static>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        item: &NavigationMenuItemContext<T>,
        props: NavigationMenuTriggerProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        props.style.validate()?;
        let model = item.menu.validate(ctx)?;
        let doc = SvgDocument::parse(CHEVRON, theme.tokens.get_val().foreground)?;
        let id = self.id();
        self.inner.root.drop_events(ctx)?;
        self.bindings.clear();
        let authored_name = !props.accessible_name.trim().is_empty();
        crate::label::LabelLink::use_native_reference(
            ctx,
            self.inner.root.as_mut(),
            true,
            authored_name,
        )?;
        let semantics = self.inner.root.semantics_handle();
        semantics.set_name_from_descendant_text(true);
        if authored_name {
            semantics.set_name(props.accessible_name);
        } else {
            semantics.clear_name();
        }
        let disabled = props.disabled.cloned().unwrap_or_default();
        model.register_member(
            ctx,
            id,
            MemberKind::Trigger(item.value.clone()),
            disabled.clone(),
            &self.bindings,
        )?;
        let menu = item.menu.clone();
        self.geometry = Some(Rc::new(move |bounds| {
            if let Ok(model) = menu.model() {
                model.measure_trigger(id, bounds);
            }
        }));

        let b = &self.bindings;
        let active = model.active_trigger.clone();
        let expanded = b.cell([active.dependency()], move || active.get_val() == Some(id));
        self.inner
            .source_element
            .as_ref()
            .unwrap()
            .bind_source_expanded(Some(expanded.as_state()));
        let sem = self.inner.root.semantics_handle();
        let popup = model.popup_id();
        b.watch(expanded.as_state(), move |open| {
            sem.set_expanded(open);
            if open {
                sem.set_controls([popup]);
            } else {
                sem.clear_controls();
            }
        });
        let (sem, interaction) = (
            self.inner.root.semantics_handle(),
            self.inner.root.interaction_handle(),
        );
        let root = self.inner.root.as_mut();
        skin::ActionStyle {
            active: expanded.as_state().clone(),
            content: StateCell::default(),
            trigger: Some(props.style),
        }
        .bind(
            &self.skin,
            ctx,
            root,
            b,
            theme,
            ActivationKeys::EnterAndSpace,
        );
        b.watch(&disabled, move |disabled| {
            sem.set_disabled(disabled);
            interaction.set_activation_target(!disabled);
        });
        root.interaction_handle().set_focus_target(true);
        root.interaction_handle().set_tab_stop(true);
        bind_navigation_events(ctx, root, &item.menu, id, Some(self.direction.source()));
        let menu = item.menu.clone();
        root.on_hovered(ctx, move |event| {
            if let Ok(model) = menu.model() {
                model.hover_enter(id, event.pointer())?;
            }
            Ok(())
        });
        let menu = item.menu.clone();
        root.on_hovered_out(ctx, move |event| {
            if let Ok(model) = menu.model() {
                model.hover_leave(id, event.pointer())?;
            }
            Ok(())
        });
        let menu = item.menu.clone();
        root.on_activated(ctx, move |event| {
            if let Ok(model) = menu.model() {
                model.activate_trigger(id, event)?;
            }
            Ok(())
        });

        let angle = expanded.as_state().clone();
        let desired = b.cell([angle.dependency()], move || {
            if angle.get_val() { 1.0 } else { 0.0 }
        });
        let policy = theme.motion.clone();
        let timing = b.cell([policy.dependency()], move || {
            skin::animated(policy.get_val(), 300)
        });
        let angle = crate::motion::bind(ctx, id, b, desired.as_state(), timing.as_state());
        let tokens = theme.tokens.clone();
        self.inner
            .icon
            .document(doc)
            .current_color(&b.cell([tokens.dependency()], move || tokens.get_val().foreground))
            .translate(&b.cell([angle.dependency()], move || {
                Affine::translate((0.0, 1.0))
                    * Affine::rotate_about(
                        f64::from(angle.get_val()) * std::f64::consts::PI,
                        (6.0, 6.0),
                    )
            }));
        Ok(())
    }

    pub fn body_mut(&mut self) -> &mut Box<W> {
        &mut self.inner.body
    }

    fn before(&mut self, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
        self.direction.prepare(ctx)?;
        let visible = self.inner.before_compute_layout(ctx, visible)?;
        if !visible && let Some(read) = &self.geometry {
            read(None);
        }
        Ok(visible)
    }

    fn projected(&mut self, _: &SceneCtx) -> gfx_ui::errors::Result<()> {
        if let Some(read) = &self.geometry {
            let b = self.inner.root.get_base().world_bounds();
            read(Some(AnchorRect {
                x: b.x0,
                y: b.y0,
                width: b.width(),
                height: b.height(),
            }));
        }
        Ok(())
    }

    fn hit(
        &self,
        hits: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.hit_test(hits, point, clip)
    }
}
native_alias!([<W:Widget+StyleExt+'static>] NavigationMenuTrigger<W> => TriggerView<W>,
    build:Self::construct,before:Self::before,hit:Self::hit,projected:Self::projected);

impl NavigationMenuTrigger {
    pub fn label(&mut self, theme: &Theme, label: &str) {
        skin::label(
            self.inner.body.as_mut(),
            &self.bindings,
            theme,
            label,
            true,
            StateCell::default(),
        );
    }
}

pub enum NavigationMenuLinkScope<'a, T: Clone + PartialEq + 'static = usize> {
    List(&'a NavigationMenuContext<T>),
    Content(&'a NavigationMenuContentContext<T>),
}

#[derive(Clone, Copy)]
pub struct NavigationMenuLinkProps<'a> {
    pub accessible_name: &'a str,
    pub href: &'a str,
    pub active: Option<&'a StateCell<bool>>,
    pub close_on_click: bool,
    pub style: Option<NavigationMenuTriggerStyle>,
}
impl<'a> NavigationMenuLinkProps<'a> {
    pub fn new(accessible_name: &'a str, href: &'a str) -> Self {
        Self {
            accessible_name,
            href,
            active: None,
            close_on_click: false,
            style: None,
        }
    }
}

pub type NavigationMenuLinkHandler =
    Rc<dyn Fn(&str, &mut EventCtx<Activated>) -> anyhow::Result<()>>;
#[derive(Clone, Default)]
pub struct NavigationMenuLinkEvents {
    pub on_activate: Option<NavigationMenuLinkHandler>,
}
impl NavigationMenuLinkEvents {
    pub fn new(
        on_activate: impl Fn(&str, &mut EventCtx<Activated>) -> anyhow::Result<()> + 'static,
    ) -> Self {
        Self {
            on_activate: Some(Rc::new(on_activate)),
        }
    }
}

#[component(hierarchy:root {body}, initialize:initialize, prepare:prepare)]
pub struct NavigationMenuLink<W: Widget + StyleExt + 'static = Text> {
    #[child]
    #[opacity]
    pub root: Rect,
    #[child]
    body: W,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(skin::ActionSkin::default())]
    skin: skin::ActionSkin,
    #[default(StateCell::default())]
    content: StateCell<bool>,
    #[default(None)]
    panel_style: Option<scoped::Reading<PanelStyle>>,
    #[default(false)]
    trigger_style: bool,
    #[default(None)]
    source_element: Option<data::Provider>,
}

impl<W: Widget + StyleExt + 'static> NavigationMenuLink<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        let source = data::Provider::link(ctx, self.root.as_ref())?;
        source.bind(
            ctx,
            &State::new(data::Attributes::default().with("slot", "navigation-menu-link")),
        )?;
        self.source_element = Some(source);
        self.panel_style = Some(scoped::Reading::new_source(ctx, self.root.as_ref())?);
        self.root.cursor_icon(CursorIcon::Pointer);
        self.root
            .semantic_role(SemanticRole::Link)
            .flex_direction(flex_row())
            .align_items(align_center());
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.panel_style.as_ref().unwrap().prepare(ctx)
    }

    pub fn configure<T: Clone + PartialEq + 'static>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        scope: NavigationMenuLinkScope<'_, T>,
        props: NavigationMenuLinkProps<'_>,
        events: NavigationMenuLinkEvents,
    ) -> gfx_ui::errors::Result<()> {
        if let Some(style) = props.style {
            style.validate()?;
        }
        let (menu, panel) = match scope {
            NavigationMenuLinkScope::List(menu) => (menu, None),
            NavigationMenuLinkScope::Content(content) => (&content.menu, Some(content.id)),
        };
        let model = menu.validate(ctx)?;
        let id = self.id();
        self.trigger_style = props.style.is_some();
        self.bindings.clear();
        self.root.drop_events(ctx)?;
        // Content styling follows the source ancestor even for a nested root's List links.
        let content = self.content.clone();
        self.bindings.watch(
            &self.panel_style.as_ref().unwrap().value(),
            move |in_panel| {
                content.set_if_changed(panel.is_some() || in_panel.0);
            },
        );
        let active = props.active.cloned().unwrap_or_default();
        self.root
            .accessible_name(props.accessible_name)
            .semantic_url(props.href);
        let sem = self.root.semantics_handle();
        self.bindings
            .watch(&active, move |active| sem.set_current_page(active));
        let disabled = StateCell::new(false);
        model.register_member(ctx, id, MemberKind::Link(panel), disabled, &self.bindings)?;
        skin::ActionStyle {
            active,
            content: self.content.clone(),
            trigger: props.style,
        }
        .bind(
            &self.skin,
            ctx,
            self.root.as_mut(),
            &self.bindings,
            theme,
            ActivationKeys::Enter,
        );
        self.root.interaction_handle().set_focus_target(true);
        self.root.interaction_handle().set_tab_stop(true);
        self.root.interaction_handle().set_activation_target(true);
        bind_navigation_events(ctx, self.root.as_mut(), menu, id, None);
        let menu = menu.clone();
        let href = props.href.to_owned();
        let close = props.close_on_click;
        self.root.on_activated(ctx, move |event| {
            if let Some(action) = &events.on_activate {
                action(&href, event)?;
            }
            if close && let Ok(model) = menu.model() {
                model.close_from_link(event)?;
            }
            Ok(())
        });
        Ok(())
    }

    pub fn body_mut(&mut self) -> &mut Box<W> {
        &mut self.body
    }
}

impl NavigationMenuLink {
    pub fn label(&mut self, theme: &Theme, label: &str) {
        skin::label(
            self.body.as_mut(),
            &self.bindings,
            theme,
            label,
            self.trigger_style,
            self.content.clone(),
        );
    }
}

fn bind_navigation_events<T: Clone + PartialEq + 'static>(
    ctx: &mut BuildContext,
    widget: &mut Rect,
    menu: &NavigationMenuContext<T>,
    id: gfx_ui::ids::ElementId,
    trigger_direction: Option<StateCell<Direction>>,
) {
    let nav = menu.clone();
    widget.on_keyboard_input(ctx, move |event, modifiers| {
        if event.event.state == ElementState::Pressed
            && let Key::Named(
                key @ (NamedKey::ArrowLeft
                | NamedKey::ArrowRight
                | NamedKey::ArrowUp
                | NamedKey::ArrowDown),
            ) = event.event.logical_key
            && let Ok(model) = nav.model()
        {
            let direction = trigger_direction.as_ref().map(StateCell::get_val);
            let target = model.arrow(&event.build_context()?, id, key, modifiers, direction)?;
            if let Some(target) = target {
                event.request_focus(target);
            }
        }
        Ok(())
    });
    let nav = menu.clone();
    widget.on_blurred(ctx, move |event| {
        if let Ok(model) = nav.model() {
            model.blur(event)?;
        }
        Ok(())
    });
}
