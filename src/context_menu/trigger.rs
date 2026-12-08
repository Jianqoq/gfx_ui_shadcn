mod touch;

use super::{AnchorRect, ContextMenuContext};
use crate::{bindings::Bindings, native_alias::native_alias, owner::Owner};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, DynChildrenHandle, Rect},
    ids::ElementId,
    input::{ElementState, Key, ModifiersState, MouseButton, NamedKey},
    interaction::{
        PointerButtonChange, PointerButtonEvent, PointerDevice, component_event::ActivationSource,
    },
    layout::StyleExt,
    lib::peniko::kurbo::Rect as Bounds,
    macros::{WidgetTrace, component},
    scene::scene_ctx::SceneCtx,
};
use std::{
    cell::{Cell, OnceCell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

#[derive(Clone, Copy, Default)]
pub struct ContextMenuTriggerProps<'a> {
    /// An ordinary source region has no tab stop. Enable keyboard focus for a named region
    /// whose menu should also open using the platform's Context Menu key or Shift+F10.
    pub focusable: bool,
    pub accessible_name: Option<&'a str>,
}
struct Registration {
    menu: ContextMenuContext,
    focusable: bool,
}
struct Region {
    id: ElementId,
    registration: RefCell<Option<Registration>>,
    bounds: Cell<Option<Bounds>>,
    depth: Cell<usize>,
    right_modifiers: Cell<ModifiersState>,
    touch: OnceCell<touch::TouchHold>,
}
impl Region {
    fn enabled(&self) -> bool {
        self.bounds.get().is_some()
            && self
                .registration
                .borrow()
                .as_ref()
                .is_some_and(|r| r.menu.context_trigger_enabled())
    }
    fn open_at(
        &self,
        point: (f32, f32),
        extent: f64,
        source: ActivationSource,
    ) -> anyhow::Result<bool> {
        anyhow::ensure!(
            point.0.is_finite() && point.1.is_finite(),
            "Invalid context menu point"
        );
        let menu = self
            .registration
            .borrow()
            .as_ref()
            .map(|registration| registration.menu.clone());
        let Some(menu) = menu else {
            return Ok(false);
        };
        menu.invoke_context_at(
            AnchorRect {
                x: f64::from(point.0),
                y: f64::from(point.1),
                width: extent,
                height: extent,
            },
            self.id,
            source,
        )
    }
    fn pointer_button(
        &self,
        event: PointerButtonEvent<'_>,
        index: &Weak<Regions>,
    ) -> anyhow::Result<()> {
        let PointerButtonChange::Released {
            button: MouseButton::Right,
            ..
        } = event.change
        else {
            return Ok(());
        };
        let modifiers = self.right_modifiers.replace(ModifiersState::empty());
        // Raw touch owns its hold gesture, including cancellation beyond the motion limit.
        // A promoted right release would otherwise open a new mouse menu after the contact.
        if event.device() != Some(PointerDevice::Touch)
            && event.pointer.is_within(self.id)
            && index
                .upgrade()
                .and_then(|regions| regions.nearest(|id| event.pointer.is_within(id)))
                == Some(self.id)
        {
            let (x, y) = event.pointer.position;
            self.open_at(
                (x, y),
                0.0,
                ActivationSource::Pointer {
                    x,
                    y,
                    button: MouseButton::Right,
                    modifiers,
                },
            )?;
        }
        Ok(())
    }
    fn touch(&self) -> &touch::TouchHold {
        self.touch
            .get()
            .expect("context menu touch observer is registered")
    }
    fn keyboard_point(&self) -> Option<(f32, f32)> {
        let center = self.bounds.get()?.center();
        Some((center.x.floor() as f32, center.y.floor() as f32))
    }
}
#[derive(Default)]
struct Regions(RefCell<HashMap<ElementId, Weak<Region>>>);
impl Regions {
    fn nearest(&self, contains: impl Fn(ElementId) -> bool) -> Option<ElementId> {
        self.0
            .borrow()
            .values()
            .filter_map(Weak::upgrade)
            .filter(|region| region.enabled() && contains(region.id))
            .max_by_key(|region| region.depth.get())
            .map(|region| region.id)
    }
}

#[component(hierarchy:root {body})]
struct Surface<W: Widget + StyleExt + 'static> {
    #[child]
    root: Rect,
    #[child]
    body: W,
}

