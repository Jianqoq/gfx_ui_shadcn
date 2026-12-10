//! Native Base RadioGroup, with typed values and explicit window-scoped descendant composition.
mod form;
mod item;
mod member;
mod model;
mod source;
mod state;
use crate::{bindings::Bindings, data::Provider, label::LabelLink, style::Style, theme::Theme};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, DynChildrenHandle, Rect},
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
};
pub use item::{RadioGroupItem, RadioGroupItemProps};
pub use member::{RadioGroupItemContext, RadioGroupItemSnapshot};
use model::Model;
pub use model::RadioGroupContext;
pub use state::{
    RadioGroupEvents, RadioGroupHandler, RadioGroupItemState, RadioGroupState, RadioGroupSubmission,
};

#[derive(Clone, Copy, Default)]
pub struct RadioGroupProps<'a> {
    pub accessible_name: Option<&'a str>,
    /// A native host obtains this named typed value from `context().submission()`.
    pub name: Option<&'a str>,
    pub form: Option<&'a str>,
}
#[component(hierarchy:root {content},initialize:initialize,after_prepare:reconcile)]
pub struct RadioGroup<T: Clone + PartialEq + 'static = String> {
    #[child]
    pub root: Rect,
    #[child]
    content: DynChildren,
    #[default(Model::default())]
    model: Model<T>,
    #[default(None)]
    source: Option<Provider>,
    #[default(None)]
    _content_source: Option<Provider>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    direction: Option<crate::direction::DirectionReading>,
}
impl<T: Clone + PartialEq + 'static> RadioGroup<T> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.source = Some(Provider::slot(ctx, self.root.as_ref(), "radio-group")?);
        self._content_source = Some(Provider::children_host(ctx, self.content.as_ref())?);
        LabelLink::use_native_reference(ctx, self.root.as_mut(), false, false)?;
        self.direction = Some(crate::direction::use_direction(ctx, self.root.as_ref())?);
        self.model.mount(self.id(), ctx);
        let model = self.model.clone();
        ctx.on_unmount(self.id(), move |_| {
            model.retire();
            Ok(())
        })?;
        Ok(())
    }
    fn reconcile(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)?;
        self.model.prepare(ctx)?;
        Ok(())
    }
    /// Items can be nested inside arbitrary native rows; pass this context to each item.
    pub fn context(&self) -> RadioGroupContext<T> {
        self.model.context()
    }
    pub fn handle(&self) -> DynChildrenHandle {
        self.content.handle()
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &RadioGroupState<T>,
        props: RadioGroupProps<'_>,
        events: RadioGroupEvents<T>,
    ) -> gfx_ui::errors::Result<()> {
        self.model.validate(ctx)?;
        // Rebinding the group must not retire handlers belonging to already mounted descendants.
        self.root.drop_events(ctx)?;
        self.bindings.clear();
        let mut resolved = state.clone();
        resolved
            .direction
            .get_or_insert_with(|| self.direction.as_ref().unwrap().source());
        let state = &resolved;
        self.model.configure(state, props, events);
        let disabled = state.disabled.clone();
        let readonly = state.read_only.clone();
        let required = state.required.clone();
        let attributes = self.bindings.value(
            [
                disabled.dependency(),
                readonly.dependency(),
                required.dependency(),
            ],
            move || {
                source::availability(
                    "radio-group",
                    disabled.get_val(),
                    readonly.get_val(),
                    required.get_val(),
                )
            },
        );
        self.source
            .as_ref()
            .unwrap()
            .bind(ctx, attributes.as_state())?;
        self.root
            .color(Color::TRANSPARENT)
            .width(pct(100.0))
            .semantic_role(SemanticRole::RadioGroup)
            .semantic_disabled(&state.disabled)
            .semantic_read_only(&state.read_only)
            .semantic_required(&state.required)
            .semantic_invalid(&state.invalid);
        // An omitted name leaves the group's children available to a surrounding Label.
        let semantics = self.root.semantics_handle();
        if let Some(name) = props.accessible_name.filter(|name| !name.trim().is_empty()) {
            semantics.set_name(name);
        } else {
            semantics.clear_name();
        }
        let style = theme.style.clone();
        self.content
            .width(pct(100.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(&self.bindings.cell([style.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(if style.get_val() == Style::Vega {
                    12.0
                } else {
                    8.0
                })
            }));
        for flag in [
            &state.disabled,
            &state.read_only,
            &state.required,
            &state.invalid,
        ] {
            let model = self.model.clone();
            self.bindings.watch(flag, move |_| model.refresh());
        }
        let active = std::rc::Rc::new(std::cell::Cell::new(true));
        let live = active.clone();
        let model = self.model.clone();
        let watch = state.value.watch(move || {
            if active.get() {
                model.refresh()
            }
        });
        self.bindings.on_retire(move || {
            live.set(false);
            drop(watch)
        });
        let model = self.model.clone();
        self.root.on_keyboard_input(ctx, move |e, _| {
            if e.event.state == gfx_ui::input::ElementState::Pressed
                && matches!(
                    e.event.logical_key,
                    gfx_ui::input::Key::Named(
                        gfx_ui::input::NamedKey::ArrowUp
                            | gfx_ui::input::NamedKey::ArrowDown
                            | gfx_ui::input::NamedKey::ArrowLeft
                            | gfx_ui::input::NamedKey::ArrowRight
                    )
                )
            {
                model.mark_touched()
            }
            Ok(())
        });
        self.model.refresh();
        Ok(())
    }
}
