use super::{
    ResizableHandleProps, ResizableOrientation,
    group::install_pointer,
    model::parts::{AttributesPart, HandlePart, HandlePhase, Registry},
};
use crate::{bindings::Bindings, data::Attributes, owner::Owner, theme::Theme};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget, WidgetEventBindings},
    elements::Rect,
    errors::Result,
    input::{ElementState, Key},
    interaction::PointerEvents,
    layout::StyleExt,
    lib::taffy::{Dimension, Display},
    macros::component,
    prelude::*,
    semantics::{AutomationValue, SemanticOrientation, SemanticRole},
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// One layout pixel with an independently sized pointer target and optional 4×24 grip.
#[component(hierarchy:root {grip},initialize:initialize)]
pub struct ResizableHandle {
    #[child]
    pub root: Rect,
    #[child]
    pub grip: Rect,
    #[default(None)]
    registration: Option<Registration>,
    #[default(WidgetEventBindings::default())]
    keyboard: WidgetEventBindings,
}
struct Registration {
    owner: Owner,
    part: Rc<HandlePart>,
    registry: Rc<Registry>,
    skin: Bindings,
    with_handle: StateCell<bool>,
    attributes: AttributesPart,
}

impl ResizableHandle {
    fn initialize(&mut self, ctx: &mut BuildContext) -> Result<()> {
        self.root
            .display(flex())
            .position(relative())
            .align_items(align_center())
            .justify_content(justify_center())
            .flex_grow(0.)
            .flex_shrink(0.)
            .min_width(px(0.))
            .min_height(px(0.))
            .paint_layer(1)
            .semantic_role(SemanticRole::Splitter);
        self.grip
            .flex_grow(0.)
            .flex_shrink(0.)
            .pill_border_radius()
            .set_pointer_events(PointerEvents::None);
        let id = self.id();
        let part = Rc::new(HandlePart {
            id,
            alive: Rc::new(Cell::new(true)),
            key: RefCell::new(format!("{id:?}")),
            group: RefCell::default(),
            orientation: StateCell::default(),
            phase: StateCell::default(),
            focused: StateCell::default(),
            semantics: self.root.semantics_handle(),
            reading: Cell::default(),
        });
        let owner = Owner::new(ctx, self.root.as_ref(), "ResizableHandle")?;
        let registry = Registry::get(ctx);
        registry.handle(ctx, &part)?;
        let bindings = Bindings::default();
        bindings.attach(ctx, id)?;
        let skin = Bindings::default();
        skin.attach(ctx, id)?;

        let orientation = part.orientation.clone();
        let horizontal = bindings.cell([orientation.dependency()], move || {
            orientation.get_val() == ResizableOrientation::Horizontal
        });
        let along = horizontal.clone();
        self.root
            .width(&bindings.cell([along.dependency()], move || {
                if along.get_val() {
                    Dimension::length(1.)
                } else {
                    Dimension::percent(1.)
                }
            }));
        let along = horizontal.clone();
        self.root
            .height(&bindings.cell([along.dependency()], move || {
                if along.get_val() {
                    Dimension::percent(1.)
                } else {
                    Dimension::length(1.)
                }
            }));
        let along = horizontal.clone();
        self.grip
            .width(&bindings.cell([along.dependency()], move || {
                Dimension::length(if along.get_val() { 4. } else { 24. })
            }));
        let along = horizontal.clone();
        self.grip
            .height(&bindings.cell([along.dependency()], move || {
                Dimension::length(if along.get_val() { 24. } else { 4. })
            }));
        let with_handle = StateCell::new(false);
        let shown = with_handle.clone();
        self.grip
            .display(&bindings.cell([shown.dependency()], move || {
                if shown.get_val() {
                    flex()
                } else {
                    Display::None
                }
            }));
        let sem = part.semantics.clone();
        bindings.watch(&part.orientation, move |orientation| {
            sem.set_orientation(match orientation {
                ResizableOrientation::Horizontal => SemanticOrientation::Vertical,
                ResizableOrientation::Vertical => SemanticOrientation::Horizontal,
            })
        });
        self.install_input(ctx, &part)?;
        part.semantics.set_value_settable(false);

        let attributes = AttributesPart::new(
            ctx,
            self.root.as_ref(),
            handle_attributes(&part.key.borrow(), HandlePhase::Inactive),
        )?;
        let source = attributes.source.clone();
        let weak = Rc::downgrade(&part);
        bindings.watch(&part.phase, move |phase| {
            if let Some(part) = weak.upgrade() {
                source.set_if_changed(handle_attributes(&part.key.borrow(), phase));
            }
        });
        self.registration = Some(Registration {
            owner,
            part,
            registry,
            skin,
            with_handle,
            attributes,
        });
        self.bind_theme(&Theme::default());
        Ok(())
    }

