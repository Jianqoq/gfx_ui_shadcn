//! Native shadcn Input OTP. One editable field projects into authored groups and slots.
mod edit;
mod parts;

pub use parts::{InputOTPGroup, InputOTPSeparator, InputOTPSlot, InputOTPSlotProps};

use crate::{
    bindings::Bindings,
    form::{Control, FormControl},
    owner::Owner,
    text_field::{Editor, EditorProjection, Mode, TextControl, TextFieldEvents, TextFieldProps},
    theme::Theme,
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    layout::StyleExt,
    lib::taffy::Dimension,
    macros::component,
    prelude::*,
    var::{State, StateCell},
};
use std::{cell::Cell, rc::Rc};

pub use crate::text_field::TextFieldState as InputOTPState;

/// A whole-value predicate for the native equivalent of the source's pattern.
pub type InputOTPPattern = Rc<dyn Fn(&str) -> bool>;
pub type InputOTPPasteTransformer = Rc<dyn Fn(&str) -> String>;
pub type InputOTPCompleteHandler = Rc<dyn Fn(&str)>;

#[derive(Clone, Default)]
pub struct InputOTPProps<'a> {
    /// Maximum length in UTF-16 code units, as in the pinned HTML input.
    pub max_length: usize,
    pub accessible_name: &'a str,
    pub placeholder: &'a str,
    pub pattern: Option<InputOTPPattern>,
    /// Optional live formatter. None uses the platform's ordinary paste insertion.
    pub paste_transformer: State<Option<InputOTPPasteTransformer>>,
}

#[derive(Clone, Default)]
pub struct InputOTPEvents {
    pub edit: TextFieldEvents,
    /// Runs when a previously shorter value reaches the configured length.
    pub on_complete: Option<InputOTPCompleteHandler>,
}

/// Visible selection in the source's UTF-16 coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputOTPSelection {
    pub start: usize,
    pub end: usize,
    pub backward: bool,
}
impl InputOTPSelection {
    fn contains(self, index: usize) -> bool {
        if self.start == self.end {
            index == self.start
        } else {
            (self.start..self.end).contains(&index)
        }
    }
}

/// One slot's data for custom native composition. Characters use the source's UTF-16 indexing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InputOTPSlotState {
    pub character: Option<u16>,
    pub active: bool,
    pub fake_caret: bool,
}
#[derive(Default, PartialEq)]
struct Projection {
    text: Vec<u16>,
    selection: Option<InputOTPSelection>,
    length: usize,
}
impl Projection {
    fn read(editor: &Editor, length: usize) -> Self {
        let text = editor.display.get_ref();
        let selection = (editor.focused.get_val() && !editor.state.disabled.get_val())
            .then(|| edit::selection_in(&text, editor.handle.selection().get()));
        Self {
            text: text.encode_utf16().collect(),
            selection,
            length,
        }
    }
    fn unit(&self, index: usize) -> Option<u16> {
        self.text
            .get(index)
            .copied()
            .filter(|_| index < self.length)
    }
    fn active(&self, index: usize) -> bool {
        index < self.length
            && self
                .selection
                .is_some_and(|selection| selection.contains(index))
    }
}
struct Context {
    owner: Owner,
    projection: State<Projection>,
}
/// Window-local read of the single editor. The application authors any number of slot groups.
#[derive(Clone)]
pub struct InputOTPContext(Rc<Context>);
impl InputOTPContext {
    pub fn selection(&self) -> Option<InputOTPSelection> {
        self.0.projection.get_ref().selection
    }
    pub fn slot(&self, index: usize) -> Option<InputOTPSlotState> {
        let view = self.0.projection.get_ref();
        if index >= view.length {
            return None;
        }
        let character = view.unit(index);
        let active = view.active(index);
        Some(InputOTPSlotState {
            character,
            active,
            fake_caret: active && character.is_none(),
        })
    }
}

