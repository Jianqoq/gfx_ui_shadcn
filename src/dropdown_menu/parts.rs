use super::{
    DropdownMenuContext,
    group_name::{LabelAssociation, bind_group},
};
use crate::{
    bindings::Bindings,
    checkable::ChangeDecision,
    data::{Attributes, Provider},
    owner::Owner,
    scoped,
    style::Style,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, DynChildrenHandle, Rect, Text},
    ids::ElementId,
    interaction::component_event::Activated,
    layout::StyleExt,
    lib::taffy::LengthPercentage,
    macros::component,
    prelude::*,
    scene::event_ctx::EventCtx,
    semantics::{SemanticOrientation, SemanticRole},
    text::{TextWeight, TextWrap},
    var::{State, StateCell},
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

#[component(hierarchy:root,initialize:initialize)]
pub struct DropdownMenuGroup {
    #[child]
    pub root: DynChildren,
}
impl DropdownMenuGroup {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root
            .flex_direction(flex_column())
            .semantic_role(SemanticRole::Group);
        bind_group(ctx, self.root.as_mut())
    }
    pub fn body(&self) -> DynChildrenHandle {
        self.root.handle()
    }
    pub fn label_by(&mut self, label: ElementId) {
        self.root.semantic_labelled_by([label]);
    }
}

#[derive(Clone)]
pub struct DropdownMenuRadioState<T: Clone + PartialEq + 'static = String> {
    pub value: State<Option<T>>,
    /// Disables the group's choices without removing them from arrow navigation.
    pub disabled: StateCell<bool>,
    controlled: bool,
}
impl<T: Clone + PartialEq + 'static> Default for DropdownMenuRadioState<T> {
    fn default() -> Self {
        Self::new(None)
    }
}
impl<T: Clone + PartialEq + 'static> DropdownMenuRadioState<T> {
    pub fn new(value: Option<T>) -> Self {
        Self {
            value: State::new(value),
            disabled: StateCell::new(false),
            controlled: false,
        }
    }
    pub fn controlled(value: State<Option<T>>) -> Self {
        Self {
            value,
            disabled: StateCell::new(false),
            controlled: true,
        }
    }
}
pub type DropdownMenuRadioHandler<T> =
    Rc<dyn Fn(T, &mut EventCtx<Activated>) -> anyhow::Result<ChangeDecision>>;
