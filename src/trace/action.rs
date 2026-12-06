use super::{
    TraceIcon,
    family::{self, Hover, Kind, TracePart},
};
use crate::{
    button::ButtonEvents,
    collapsible::{CollapsibleContext, CollapsibleTrigger, CollapsibleTriggerProps},
    dialog_action::{DialogAction, DialogActionState},
    direction::{DirectionReading, use_direction},
    fieldset,
    interaction::Control,
    motion, scoped,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    input::CursorIcon,
    interaction::ActivationKeys,
    layout::StyleExt,
    lib::peniko::kurbo::Affine,
    macros::component,
    prelude::*,
    semantics::{SemanticPopup, SemanticRole},
    var::StateCell,
};
use std::f64::consts::FRAC_PI_2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TraceActionKind {
    #[default]
    Button,
    Link,
}
#[derive(Clone, Copy, Default)]
pub struct TraceActionProps<'a> {
    pub kind: TraceActionKind,
    pub accessible_name: &'a str,
    /// Semantic destination of a Link. The application callback owns navigation.
    pub href: Option<&'a str>,
    pub disabled: Option<&'a StateCell<bool>>,
}

/// A real native focus and activation owner for arbitrary TraceLine content.
/// It also serves as the rendering part of DialogTrigger and SheetTrigger.
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct TraceAction {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    part: Option<TracePart>,
    #[default(None)]
    hover: Option<scoped::Provider<Hover>>,
    #[default(None)]
    direction: Option<DirectionReading>,
    #[default(None)]
    availability: Option<fieldset::Reading>,
    #[default(Control::default())]
    control: Control,
}
impl TraceAction {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let root = self.root.as_ref();
        self.part = Some(TracePart::new(ctx, root, Kind::Action, "trace-action")?);
        self.hover = Some(scoped::Provider::new(ctx, root)?);
        self.direction = Some(use_direction(ctx, root)?);
        self.availability = Some(fieldset::Reading::new(ctx, root)?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.hover.as_ref().unwrap().prepare(ctx)?;
        self.availability.as_ref().unwrap().prepare(ctx)?;
        self.direction.as_ref().unwrap().prepare(ctx)?;
        self.part.as_ref().unwrap().prepare(ctx)
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: TraceActionProps<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        let b = &part.bindings;
        b.clear();
        let root = self.root.as_mut();
        root.drop_events(ctx)?;
        family::row(root, b, self.direction.as_ref().unwrap());
        root.cursor_icon(CursorIcon::Pointer);
        let own_disabled = props.disabled.cloned().unwrap_or_default();
        let disabled = if props.kind == TraceActionKind::Button {
            self.availability
                .as_ref()
                .unwrap()
                .bind_control_disabled(b, &own_disabled)
        } else {
            own_disabled
        };
        let (role, keys) = match props.kind {
            TraceActionKind::Button => (SemanticRole::Button, ActivationKeys::EnterAndSpace),
            TraceActionKind::Link => (SemanticRole::Link, ActivationKeys::Enter),
        };
        root.semantic_role(role)
            .accessible_name(props.accessible_name)
            .semantic_disabled(&disabled);
        root.semantics_handle().clear_expanded();
        root.semantics_handle().clear_has_popup();
        if let Some(href) = props.href.filter(|_| props.kind == TraceActionKind::Link) {
            root.semantic_url(href);
        } else {
            root.semantics_handle().clear_url();
        }
        let handle = root.interaction_handle();
        handle.set_activation_target(true);
        handle.set_focus_target(true);
        self.control
            .install_with_keys(root, ctx, b, &disabled, keys);
        let visual = self.control.state.clone();
        let focused = b.cell([visual.dependency()], move || visual.get_val().focused);
        let hover = self.hover.as_ref().unwrap().value();
        b.watch(&self.control.state, move |s| {
            hover.set_if_changed(Hover(s.hovered))
        });
        let facts = part.facts();
        let ring = b.cell([facts.dependency()], move || facts.get_val().action_ring);
        family::outline(
            root.surface_mut(),
            b,
            theme,
            focused.as_state().clone(),
            ring.as_state().clone(),
        );
        root.on_activated(ctx, move |event| {
            if let Some(activate) = &events.on_activate {
                activate(event)?;
            }
            Ok(())
        });
        Ok(())
    }
}
impl DialogAction for TraceAction {
    type Props<'a> = TraceActionProps<'a>;

