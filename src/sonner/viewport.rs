//! Window-level placement, hit testing, and focus for the Sonner stack.
use super::{
    Position, SonnerEntry, SonnerManager, ToasterProps, model::Model, row::SonnerRow, toast,
};
use crate::{bindings::Bindings, dialog::WindowPortal, native_alias::native_alias, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildId, DynChildren, DynMutationOutcome, DynMutationTicket, Rect},
    hit_test::result::BoxHitTestResult,
    ids::ElementId,
    input::{ElementState, Key, NamedKey, PhysicalKey},
    interaction::{PointerButtonChange, PointerEvents, WindowKeyEvent, spatial_index::ClipRegion},
    layout::StyleExt,
    macros::{WidgetTrace, component},
    prelude::*,
    scene::scene_ctx::SceneCtx,
    semantics::SemanticRole,
    var::State,
};
use std::{cell::Cell, collections::HashMap, rc::Rc};

#[component(hierarchy:root {content portal},initialize:initialize)]
pub struct Toaster<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: Rect,
    #[child]
    pub content: W,
    #[child]
    portal: WindowPortal<SonnerViewport>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: Widget + StyleExt + 'static> Toaster<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        manager: Option<&SonnerManager>,
        props: ToasterProps,
    ) -> gfx_ui::errors::Result<()> {
        let viewport = &mut self.portal.content;
        viewport.model.owner.validate(ctx)?;
        let label = props.hotkey.as_ref().map_or_else(
            || props.container_label.clone(),
            |key| format!("{} {}", props.container_label, key.label),
        );
        viewport
            .model
            .configure(props, manager.cloned().unwrap_or_else(toast))?;
        viewport.inner.accessible_name(label);
        self.bindings.clear();
        let tokens = viewport.theme.tokens.clone();
        self.bindings
            .watch(&theme.tokens, move |value| tokens.set_if_changed(value));
        let style = viewport.theme.style.clone();
        self.bindings
            .watch(&theme.style, move |value| style.set_if_changed(value));
        let motion = viewport.theme.motion.clone();
        self.bindings
            .watch(&theme.motion, move |value| motion.set_if_changed(value));
        Ok(())
    }

    /// Mounted, non-closing notifications assigned to this toaster, newest first.
    pub fn entries(&self) -> State<Vec<SonnerEntry>> {
        self.portal.content.model.entries.clone()
    }

    /// Host hook for document visibility equivalents such as a minimized workspace.
    pub fn set_suspended(&self, suspended: bool) {
        self.portal.content.model.set_suspended(suspended);
    }
}

struct Mounted {
    revision: u64,
    rows: HashMap<u64, DynChildId>,
}
struct Pending {
    value: Mounted,
    ticket: DynMutationTicket,
}

#[derive(Clone, Copy)]
enum FocusIntent {
    Enter,
    First,
    Leave,
    Collapse(ElementId),
}

#[derive(Default)]
struct StackFocus {
    origin: Option<ElementId>,
    inside: Option<ElementId>,
    detached: bool,
    restore: bool,
}

impl StackFocus {
    fn observe(
        &mut self,
        focused: Option<ElementId>,
        internal: bool,
        visible: bool,
        retired: impl FnOnce(ElementId) -> bool,
    ) {
        let previous = self.inside.take();
        if internal {
            self.inside = focused;
            self.detached = false;
        } else if let Some(owner) = previous {
            // Removing a focused toast doesn't dispatch a normal list blur in Sonner.
            // Keep the first entry's origin (even None) through the gap between rows.
            self.detached = visible && focused.is_none() && retired(owner);
        }
        if !visible {
            self.detached = false;
            self.restore |= internal || previous.is_some() && focused.is_none();
        }
        if !internal && !self.detached && !self.restore {
            self.origin = focused;
        }
    }
}

#[derive(WidgetTrace)]
struct SonnerViewport {
    #[widget_trace]
    inner: Box<DynChildren>,
    model: Rc<Model>,
    theme: Theme,
    layers: State<Vec<DynChildId>>,
    mounted: Option<Mounted>,
    pending: Option<Pending>,
    intent: Rc<Cell<Option<FocusIntent>>>,
    focus: StackFocus,
}

fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<SonnerViewport>> {
    let mut inner = DynChildren::build(ctx)?;
    inner
        .position(absolute())
        .inset_left(px(0.0))
        .inset_top(px(0.0))
        .width(pct(100.0))
        .height(pct(100.0))
        .semantic_role(SemanticRole::Region)
        .accessible_name("Notifications altKey+T")
        .automation_id("sonner-viewport");
    inner.set_pointer_events(PointerEvents::None);
    // The notification portal is a global branch, not modal background content.
    let interaction = inner.interaction_handle();
    interaction.set_modal_branch(true);
    interaction.set_focus_target(true);
    interaction.set_tab_stop(false);
    interaction.set_tab_capture(true);
    let layers = State::new(Vec::new());
    inner.foreground_children(&layers);
    let model = Model::new(ctx, inner.as_ref())?;
    let viewport = Box::new(SonnerViewport {
        inner,
        model,
        theme: Theme::default(),
        layers,
        mounted: None,
        pending: None,
        intent: Rc::new(Cell::new(None)),
        focus: StackFocus::default(),
    });
    viewport.install_input(ctx)?;
    Ok(viewport)
}

fn before(
    this: &mut SonnerViewport,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    let model = &this.model;
    model.size(ctx.viewport_size().unwrap_or((960.0, 720.0)));
    let focused = ctx.focused_element();
    let viewport = this.id();
    let internal = focused.is_some_and(|id| within(ctx, id, viewport));
    if let Some(FocusIntent::Collapse(target)) = this.intent.get() {
        this.intent.set(None);
        if internal && focused == Some(target) {
            model.set_expanded(false);
        }
    }
    let any = model.has_visible();
    this.focus.observe(focused, internal, any, |previous| {
        ctx.tree.node(previous).is_err()
            || model.rows().iter().any(|row| {
                !row.accepts_input() && row.owner.get().is_some_and(|id| within(ctx, previous, id))
            })
    });
    this.inner.interaction_handle().set_enabled(any);
    this.reconcile()?;
    this.inner.before_compute_layout(ctx, visible)
}

fn within(ctx: &BuildContext, element: ElementId, ancestor: ElementId) -> bool {
    element == ancestor
        || ctx
            .tree
            .node(element)
            .is_ok_and(|node| node.ancestors().any(|node| node.id() == ancestor))
}

fn after(this: &mut SonnerViewport, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    let intent = this.intent.take();
    let target = match intent {
        Some(FocusIntent::Enter) if this.model.has_visible() => Some(this.id()),
        Some(FocusIntent::First) => this
            .model
            .rows()
            .iter()
            .find(|row| row.accepts_input())
            .and_then(|row| row.owner.get()),
        Some(FocusIntent::Leave) => this.focus.origin,
        _ if std::mem::take(&mut this.focus.restore) => this.focus.origin,
        _ => return Ok(false),
    };
    if let Some(target) = target {
        ctx.request_focus(target, true);
    } else if this.focus.inside.is_some() {
        ctx.request_clear_focus();
    }
    Ok(false)
}

fn hit(
    this: &SonnerViewport,
    out: &mut BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    this.inner.hit_test(out, point, clip)
}
native_alias!([] SonnerViewport => DynChildren, build:build, before:before, hit:hit, after:after);

impl SonnerViewport {
    fn install_input(&self, ctx: &mut BuildContext) -> anyhow::Result<()> {
        let owner = self.id();
        let store = Rc::downgrade(&self.model);
        let pointer = ctx.pointer_observer(owner, move |event| {
            if let Some(model) = store.upgrade() {
                model.reconcile_pointer(event);
            }
            Ok(())
        })?;
        pointer.set_enabled(true);
        let store = Rc::downgrade(&self.model);
        let buttons = ctx.pointer_button_observer(owner, move |event| {
            if let Some(model) = store.upgrade() {
                match event.change {
                    PointerButtonChange::Pressed { first: true, .. }
                        if event.pointer.is_within(owner) =>
                    {
                        model.set_interacting(true)
                    }
                    PointerButtonChange::Released { last: true, .. }
                    | PointerButtonChange::Cancelled { .. }
                        if model.interacting() =>
                    {
                        model.set_interacting(false);
                        if !event.pointer.is_within(owner)
                            && !model.hover_gap(event.pointer.position)
                        {
                            model.set_expanded(false);
                        }
                    }
                    _ => {}
                }
            }
            Ok(())
        })?;
        buttons.set_enabled(true);
        let store = Rc::downgrade(&self.model);
        let intent = self.intent.clone();
        let redraw = self.inner.get_base().get_redraw_signal();
        let keyboard = ctx.keyboard_observer(owner, move |event| {
            let Some(model) = store.upgrade() else {
                return Ok(());
            };
            if let WindowKeyEvent::Input {
                input,
                modifiers,
                target,
            } = event
                && input.state == ElementState::Pressed
                && !input.repeat
            {
                let props = model.props.get_ref();
                if props.hotkey.as_ref().is_some_and(|hotkey| {
                    input.physical_key == PhysicalKey::Code(hotkey.key)
                        && modifiers.contains(hotkey.modifiers)
                }) && model.has_visible()
                {
                    model.set_expanded(true);
                    intent.set(Some(FocusIntent::Enter));
                } else {
                    match input.logical_key {
                        Key::Named(NamedKey::Escape)
                            if let Some(target) = target
                                && model.has_visible() =>
                        {
                            intent.set(Some(FocusIntent::Collapse(target)))
                        }
                        Key::Named(NamedKey::Tab) if target == Some(owner) => {
                            intent.set(Some(if modifiers.shift_key() {
                                FocusIntent::Leave
                            } else {
                                FocusIntent::First
                            }));
                        }
                        _ => return Ok(()),
                    }
                }
                redraw.set(true);
            }
            Ok(())
        })?;
        keyboard.set_enabled(true);
        Ok(())
    }