#[derive(Clone)]
pub struct DropdownMenuRadioEvents<T> {
    pub on_value_change: Option<DropdownMenuRadioHandler<T>>,
}
impl<T> Default for DropdownMenuRadioEvents<T> {
    fn default() -> Self {
        Self {
            on_value_change: None,
        }
    }
}
impl<T> DropdownMenuRadioEvents<T> {
    pub fn new(
        handler: impl Fn(T, &mut EventCtx<Activated>) -> anyhow::Result<ChangeDecision> + 'static,
    ) -> Self {
        Self {
            on_value_change: Some(Rc::new(handler)),
        }
    }
}
struct RadioGroup<T: Clone + PartialEq + 'static> {
    owner: Owner,
    menu: RefCell<Option<DropdownMenuContext>>,
    state: RefCell<DropdownMenuRadioState<T>>,
    selected: State<Option<T>>,
    disabled: StateCell<bool>,
    source: Provider,
    events: RefCell<DropdownMenuRadioEvents<T>>,
    generation: Cell<u64>,
}
#[derive(Clone)]
pub struct DropdownMenuRadioContext<T: Clone + PartialEq + 'static = String>(Weak<RadioGroup<T>>);
impl<T: Clone + PartialEq + 'static> DropdownMenuRadioContext<T> {
    pub(super) fn row(
        &self,
        ctx: &BuildContext,
    ) -> anyhow::Result<(DropdownMenuContext, State<Option<T>>, StateCell<bool>)> {
        let group = self.group()?;
        group.owner.validate(ctx)?;
        let menu =
            group.menu.borrow().clone().ok_or_else(|| {
                anyhow::anyhow!("Configure the menu radio group before its items")
            })?;
        Ok((menu, group.selected.clone(), group.disabled.clone()))
    }
    fn group(&self) -> anyhow::Result<Rc<RadioGroup<T>>> {
        self.0
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Menu radio group has retired"))
    }
    pub(super) fn select(
        &self,
        value: T,
        event: &mut EventCtx<Activated>,
    ) -> anyhow::Result<ChangeDecision> {
        let group = self.group()?;
        group.owner.validate(&event.build_context()?)?;
        let state = group.state.borrow().clone();
        if group.disabled.get_val() {
            return Ok(ChangeDecision::Cancel);
        }
        // The browser proposes every press, including the selected value.
        // Only the resulting state write is deduplicated.
        let callback = group.events.borrow().on_value_change.clone();
        let generation = group.generation.get();
        let revision = state.value.revision();
        if let Some(callback) = callback
            && callback(value.clone(), event)? == ChangeDecision::Cancel
        {
            return Ok(ChangeDecision::Cancel);
        }
        if !state.controlled
            && group.generation.get() == generation
            && state.value.revision() == revision
        {
            state.value.set_if_changed(Some(value));
        }
        Ok(ChangeDecision::Accept)
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct DropdownMenuRadioGroup<T: Clone + PartialEq + 'static = String> {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    group: Option<Rc<RadioGroup<T>>>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<T: Clone + PartialEq + 'static> DropdownMenuRadioGroup<T> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root
            .flex_direction(flex_column())
            .semantic_role(SemanticRole::Group);
        bind_group(ctx, self.root.as_mut())?;
        self.bindings.attach(ctx, self.id())?;
        self.group = Some(Rc::new(RadioGroup {
            owner: Owner::new(ctx, self.root.as_ref(), "Menu radio group")?,
            menu: RefCell::default(),
            state: RefCell::default(),
            selected: State::new(None),
            disabled: StateCell::new(false),
            source: Provider::new(ctx, self.root.as_ref())?,
            events: RefCell::default(),
            generation: Cell::new(0),
        }));
        Ok(())
    }
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        menu: &DropdownMenuContext,
        state: &DropdownMenuRadioState<T>,
        events: DropdownMenuRadioEvents<T>,
    ) -> gfx_ui::errors::Result<()> {
        let recipe = menu.validate(ctx)?.recipe.get();
        let group = self.group.as_ref().unwrap();
        group.owner.validate(ctx)?;
        self.bindings.clear();
        group.generation.set(group.generation.get().wrapping_add(1));
        group.menu.replace(Some(menu.clone()));
        group.state.replace(state.clone());
        group.events.replace(events);
        // Retained rows observe one stable source across group reconfiguration.
        let disabled = group.disabled.clone();
        self.bindings
            .watch(&state.disabled, move |value| disabled.set_if_changed(value));
        self.root.semantic_disabled(&group.disabled);
        let disabled = group.disabled.clone();
        let slot = recipe.slot("radio-group");
        let attrs = self.bindings.value([disabled.dependency()], move || {
            let attrs = Attributes::default().with("slot", slot.clone());
            if disabled.get_val() {
                attrs.with("disabled", "")
            } else {
                attrs
            }
        });
        group.source.bind(ctx, attrs.as_state())?;
        let selected = group.selected.clone();
        selected.set_if_changed(state.value.get_ref().clone());
        let source = state.value.clone();
        let watcher = state
            .value
            .watch(move || selected.set_if_changed(source.get_ref().clone()));
        self.bindings.on_retire(move || drop(watcher));
        Ok(())
    }
    pub fn context(&self) -> DropdownMenuRadioContext<T> {
        DropdownMenuRadioContext(Rc::downgrade(self.group.as_ref().unwrap()))
    }
    pub fn body(&self) -> DynChildrenHandle {
        self.root.handle()
    }
    pub fn label_by(&mut self, label: ElementId) {
        self.root.semantic_labelled_by([label]);
    }
}