    fn install_input(&mut self, ctx: &mut BuildContext, part: &Rc<HandlePart>) -> Result<()> {
        let focused = part.focused.clone();
        self.root.on_focused(ctx, move |event| {
            focused.set_if_changed(event.event.focus_visible);
            Ok(())
        });
        let focused = part.focused.clone();
        self.root.on_blurred(ctx, move |_| {
            focused.set_if_changed(false);
            Ok(())
        });
        let id = part.id;
        let weak = Rc::downgrade(part);
        let group = move || weak.upgrade()?.group.borrow().upgrade();
        install_pointer(ctx, self.root.as_mut(), true, group.clone());

        // A raw keyboard handler ran before the caller could veto the resize and
        // claimed every page key. Dispatch the default and scroll ownership separately.
        let keyboard_group = group.clone();
        ctx.replace_widget_event_bindings(self.root.as_ref(), &mut self.keyboard)?
            .set_keyboard_default(move |event, modifiers| {
                if event.event.state == ElementState::Pressed
                    && let Key::Named(key) = &event.event.logical_key
                    && let Some(model) = keyboard_group()
                    && let Some(next) = model.key(id, key, modifiers.shift_key())?
                {
                    event.request_focus_with_visibility(next, true);
                }
                Ok(())
            });
        let scroll_group = group.clone();
        ctx.on_scroll_key(id, move |event| {
            Ok(event.event.focused == id
                && scroll_group()
                    .is_some_and(|model| model.owns_scroll_key(event.event.navigation)))
        })?;
        self.root.on_set_value_requested(ctx, move |event| {
            let AutomationValue::Number(value) = event.event.value else {
                anyhow::bail!("Resizable splitter needs a numeric value");
            };
            if let Some(model) = group() {
                model.accessibility_resize(id, value)?;
            }
            Ok(())
        });
        Ok(())
    }

    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        props: ResizableHandleProps<'_>,
    ) -> Result<()> {
        let registration = self.registration.as_ref().expect("initialized handle");
        registration.owner.validate(ctx)?;
        let id = props
            .id
            .map(str::to_owned)
            .unwrap_or_else(|| format!("{:?}", self.id()));
        if *registration.part.key.borrow() != id {
            registration.part.key.replace(id);
            registration.registry.changed();
        }
        registration
            .attributes
            .source
            .set_if_changed(handle_attributes(
                &registration.part.key.borrow(),
                registration.part.phase.get_val(),
            ));
        registration.with_handle.set_if_changed(props.with_handle);
        if let Some(name) = props.name {
            registration.part.semantics.set_name(name);
        } else {
            registration.part.semantics.clear_name();
        }
        self.bind_theme(theme);
        Ok(())
    }

    fn bind_theme(&mut self, theme: &Theme) {
        let registration = self.registration.as_ref().expect("initialized handle");
        let skin = &registration.skin;
        skin.clear();
        let tokens = theme.tokens.clone();
        let border = skin.cell([tokens.dependency()], move || tokens.get_val().border);
        self.root.color(&border);
        self.grip.color(&border);
        let focused = registration.part.focused.clone();
        let width = skin.cell([focused.dependency()], move || {
            if focused.get_val() { 1. } else { 0. }
        });
        let tokens = theme.tokens.clone();
        self.root.ring(
            &width,
            skin.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().ring)
            }),
        );
    }

    /// The live source marker used for hover and active styling.
    pub fn interaction_state(&self) -> &'static str {
        self.registration
            .as_ref()
            .expect("initialized handle")
            .part
            .phase
            .get_val()
            .name()
    }
}

fn handle_attributes(id: &str, phase: HandlePhase) -> Attributes {
    Attributes::default()
        .with("slot", "resizable-handle")
        .with("separator", phase.name())
        .with("id", id)
}