#[component(hierarchy:editor {visual {content}},initialize:initialize)]
pub struct InputOTP {
    #[child]
    editor: TextControl,
    #[child]
    #[opacity]
    visual: Rect,
    #[child]
    pub content: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    context: Option<InputOTPContext>,
    #[default(None)]
    _part: Option<parts::StructuralPart>,
}
impl InputOTP {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.context = Some(InputOTPContext(Rc::new(Context {
            owner: Owner::new(ctx, self.editor.as_ref(), "Input OTP")?,
            projection: State::new(Projection::default()),
        })));
        self._part = Some(parts::container_part(ctx, self.content.as_ref())?);
        self.bindings.attach(ctx, self.id())
    }

    pub fn context(&self) -> InputOTPContext {
        self.context
            .as_ref()
            .expect("initialized Input OTP")
            .clone()
    }

    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &InputOTPState,
        props: InputOTPProps<'_>,
        events: InputOTPEvents,
    ) -> gfx_ui::errors::Result<()> {
        let context = self.context();
        context.0.owner.validate(ctx)?;
        let height = StateCell::new(parts::slot_size(theme.style.get_val()));
        self.editor.projection = Some(EditorProjection {
            policy: Rc::new(edit::Policy {
                length: props.max_length,
                pattern: props.pattern,
                transform: props.paste_transformer,
            }),
            height: height.clone(),
            family: edit::input_family(ctx.font_system),
        });
        self.editor.configure(
            ctx,
            theme,
            state,
            TextFieldProps {
                accessible_name: props.accessible_name,
                placeholder: props.placeholder,
            },
            events.edit,
            Mode::SingleLine,
        )?;
        self.bindings.clear();
        let editor = self.editor.editor_ref().upgrade().expect("retained editor");
        self.editor
            .root
            .width(Dimension::max_content())
            .height(Dimension::auto())
            .min_width(px(0.0))
            .flex_shrink(0.0)
            .flex_direction(flex_row());
        self.editor
            .surface
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(pct(100.0))
            .height(pct(100.0));
        self.editor.root.on_layout_update(ctx, move |event| {
            let (_, measured) = event.size(event.event.id)?;
            if measured > 0.0 {
                height.set_if_changed(measured);
            }
            Ok(())
        });
        // The visual projection owns disabled opacity, including all of its rings and shadows.
        let disabled = editor.state.disabled.clone();
        self.visual
            .color(Color::TRANSPARENT)
            .opacity(&self.bindings.cell([disabled.dependency()], move || {
                if disabled.get_val() { 0.5 } else { 1.0 }
            }));
        self.content
            .flex_direction(flex_row())
            .align_items(align_center());

        let max_length = props.max_length;
        let revision = editor.revision.clone();
        let focused = editor.focused.clone();
        let disabled = editor.state.disabled.clone();
        let changes = self.bindings.cell(
            [
                revision.dependency(),
                focused.dependency(),
                disabled.dependency(),
            ],
            move || (revision.get_val(), focused.get_val(), disabled.get_val()),
        );
        let projection = context.0.projection.clone();
        let read = projection.clone();
        self.bindings.watch(changes.as_state(), move |_| {
            read.set_if_changed(Projection::read(&editor, max_length));
        });
        self.bindings.on_retire(move || {
            projection.set_if_changed(Projection::default());
        });
        if let Some(complete) = events.on_complete {
            let value = state.value.clone();
            let previous = Cell::new(edit::units(&value.get_ref()));
            let alive = Rc::new(Cell::new(true));
            let active = alive.clone();
            let watch = state.value.watch(move || {
                if active.get() {
                    let text = value.get_ref().clone();
                    let length = edit::units(&text);
                    if previous.replace(length) < max_length && length == max_length {
                        complete(&text);
                    }
                }
            });
            self.bindings.on_retire(move || {
                alive.set(false);
                drop(watch);
            });
        }
        Ok(())
    }
}

impl FormControl for InputOTP {
    fn form_control(&self, ctx: &BuildContext) -> anyhow::Result<Control> {
        self.editor.form_control(ctx)
    }
}

#[cfg(test)]
mod tests;