    fn reconcile(&mut self) -> anyhow::Result<()> {
        if let Some(pending) = self.pending.take() {
            match pending.ticket.outcome() {
                DynMutationOutcome::Pending => {
                    self.pending = Some(pending);
                    return Ok(());
                }
                DynMutationOutcome::Committed { .. } => self.mounted = Some(pending.value),
                _ => {}
            }
        }
        let revision = self.model.revision.get_val();
        if self
            .mounted
            .as_ref()
            .is_some_and(|mounted| mounted.revision == revision)
        {
            return Ok(());
        }
        let rows = self.model.rows();
        let mut old = self
            .mounted
            .as_ref()
            .map_or_else(HashMap::new, |mounted| mounted.rows.clone());
        let handle = self.inner.handle();
        let mut batch = handle.batch();
        let mut changed = false;
        let stale: Vec<_> = old
            .keys()
            .copied()
            .filter(|key| !rows.iter().any(|row| row.key == *key))
            .collect();
        for key in stale {
            batch.remove(old.remove(&key).unwrap())?;
            changed = true;
        }
        let mut next = HashMap::new();
        let default_position = self.model.props.get_ref().position;
        let mut positions = vec![default_position];
        let mut groups: [Vec<DynChildId>; Position::COUNT] = std::array::from_fn(|_| Vec::new());
        for (index, record) in rows.iter().enumerate() {
            let child = if let Some(child) = old.remove(&record.key) {
                child
            } else {
                let model = self.model.clone();
                let theme = self.theme.clone();
                let record = record.clone();
                changed = true;
                batch.insert_with::<SonnerRow, _>(index, move |row, ctx| {
                    row.configure(ctx, &theme, &model, &record)
                })?
            };
            next.insert(record.key, child);
            let position = record.stack.get_val().position;
            if !positions.contains(&position) {
                positions.push(position);
            }
            groups[position as usize].push(child);
        }
        self.layers.set_if_changed(
            positions
                .into_iter()
                .flat_map(|position| groups[position as usize].iter().rev().copied())
                .collect(),
        );
        let value = Mounted {
            revision,
            rows: next,
        };
        if changed {
            self.pending = Some(Pending {
                value,
                ticket: handle.submit(batch)?,
            });
        } else {
            self.mounted = Some(value);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retiring_a_focused_row_preserves_the_initial_origin_until_the_stack_empties() {
        let other = Some(ElementId::new(1));
        let close = Some(ElementId::new(2));
        for origin in [None, Some(ElementId::new(3))] {
            let mut focus = StackFocus::default();
            focus.observe(origin, false, true, |_| false);
            focus.observe(close, true, true, |_| false);
            focus.observe(None, false, true, |previous| Some(previous) == close);
            focus.observe(other, false, true, |_| false);
            focus.observe(Some(ElementId::new(4)), true, true, |_| false);
            focus.observe(None, false, false, |_| false);
            assert!(std::mem::take(&mut focus.restore));
            assert_eq!(focus.origin, origin);
            focus.observe(other, false, false, |_| false);
            assert_eq!(focus.origin, other);
        }
    }

    #[test]
    fn normal_blur_ends_the_visit_and_external_focus_survives_dismissal() {
        let mut focus = StackFocus::default();
        let other = Some(ElementId::new(1));
        focus.observe(Some(ElementId::new(2)), true, true, |_| false);
        focus.observe(None, false, true, |_| false);
        focus.observe(other, false, true, |_| false);
        assert_eq!(focus.origin, other);
        focus.observe(Some(ElementId::new(3)), true, true, |_| false);
        focus.observe(None, false, true, |_| true);
        focus.observe(other, false, false, |_| false);
        assert!(!focus.restore);
    }
}
