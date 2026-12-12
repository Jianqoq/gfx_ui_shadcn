//! Viewport ownership and keyed mounting stay separate from notification deadlines.
use super::{Toast, ToastContent, ToastContext, ToastHandle, store::Store, toaster::DefaultBody};
use crate::{native_alias::native_alias, owner::Owner, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildId, DynChildren, DynChildrenHandle, DynMutationOutcome, DynMutationTicket},
    hit_test::result::BoxHitTestResult,
    ids::ElementId,
    input::{ElementState, Key, NamedKey},
    interaction::{PointerButtonChange, PointerEvents, WindowKeyEvent, spatial_index::ClipRegion},
    layout::StyleExt,
    macros::WidgetTrace,
    prelude::*,
    scene::scene_ctx::SceneCtx,
    semantics::SemanticRole,
    var::State,
};
use std::{cell::Cell, collections::HashMap, rc::Rc};

pub type ToastPortal<W = DynChildren> = crate::dialog::DialogPortal<W, super::ToastProvider>;
impl crate::dialog::PortalSlot for super::ToastProvider {
    const SLOT: Option<&'static str> = Some("toast-portal");
}

type ChildMap = HashMap<u64, DynChildId>;
struct Mounted {
    revision: u64,
    rows: ChildMap,
}
struct Pending {
    mounted: Mounted,
    receipt: DynMutationTicket,
}
#[derive(Clone, Copy)]
enum FocusIntent {
    Enter,
    First,
    Leave,
    Dismiss(ElementId),
}

#[derive(WidgetTrace)]
pub struct ToastViewport {
    #[widget_trace]
    inner: Box<DynChildren>,
    owner: Owner,
    context: Option<ToastContext>,
    theme: Option<Theme>,
    focus_intent: Rc<Cell<Option<FocusIntent>>>,
    outside_focus: Rc<Cell<Option<ElementId>>>,
    focused: Rc<Cell<bool>>,
    hover_region: Rc<Cell<Option<[f32; 4]>>>,
    layers: State<Vec<DynChildId>>,
    mounted: Option<Mounted>,
    pending: Option<Pending>,
    window_width: Option<f32>,
}
fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<ToastViewport>> {
    let mut inner = DynChildren::build(ctx)?;
    let owner = Owner::new(ctx, inner.as_ref(), "ToastViewport")?;
    inner
        .position(absolute())
        .inset_right(px(16.0))
        .inset_bottom(px(16.0))
        .width(px(384.0))
        .height(px(0.0))
        .semantic_role(SemanticRole::Region)
        .accessible_name("Notifications");
    inner.set_pointer_events(PointerEvents::None);
    inner.interaction_handle().set_focus_target(true);
    inner.interaction_handle().set_tab_stop(false);
    inner.interaction_handle().set_tab_capture(true);
    let layers = State::new(Vec::new());
    inner.foreground_children(&layers);
    Ok(Box::new(ToastViewport {
        inner,
        owner,
        context: None,
        theme: None,
        focus_intent: Rc::new(Cell::new(None)),
        outside_focus: Rc::new(Cell::new(None)),
        focused: Rc::new(Cell::new(false)),
        hover_region: Rc::new(Cell::new(None)),
        layers,
        mounted: None,
        pending: None,
        window_width: None,
    }))
}
fn before(
    this: &mut ToastViewport,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    if let Some(context) = this.context.clone() {
        let store = context.store()?;
        let size = ctx.viewport_size().unwrap_or((960.0, 720.0));
        this.position(size, &store);
        let viewport = this.id();
        let focus = ctx.focused_element();
        let inside = focus.is_some_and(|focus| within(ctx, focus, viewport));
        this.focused.set(inside);
        if !inside && let Some(focus) = focus {
            this.outside_focus.set(Some(focus));
        }
        store.set_focus(inside || matches!(this.focus_intent.get(), Some(FocusIntent::Enter)));
        let focused_record = focus.filter(|_| inside).and_then(|focus| {
            store.entries().into_iter().find(|record| {
                record
                    .owner
                    .get()
                    .is_some_and(|owner| within(ctx, focus, owner))
            })
        });
        store
            .focused_record
            .set(focused_record.as_ref().map(|record| record.key));
        if let Some(FocusIntent::Dismiss(target)) = this.focus_intent.get() {
            this.focus_intent.set(None);
            // Keyboard input can follow a focus change before the next layout. Validate
            // the key's original focus against the live tree instead of last frame's row.
            if focus == Some(target)
                && let Some(record) = focused_record.filter(|row| row.interactive())
            {
                store.close(&record, None);
            }
        }
        this.reconcile(&context, &store)?;
        this.inner
            .interaction_handle()
            .set_enabled(store.entries().iter().any(|row| row.interactive()));
    }
    this.inner.before_compute_layout(ctx, visible)
}
fn within(ctx: &BuildContext, id: ElementId, ancestor: ElementId) -> bool {
    id == ancestor
        || ctx
            .tree
            .node(id)
            .is_ok_and(|node| node.ancestors().any(|node| node.id() == ancestor))
}
fn after(this: &mut ToastViewport, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    let Some(store) = this
        .context
        .as_ref()
        .and_then(|context| context.store().ok())
    else {
        return Ok(false);
    };
    let focus = match this.focus_intent.take() {
        Some(FocusIntent::Enter) => Some(this.id()),
        Some(FocusIntent::First) => store
            .entries()
            .iter()
            .find(|record| record.interactive())
            .and_then(|record| record.owner.get()),
        Some(FocusIntent::Leave) => this.outside_focus.get(),
        None if store.restore_focus.replace(false) => store
            .entries()
            .iter()
            .find(|record| record.interactive())
            .and_then(|record| record.owner.get())
            .or_else(|| this.outside_focus.get()),
        Some(FocusIntent::Dismiss(_)) | None => return Ok(false),
    };
    if let Some(target) = focus {
        ctx.request_focus(target, true);
    } else if this.focused.get() {
        ctx.request_clear_focus();
    }
    Ok(false)
}
fn hit(
    this: &ToastViewport,
    out: &mut BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    this.inner.hit_test(out, point, clip)
}
native_alias!([] ToastViewport => DynChildren, build:build, before:before, hit:hit, after:after);