    fn disabled(props: &Self::Props<'_>) -> StateCell<bool> {
        props.disabled.cloned().unwrap_or_default()
    }

    fn configure_action(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: Self::Props<'_>,
        state: DialogActionState<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.configure(
            ctx,
            theme,
            TraceActionProps {
                disabled: Some(state.disabled),
                ..props
            },
            events,
        )?;
        if let Some(expanded) = state.expanded {
            self.root.semantic_expanded(expanded);
        }
        if state.has_popup {
            self.root.semantic_has_popup(SemanticPopup::Dialog);
        }
        Ok(())
    }
}

// Lucide's ISC notice ships in assets/ISC-Lucide.txt.
const CHEVRON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#;

#[component(hierarchy:root {arrow},initialize:initialize,prepare:prepare)]
pub struct TraceCollapsibleTrigger {
    #[child]
    root: CollapsibleTrigger,
    #[child]
    pub arrow: TraceIcon,
    #[default(None)]
    part: Option<TracePart>,
    #[default(None)]
    direction: Option<DirectionReading>,
    #[default(None)]
    hover: Option<scoped::Provider<Hover>>,
}
impl TraceCollapsibleTrigger {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let part = TracePart::new(
            ctx,
            self.root.as_ref(),
            Kind::Trigger,
            "trace-collapsible-trigger",
        )?;
        self.direction = Some(use_direction(ctx, self.root.as_ref())?);
        self.hover = Some(scoped::Provider::new(ctx, self.root.as_ref())?);
        self.arrow.configure(ctx, Some(CHEVRON))?;
        self.arrow.append_after_content();
        self.part = Some(part);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.hover.as_ref().unwrap().prepare(ctx)?;
        self.direction.as_ref().unwrap().prepare(ctx)?;
        self.part.as_ref().unwrap().prepare(ctx)
    }

    pub fn content_mut(&mut self) -> &mut DynChildren {
        self.root.content_mut()
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        root: &CollapsibleContext,
        props: CollapsibleTriggerProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        let b = &part.bindings;
        self.root.configure(ctx, root, props)?;
        let focus = self.root.focus_visible_state();
        b.clear();
        let view = self.root.content_mut();
        family::row(view, b, self.direction.as_ref().unwrap());
        view.gap(px(4.0)).cursor_icon(CursorIcon::Pointer);
        let hover = self.hover.as_ref().unwrap().value();
        hover.set_if_changed(Hover(false));
        let changed = hover.clone();
        view.on_hovered(ctx, move |_| {
            changed.set_if_changed(Hover(true));
            Ok(())
        });
        let changed = hover.clone();
        view.on_hovered_out(ctx, move |_| {
            changed.set_if_changed(Hover(false));
            Ok(())
        });
        let hovered = b.cell([hover.dependency()], move || hover.get_val().0);
        let facts = part.facts();
        let error = b.cell([facts.dependency()], move || facts.get_val().trigger_error);
        family::foreground(
            ctx,
            view.id(),
            b,
            theme,
            hovered.as_state().clone(),
            error.as_state().clone(),
            false,
        )?;
        family::outline(view.surface_mut(), b, theme, focus, StateCell::new(true));
        let snapshot = root.changes()?;
        let progress = b.cell([snapshot.dependency()], move || {
            if snapshot.get_val().snapshot.open {
                1.0
            } else {
                0.0
            }
        });
        let policy = theme.motion.clone();
        let policy = b.cell([policy.dependency()], move || {
            family::timing(policy.get_val(), 150)
        });
        let angle = motion::bind(
            ctx,
            self.arrow.id(),
            b,
            progress.as_state(),
            policy.as_state(),
        );
        self.arrow
            .glyph
            .translate(&b.cell([angle.dependency()], move || {
                Affine::rotate_about(f64::from(angle.get_val()) * FRAC_PI_2, (8.0, 8.0))
            }));
        Ok(())
    }
}
