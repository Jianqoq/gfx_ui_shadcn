//! Accordion authors dir from Base context; a Root override only changes inline layout.
use crate::{
    bindings::Bindings,
    direction::{Direction, DirectionReading, use_direction},
    layout_direction::LayoutDirection,
    scoped,
};
use gfx_ui::{
    build::BuildContext,
    layout::StyleExt,
    text::{TextAlign, TextAlignDirection, TextStyle, TextStyleReading, TextStyleScope},
    var::StateCell,
};

pub(super) struct RootDirection {
    context: DirectionReading,
    declaration: scoped::Provider<Option<LayoutDirection>>,
    inherited: TextStyleReading,
    inputs: Bindings,
    presentation: Bindings,
}
impl RootDirection {
    pub fn new(
        ctx: &mut BuildContext,
        root: &mut impl StyleExt,
        explicit: &StateCell<Option<LayoutDirection>>,
    ) -> gfx_ui::errors::Result<Self> {
        let context = use_direction(ctx, root)?;
        let declaration = scoped::Provider::new(ctx, root)?;
        declaration.value().set(Some(LayoutDirection::Ltr));
        let inherited = ctx.text_style_reader(root.id(), TextStyleScope::Ancestors)?;
        let inputs = Bindings::default();
        let presentation = Bindings::default();
        presentation.attach(ctx, root.id())?;
        let retire_inputs = inputs.clone();
        presentation.on_retire(move || retire_inputs.clear());
        let source = declaration.value();
        let layout = source.clone();
        root.layout_direction(&presentation.cell([layout.dependency()], move || {
            layout.get_val().unwrap_or_default()
        }));
        let ancestor = inherited.source();
        ctx.provide_default_text_style(
            root.id(),
            presentation.value([source.dependency(), ancestor.dependency()], move || {
                TextStyle {
                    // Preserve inherited physical/center alignment, but keep an undeclared inline
                    // edge logical. dir changes resolve that edge at the real Text leaf.
                    align: ancestor.get_ref().align.or(Some(TextAlign::Start)),
                    align_direction: Some(match source.get_val().unwrap_or_default() {
                        LayoutDirection::Ltr => TextAlignDirection::Ltr,
                        LayoutDirection::Rtl => TextAlignDirection::Rtl,
                    }),
                    ..Default::default()
                }
            }),
        )?;
        let value = Self {
            context,
            declaration,
            inherited,
            inputs,
            presentation,
        };
        value.bind(explicit);
        value.prepare(ctx)?;
        Ok(value)
    }
    pub fn bind(&self, explicit: &StateCell<Option<LayoutDirection>>) {
        self.inputs.clear();
        let context = self.context.source();
        let explicit = explicit.clone();
        let direction =
            self.inputs
                .cell([context.dependency(), explicit.dependency()], move || {
                    Some(explicit.get_val().unwrap_or(match context.get_val() {
                        Direction::Ltr => LayoutDirection::Ltr,
                        Direction::Rtl => LayoutDirection::Rtl,
                    }))
                });
        let output = self.declaration.value();
        self.inputs.watch(direction.as_state(), move |value| {
            output.set_if_changed(value)
        });
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.context.prepare(ctx)?;
        self.inherited.prepare(ctx)?;
        self.declaration.prepare(ctx)
    }
    pub fn retire(&self) {
        self.inputs.clear();
        self.presentation.clear();
    }
}