impl ToastViewport {
    pub fn handle(&self) -> DynChildrenHandle {
        self.inner.handle()
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        context: &ToastContext,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        let store = context.store()?;
        store.owner.validate(ctx)?;
        if let Some(previous) = &self.context {
            if previous.0.ptr_eq(&context.0) {
                return Ok(());
            }
            return Err(
                anyhow::anyhow!("ToastViewport is already attached to another provider").into(),
            );
        }
        self.context = Some(context.clone());
        self.install_input(ctx, &store)?;
        Ok(())
    }
    pub(super) fn default_rows(&mut self, theme: Theme) {
        self.theme = Some(theme);
    }

    fn position(&mut self, (width, height): (f32, f32), store: &Store) {
        let viewport_width = (width - 32.0).clamp(0.0, 384.0);
        let right = if width < 640.0 {
            (width - viewport_width) * 0.5
        } else {
            16.0
        };
        if self.window_width != Some(width) {
            // The portal supplies window coordinates. The stack itself has a zero-height anchor.
            self.inner
                .width(px(viewport_width))
                .height(px(0.0))
                .inset_right(px(right));
            self.window_width = Some(width);
        }
        if store.expanded.get_val() {
            let height_above = store
                .entries()
                .iter()
                .filter(|row| row.interactive())
                .map(|row| row.natural_height() + 12.0)
                .sum::<f32>();
            self.hover_region.set(Some([
                width - right - viewport_width,
                height - 16.0 - height_above,
                width - right,
                height - 16.0,
            ]));
        } else {
            self.hover_region.set(None);
        }
    }

