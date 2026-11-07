//! Selected-value chips are retained native rows, independent of popup option highlight.
use super::{
    context::{ComboboxChipsContext, Entry},
    remove::RemoveButton,
};
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider},
    direction::{DirectionReading, use_direction},
    input_group_context::{Kind, Part, Scope},
    style::Style,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{Rect, Text},
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::BorderRadius,
    text::{TextStyle, TextWeight, TextWrap},
    var::{State, StateCell},
};
use std::{cell::Cell, rc::Rc};
#[derive(Clone, Copy)]
pub struct ComboboxChipProps {
    pub show_remove: bool,
}
impl Default for ComboboxChipProps {
    fn default() -> Self {
        Self { show_remove: true }
    }
}
#[component(hierarchy:root {content remove},initialize:initialize,prepare:prepare)]
pub struct ComboboxChip<
    T: Clone + PartialEq + 'static = String,
    W: Widget + StyleExt + 'static = Text,
> {
    #[child]
    #[opacity]
    pub root: Rect,
    #[child]
    pub content: W,
    #[child]
    pub(crate) remove: RemoveButton,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    owner: Option<crate::owner::Owner>,
    #[default(None)]
    data: Option<Provider>,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    direction: Option<Rc<DirectionReading>>,
    #[default(None)]
    context: Option<ComboboxChipsContext<T>>,
    #[default(None)]
    entry: Option<Rc<Entry>>,
}
impl<T: Clone + PartialEq + 'static, W: Widget + StyleExt + 'static> ComboboxChip<T, W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(crate::owner::Owner::new(
            ctx,
            self.root.as_ref(),
            "Combobox Chip",
        )?);
        self.data = Some(Provider::new(ctx, self.root.as_ref())?);
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Button)?);
        self.direction = Some(Rc::new(use_direction(ctx, self.root.as_ref())?));
        self.bindings.attach(ctx, self.id())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)?;
        self.part.as_ref().unwrap().prepare(ctx)?;
        if let Some(expected) = &self.context {
            let actual = super::context::nearest::<T>(ctx, self.id())?;
            if actual
                .as_ref()
                .is_none_or(|c| c.inner().is_err() || !c.0.ptr_eq(&expected.0))
            {
                return Err(anyhow::anyhow!(
                    "Combobox Chip must be mounted inside its Chips container"
                )
                .into());
            }
            expected.prepare(ctx)?;
        }
        Ok(())
    }
    pub fn remove_button(&self) -> &impl Widget {
        self.remove.as_ref()
    }
    pub fn remove_button_mut(&mut self) -> &mut impl Widget {
        self.remove.as_mut()
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &ComboboxChipsContext<T>,
        props: ComboboxChipProps,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let chips = context.inner()?;
        chips.owner.validate(ctx)?;
        let model = context.root()?.model()?;
        model.validate_part(ctx, self.root.as_ref())?;
        let state = model.config()?.state;
        self.drop_events(ctx)?;
        self.bindings.clear();
        let part = self.part.as_ref().unwrap();
        part.bindings.clear();
        let entry = Rc::new(Entry {
            id: self.id(),
            alive: Cell::new(true),
        });
        chips.register(&entry, &self.bindings);
        self.context = Some(context.clone());
        self.entry = Some(entry.clone());
        self.data.as_ref().unwrap().bind(
            ctx,
            &State::new(Attributes::default().with("slot", "combobox-chip")),
        )?;
        self.root
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(4.))
            .pad_left(px(6.))
            .pad_right(px(if props.show_remove { 0. } else { 6. }))
            .flex_shrink(0.)
            .semantic_disabled(&state.disabled)
            .semantic_read_only(&state.read_only);
        self.root.interaction_handle().set_focus_target(true);
        self.root.interaction_handle().set_tab_stop(false);
        let style = theme.style.clone();
        self.root
            .height(&self.bindings.cell([style.dependency()], move || {
                gfx_ui::lib::taffy::Dimension::length(if style.get_val() == Style::Nova {
                    21.
                } else {
                    22.
                })
            }));
        let tokens = theme.tokens.clone();
        self.root
            .color(&tokens.map(|t| t.muted))
            .border_radius(&tokens.map(|t| BorderRadius::all((t.radius - 4.).max(0.))));
        let tokens = theme.tokens.clone();
        ctx.provide_default_text_style(
            self.id(),
            self.bindings
                .value([tokens.dependency()], move || TextStyle {
                    family: Some(FONT_FAMILY),
                    font_size: Some(12.),
                    line_height: Some(16.0.into()),
                    weight: Some(TextWeight::MEDIUM),
                    wrap: Some(TextWrap::None),
                    color: Some(Brush::Solid(tokens.get_val().foreground)),
                    ..Default::default()
                }),
        )?;
        self.remove.configure(ctx, theme, context, &entry)?;
        self.remove.display(if props.show_remove {
            flex()
        } else {
            gfx_ui::lib::taffy::Display::None
        });
        self.remove
            .root
            .semantics_handle()
            .set_excluded(!props.show_remove);
        let disabled = self.remove.disabled();
        self.root
            .opacity(&self.bindings.cell([disabled.dependency()], move || {
                if props.show_remove && disabled.get_val() {
                    0.5
                } else {
                    1.
                }
            }));
        let actual = StateCell::new(ctx.focused_element() == Some(self.id()));
        let focus = actual.clone();
        self.root.on_focused(ctx, move |_| {
            focus.set_if_changed(true);
            Ok(())
        });
        let focus = actual.clone();
        self.root.on_blurred(ctx, move |_| {
            focus.set_if_changed(false);
            Ok(())
        });
        let focused = actual.clone();
        let scope = part.bindings.cell([focused.dependency()], move || Scope {
            focused: focused.get_val(),
            ..Default::default()
        });
        part.bind_scope_source(scope.as_state());
        let context = context.clone();
        let direction = self.direction.as_ref().unwrap().clone();
        self.root.on_keyboard_input(ctx, move |event, modifiers| {
            if event.event.state != gfx_ui::input::ElementState::Pressed {
                return Ok(());
            }
            context.key_chip(
                &entry,
                &event.event.logical_key,
                modifiers,
                direction.source().get_val(),
            )?;
            if let Some(Some(target)) = context.resolve_focus(event.focused_element())? {
                event.request_focus(target);
                if matches!(&event.event.logical_key,gfx_ui::input::Key::Character(key) if key.encode_utf16().count()==1)
                    && !modifiers.intersects(gfx_ui::input::ModifiersState::CONTROL | gfx_ui::input::ModifiersState::ALT | gfx_ui::input::ModifiersState::SUPER)
                    && let Some(text)=event.event.text.as_deref().filter(|s|!s.is_empty()&&!s.chars().any(char::is_control))
                {
                    let model=context.root()?.model()?;
                    if model.0.input.get()==Some(target) { model.insert_editor_text(text)?; }
                }
            }
            Ok(())
        });
        Ok(())
    }
}
impl<T: Clone + PartialEq + 'static> ComboboxChip<T> {
    pub fn configure_collection_item(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &ComboboxChipsContext<T>,
        item: crate::combobox::ComboboxCollectionItem<T>,
        props: ComboboxChipProps,
    ) -> gfx_ui::errors::Result<()> {
        self.configure(ctx, theme, context, props)?;
        let value = item.value;
        let root = context.root()?;
        let label = self.bindings.value([value.dependency()], move || {
            root.state()
                .map_or_else(|_| String::new(), |state| (state.label)(&value.get_ref()))
        });
        self.content.text(label);
        Ok(())
    }
}