#[component(hierarchy:root {label},initialize:initialize,prepare:prepare)]
pub struct DropdownMenuLabel {
    #[child]
    pub root: Rect,
    #[child]
    pub label: Text,
    #[default(None)]
    association: Option<LabelAssociation>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl DropdownMenuLabel {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.association = Some(LabelAssociation::new(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())?;
        self.root
            .color(Color::TRANSPARENT)
            .flex_direction(flex_row())
            .flex_shrink(0.0);
        self.label
            .family(FONT_FAMILY)
            .font_size(12.0)
            .line_height(16.0)
            .weight(TextWeight::MEDIUM)
            .wrap(TextWrap::None);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.association.as_mut().unwrap().prepare(ctx)
    }
    pub fn configure(&mut self, theme: &Theme, text: &str, inset: bool) {
        self.bindings.clear();
        let b = &self.bindings;
        let style = theme.style.clone();
        let vertical = b.cell([style.dependency()], move || {
            LengthPercentage::length(if style.get_val() == Style::Nova {
                4.0
            } else {
                6.0
            })
        });
        let style = theme.style.clone();
        let normal = b.cell([style.dependency()], move || {
            LengthPercentage::length(if style.get_val() == Style::Nova {
                6.0
            } else {
                8.0
            })
        });
        let style = theme.style.clone();
        let left = b.cell([style.dependency()], move || {
            LengthPercentage::length(match (style.get_val(), inset) {
                (Style::Nova, false) => 6.0,
                (Style::Nova, true) => 28.0,
                (_, false) => 8.0,
                (_, true) => 32.0,
            })
        });
        self.root
            .pad_top(&vertical)
            .pad_bottom(&vertical)
            .pad_left(&left)
            .pad_right(&normal)
            .accessible_name(text.to_owned());
        let tokens = theme.tokens.clone();
        self.label
            .text(text.to_owned())
            .color(b.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().muted_foreground)
            }));
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct ShortcutHighlight(pub bool);

#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct DropdownMenuShortcut {
    #[child]
    pub root: Text,
    #[default(None)]
    highlight: Option<scoped::Reading<ShortcutHighlight>>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl DropdownMenuShortcut {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.highlight = Some(scoped::Reading::new(ctx, self.root.as_ref())?);
        self.root
            .margin_left(auto())
            .flex_shrink(0.0)
            .family(FONT_FAMILY)
            .font_size(12.0)
            .line_height(16.0)
            .letter_spacing(0.1)
            .wrap(TextWrap::None);
        self.root.semantics_handle().set_excluded(true);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.highlight.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(&mut self, theme: &Theme, text: &str) {
        self.bindings.clear();
        let highlight = self.highlight.as_ref().unwrap().value();
        let tokens = theme.tokens.clone();
        self.root.text(text.to_owned()).color(self.bindings.value(
            [highlight.dependency(), tokens.dependency()],
            move || {
                Brush::Solid(if highlight.get_val().0 {
                    tokens.get_val().accent_foreground
                } else {
                    tokens.get_val().muted_foreground
                })
            },
        ));
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct DropdownMenuSeparator {
    #[child]
    pub root: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl DropdownMenuSeparator {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.root
            .height(px(1.0))
            .flex_shrink(0.0)
            .margin_left(px(-4.0))
            .margin_right(px(-4.0))
            .margin_top(px(4.0))
            .margin_bottom(px(4.0))
            .semantic_role(SemanticRole::Separator)
            .semantic_orientation(SemanticOrientation::Horizontal);
        Ok(())
    }
    pub fn configure(&mut self, theme: &Theme) {
        self.bindings.clear();
        let tokens = theme.tokens.clone();
        self.root
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().border)
            }));
    }
}