    fn install_input(&self, ctx: &mut BuildContext, store: &Rc<Store>) -> anyhow::Result<()> {
        let owner = self.id();
        let model = Rc::downgrade(store);
        let region = self.hover_region.clone();
        let pointer = ctx.pointer_observer(owner, move |pointer| {
            if let Some(store) = model.upgrade() {
                let (x, y) = pointer.position;
                let over_gap = region.get().is_some_and(|[left, top, right, bottom]| {
                    x >= left && x <= right && y >= top && y <= bottom
                });
                store.set_hover(pointer.is_within(owner) || over_gap);
            }
            Ok(())
        })?;
        pointer.set_enabled(true);
        let model = Rc::downgrade(store);
        let buttons = ctx.pointer_button_observer(owner, move |event| {
            if let Some(store) = model.upgrade()
                && (matches!(event.change, PointerButtonChange::Pressed { .. })
                    && !event.pointer.is_within(owner)
                    || matches!(event.change, PointerButtonChange::Cancelled { .. }))
            {
                store.set_hover(false);
            }
            Ok(())
        })?;
        buttons.set_enabled(true);
        let intent = self.focus_intent.clone();
        let focused = self.focused.clone();
        let previous = self.outside_focus.clone();
        let redraw = self.inner.get_base().get_redraw_signal();
        let model = Rc::downgrade(store);
        let keys = ctx.keyboard_observer(owner, move |event| {
            let Some(store) = model.upgrade() else {
                return Ok(());
            };
            if let WindowKeyEvent::Input {
                input,
                target,
                modifiers,
            } = event
                && input.state == ElementState::Pressed
                && !input.repeat
            {
                match input.logical_key {
                    Key::Named(NamedKey::F6)
                        if target != Some(owner)
                            && store.entries().iter().any(|record| record.interactive()) =>
                    {
                        if !focused.get()
                            && let Some(target) = target
                        {
                            previous.set(Some(target));
                        }
                        intent.set(Some(FocusIntent::Enter));
                        redraw.set(true);
                    }
                    Key::Named(NamedKey::Tab) if target == Some(owner) => {
                        intent.set(Some(if modifiers.shift_key() {
                            FocusIntent::Leave
                        } else {
                            FocusIntent::First
                        }));
                        redraw.set(true);
                    }
                    Key::Named(NamedKey::Escape)
                        if let Some(target) = target
                            && target != owner
                            && store.entries().iter().any(|row| row.interactive()) =>
                    {
                        intent.set(Some(FocusIntent::Dismiss(target)));
                        redraw.set(true);
                    }
                    _ => {}
                }
            }
            Ok(())
        })?;
        keys.set_enabled(true);
        Ok(())
    }

    fn reconcile(&mut self, context: &ToastContext, store: &Rc<Store>) -> anyhow::Result<()> {
        let Some(theme) = &self.theme else {
            return Ok(());
        };
        if let Some(pending) = self.pending.take() {
            match pending.receipt.outcome() {
                DynMutationOutcome::Pending => {
                    self.pending = Some(pending);
                    return Ok(());
                }
                DynMutationOutcome::Committed { .. } => self.mounted = Some(pending.mounted),
                _ => {}
            }
        }
        let revision = store.revision.get_val();
        if self
            .mounted
            .as_ref()
            .is_some_and(|mounted| mounted.revision == revision)
        {
            return Ok(());
        }
        let entries = store.entries();
        let mut old = self
            .mounted
            .as_ref()
            .map(|mounted| mounted.rows.clone())
            .unwrap_or_default();
        let handle = self.inner.handle();
        let mut batch = handle.batch();
        let mut changed = false;
        let stale: Vec<_> = old
            .keys()
            .copied()
            .filter(|key| !entries.iter().any(|row| row.key == *key))
            .collect();
        for key in stale {
            batch.remove(old.remove(&key).unwrap())?;
            changed = true;
        }
        let mut next = HashMap::new();
        for (index, record) in entries.iter().enumerate() {
            let id = if let Some(id) = old.remove(&record.key) {
                id
            } else {
                changed = true;
                let theme = theme.clone();
                let record = ToastHandle::new(context.clone(), record);
                batch
                    .insert_with::<Toast<ToastContent<DefaultBody>>, _>(index, move |row, ctx| {
                        DefaultBody::build_row(row, ctx, &theme, &record)
                    })?
            };
            next.insert(record.key, id);
        }
        // The paint projection is back to front. Keep DOM/focus order newest first so
        // an older card cannot capture a press while both cards are still expanding.
        let order = entries
            .iter()
            .rev()
            .filter_map(|record| next.get(&record.key).copied())
            .collect();
        self.layers.set_if_changed(order);
        let mounted = Mounted {
            revision,
            rows: next,
        };
        if changed {
            self.pending = Some(Pending {
                mounted,
                receipt: handle.submit(batch)?,
            });
        } else {
            self.mounted = Some(mounted);
        }
        Ok(())
    }
}
