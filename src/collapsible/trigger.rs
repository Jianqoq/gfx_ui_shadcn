use super::{
    CollapsibleContext,
    attributes::{Part, StateAttributes},
};
use crate::{bindings::Bindings, native_alias::native_alias};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::{LayoutTreeScope, StyleExt},
    lib::taffy::{Dimension, Display},
    macros::{WidgetTrace, component},
    semantics::SemanticRole,
    var::StateCell,
};
use std::{cell::Cell, rc::Rc};
#[derive(Clone, Copy, Default)]
pub struct CollapsibleTriggerProps<'a> {
    pub accessible_name: Option<&'a str>,
    /// None inherits Root; Some(false) overrides a disabled Root, as in the source primitive.
    pub disabled: Option<bool>,
    pub disabled_source: Option<&'a StateCell<bool>>,
}
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
struct TriggerView {
    #[child]
    root: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    scope: Option<LayoutTreeScope>,
    #[default(StateCell::new(false))]
    disabled: StateCell<bool>,
    #[default(StateCell::new(false))]
    focus: StateCell<bool>,
    #[default(None)]
    availability: Option<crate::fieldset::Reading>,
    #[default(None)]
    attributes: Option<Rc<StateAttributes>>,
}
impl TriggerView {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability = Some(crate::fieldset::Reading::new(ctx, self.root.as_ref())?);
        self.attributes = Some(Rc::new(StateAttributes::new(
            ctx,
            self.root.as_ref(),
            Part::Trigger,
        )?));
        self.scope = Some(ctx.tree.scope().clone());
        self.bindings.attach(ctx, self.id())?;
        self.root
            .display(Display::Block)
            .width(Dimension::fit_content())
            .semantic_role(SemanticRole::Button);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability.as_ref().unwrap().prepare(ctx)
    }
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        root: &CollapsibleContext,
        props: CollapsibleTriggerProps<'_>,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.scope.as_ref() == Some(ctx.tree.scope()) && ctx.tree.has_node(self.id()),
            "CollapsibleTrigger belongs to another window or has retired"
        );
        root.validate(ctx)?;
        let reading = root.changes()?;
        self.bindings.clear();
        self.root.drop_events(ctx)?;
        let attributes = self.attributes.as_ref().unwrap().clone();
        // Base UI passes Root state to the data-attribute mapper, even when the Trigger
        // supplies its own disabled value to the native button behavior.
        self.bindings.watch(&reading, move |root| {
            attributes.publish(root.snapshot.open, root.snapshot.disabled, root.phase);
        });
        let own = props
            .disabled_source
            .cloned()
            .or_else(|| props.disabled.map(StateCell::new));
        let r = reading.clone();
        let mut deps = vec![reading.dependency()];
        if let Some(own) = &own {
            deps.push(own.dependency());
        }
        let disabled = self.bindings.cell(deps, move || {
            own.as_ref()
                .map_or(r.get_val().snapshot.disabled, StateCell::get_val)
        });
        let output = self.disabled.clone();
        self.bindings.watch(disabled.as_state(), move |value| {
            output.set_if_changed(value)
        });
        self.root
            .semantic_disabled(&self.disabled)
            .activation_keys(gfx_ui::interaction::ActivationKeys::EnterAndSpace);
        self.root.interaction_handle().set_focus_target(true);
        self.root.interaction_handle().set_activation_target(true);
        // Authored disabled is ARIA-only, but the default native button still inherits
        // HTML FieldSet disability, including its first-legend exception.
        let availability = self.availability.as_ref().unwrap();
        let inherited = availability.source();
        availability.publish_disabled(&self.bindings, &inherited);
        let handle = self.root.interaction_handle();
        self.bindings
            .watch(&inherited, move |value| handle.set_enabled(!value));
        let r = reading.clone();
        // UIA expand/collapse uses the same guarded activation as the source button.
        self.root.semantic_expandable(
            &self
                .bindings
                .cell([r.dependency()], move || r.get_val().snapshot.open),
        );
        let r = reading.clone();
        self.root
            .semantic_controls(&self.bindings.value([r.dependency()], move || {
                let r = r.get_val().snapshot;
                if r.open {
                    r.panel.into_iter().collect::<Vec<_>>()
                } else {
                    Vec::new()
                }
            }));
        let authored_name = props.accessible_name.filter(|name| !name.trim().is_empty());
        crate::label::LabelLink::use_native_reference(
            ctx,
            self.root.as_mut(),
            true,
            authored_name.is_some(),
        )?;
        let semantics = self.root.semantics_handle();
        semantics.set_name_from_descendant_text(true);
        if let Some(name) = authored_name {
            semantics.set_name(name);
        } else {
            semantics.clear_name();
        }
        let focus = self.focus.clone();
        self.root.on_focused(ctx, move |e| {
            focus.set_if_changed(e.event.focus_visible);
            Ok(())
        });
        let focus = self.focus.clone();
        self.root.on_blurred(ctx, move |_| {
            focus.set_if_changed(false);
            Ok(())
        });
        let focus = self.focus.clone();
        self.root.surface_mut().ring(
            &self.bindings.cell([focus.dependency()], move || {
                if focus.get_val() { 2.0 } else { 0.0 }
            }),
            gfx_ui::Color::rgb(16, 16, 16),
        );
        let alive = Rc::new(Cell::new(true));
        let retire = alive.clone();
        self.bindings.on_retire(move || retire.set(false));
        let root = root.clone();
        let id = self.id();
        let disabled = self.disabled.clone();
        self.root.on_activated(ctx, move |e| {
            if alive.get() && !disabled.get_val() && !inherited.get_val() {
                root.activate(id, e.event.source, || alive.get())?;
            }
            Ok(())
        });
        Ok(())
    }
}
#[derive(WidgetTrace)]
pub struct CollapsibleTrigger {
    #[widget_trace]
    inner: Box<TriggerView>,
}
impl CollapsibleTrigger {
    pub(crate) fn focus_visible_state(&self) -> StateCell<bool> {
        self.inner.focus.clone()
    }
    pub fn content_mut(&mut self) -> &mut DynChildren {
        self.inner.root.as_mut()
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        root: &CollapsibleContext,
        props: CollapsibleTriggerProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.inner.configure(ctx, root, props)?;
        Ok(())
    }
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        Ok(Box::new(Self {
            inner: TriggerView::build(ctx)?,
        }))
    }
    fn before_scope(&mut self, ctx: &mut BuildContext, v: bool) -> gfx_ui::errors::Result<bool> {
        self.inner.before_compute_layout(ctx, v)
    }
    fn hit_scope(
        &self,
        r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        p: (f32, f32),
        c: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        if self.inner.disabled.get_val() || self.inner.availability.as_ref().unwrap().is_disabled()
        {
            Ok(false)
        } else {
            self.inner.hit_test(r, p, c)
        }
    }
}
native_alias!([] CollapsibleTrigger=>TriggerView,build:Self::construct,before:Self::before_scope,hit:Self::hit_scope);