/// The trigger retains arbitrary native content. A right release uses the closest configured
/// region in the real hit ancestry even when an interactive child owns the button press.
#[derive(WidgetTrace)]
pub struct ContextMenuTrigger<W: Widget + StyleExt + 'static = DynChildren> {
    #[widget_trace]
    inner: Box<Surface<W>>,
    owner: Owner,
    bindings: Bindings,
    region: Rc<Region>,
    topology: Option<u64>,
    visible: bool,
}
impl<W: Widget + StyleExt + 'static> ContextMenuTrigger<W> {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let mut inner = Surface::<W>::build(ctx)?;
        inner.root.color(Color::TRANSPARENT);
        inner.root.interaction_handle().set_pointer_tracking(true);
        let id = inner.id();
        let region = Rc::new(Region {
            id,
            registration: RefCell::default(),
            bounds: Cell::new(None),
            depth: Cell::new(0),
            right_modifiers: Cell::new(ModifiersState::empty()),
            touch: OnceCell::new(),
        });
        let index = ctx.window_shared(Regions::default);
        let hold = touch::TouchHold::register(ctx, &region, index.clone())?;
        assert!(region.touch.set(hold).is_ok());
        let registry = index
            .upgrade()
            .expect("window owns the context menu region index");
        registry.0.borrow_mut().insert(id, Rc::downgrade(&region));
        let retire = index.clone();
        ctx.on_unmount(id, move |_| {
            if let Some(registry) = retire.upgrade() {
                registry.0.borrow_mut().remove(&id);
            }
            Ok(())
        })?;
        let active = Rc::downgrade(&region);
        let observer = ctx.pointer_button_observer(id, move |event| {
            let Some(region) = active.upgrade() else {
                return Ok(());
            };
            region.pointer_button(event, &index)
        })?;
        observer.set_enabled(true);
        let active = Rc::downgrade(&region);
        inner
            .root
            .on_mouse_down(ctx, MouseButton::Right, move |event| {
                if let Some(region) = active.upgrade() {
                    region.right_modifiers.set(event.event.modifiers);
                    let focusable = region
                        .registration
                        .borrow()
                        .as_ref()
                        .is_some_and(|r| r.focusable);
                    if focusable {
                        event.request_focus_with_visibility(id, false);
                    }
                }
                Ok(())
            });
        let active = Rc::downgrade(&region);
        inner
            .root
            .on_mouse_up(ctx, MouseButton::Right, move |event| {
                if let Some(region) = active.upgrade() {
                    region.right_modifiers.set(event.event.modifiers);
                }
                Ok(())
            });
        let active = Rc::downgrade(&region);
        inner.root.on_keyboard_input(ctx, move |event, modifiers| {
            let context_key = event.event.logical_key == Key::Named(NamedKey::ContextMenu)
                || (event.event.logical_key == Key::Named(NamedKey::F10) && modifiers.shift_key());
            if context_key
                && event.event.state == ElementState::Pressed
                && !event.event.repeat
                && event.is_focused(id)
                && let Some(region) = active.upgrade()
                && let Some(point) = region.keyboard_point()
            {
                region.open_at(point, 0.0, ActivationSource::Keyboard)?;
            }
            Ok(())
        });
        let owner = Owner::new(ctx, inner.root.as_ref(), "Context menu trigger")?;
        let bindings = Bindings::default();
        bindings.attach(ctx, id)?;
        Ok(Box::new(Self {
            inner,
            owner,
            bindings,
            region,
            topology: None,
            visible: true,
        }))
    }
    fn before(
        &mut self,
        ctx: &mut BuildContext,
        parent_visible: bool,
    ) -> gfx_ui::errors::Result<bool> {
        self.owner.validate(ctx)?;
        let generation = ctx.tree.structure_generation();
        if self.topology != Some(generation) {
            self.region
                .depth
                .set(ctx.tree.node(self.id())?.ancestors().count());
            self.topology = Some(generation);
        }
        self.visible = self.inner.before_compute_layout(ctx, parent_visible)?;
        if !self.visible {
            self.region.bounds.set(None);
            self.region.touch().cancel();
        }
        Ok(self.visible)
    }
    fn projected(&mut self, _: &mut SceneCtx) -> gfx_ui::errors::Result<()> {
        self.region.bounds.set(
            self.visible
                .then(|| self.inner.root.get_base().world_bounds()),
        );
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
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        menu: &ContextMenuContext,
        props: ContextMenuTriggerProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        menu.validate_context_trigger(ctx)?;
        self.bindings.clear();
        self.region.registration.replace(Some(Registration {
            menu: menu.clone(),
            focusable: props.focusable,
        }));
        let active = Rc::downgrade(&self.region);
        self.bindings.on_retire(move || {
            if let Some(region) = active.upgrade() {
                region.touch().cancel();
                region.registration.borrow_mut().take();
            }
        });
        self.inner
            .root
            .accessible_name(props.accessible_name.unwrap_or_default().to_owned());
        self.inner
            .root
            .interaction_handle()
            .set_focus_target(props.focusable);
        self.inner
            .root
            .interaction_handle()
            .set_tab_stop(props.focusable);
        Ok(())
    }
    pub fn area_mut(&mut self) -> &mut Rect {
        self.inner.root.as_mut()
    }
    pub fn body_mut(&mut self) -> &mut Box<W> {
        &mut self.inner.body
    }

    /// Programmatic invocation uses a point in logical window coordinates.
    pub fn open_at(&self, point: (f32, f32)) -> anyhow::Result<bool> {
        self.region
            .open_at(point, 0.0, ActivationSource::Programmatic)
    }
}
native_alias!([<W:Widget+StyleExt+'static>] ContextMenuTrigger<W> => Surface<W>,
    build:Self::construct, before:Self::before, hit:Self::hit, projected:Self::projected);

impl ContextMenuTrigger<DynChildren> {
    pub fn body(&self) -> DynChildrenHandle {
        self.inner.body.handle()
    }
}
