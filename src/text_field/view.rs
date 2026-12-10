//! Native anatomy and input routing shared by the two upstream editable components.
use super::{
    DEFAULT_INPUT_COLUMNS, EditPolicy, Editor, InputType, Mode, TextFieldEvents, TextFieldState,
    TextSubmitHandler, geometry::Geometry,
};
use crate::{
    animation_cycle,
    bindings::Bindings,
    button_group::{ButtonGroupItem, ring_radius},
    label::LabelLink,
    layout_direction::{LayoutDirection, LayoutDirectionReading, use_layout_direction},
    motion,
    style::{ControlColors, Style, input_frame_colors},
    theme::{FONT_FAMILY, Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{Rect, Svg, Text, TextSelectionBox},
    input::CursorIcon,
    layout::StyleExt,
    lib::{peniko::kurbo::Affine, taffy},
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::{AutomationValue, SemanticRole, SemanticValue},
    text::{Family, TextWeight, TextWrap},
    var::StateCell,
};
use std::{num::NonZeroU32, rc::Rc, time::Duration};
#[derive(Clone, Copy, Default)]
pub struct TextFieldProps<'a> {
    /// Explicit native aria-label. Empty leaves naming to label relationships or the host.
    pub accessible_name: &'a str,
    pub placeholder: &'a str,
}
#[derive(Clone)]
pub(crate) struct EditorProjection {
    pub policy: Rc<dyn EditPolicy>,
    /// The opaque visual surface measures the transparent editor's input line.
    pub height: StateCell<f32>,
    pub family: Family,
}
#[component(hierarchy:root {surface {viewport {content {text placeholder} caret} search_clear} ring resize},initialize:initialize,prepare:prepare)]
pub struct TextControl {
    #[child]
    pub root: Rect,
    #[child]
    #[opacity]
    pub surface: Rect,
    #[child]
    #[clip]
    pub viewport: Rect,
    #[child]
    pub content: Rect,
    #[child]
    pub text: Text,
    #[child]
    pub placeholder: Text,
    #[child]
    #[opacity]
    pub caret: Rect,
    #[child]
    search_clear: Svg,
    #[child]
    #[overlay]
    ring: Rect,
    // The resize affordance stays visually above focus paint and editor content.
    #[child]
    #[overlay]
    pub resize: Svg,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    group: Option<ButtonGroupItem>,
    #[default(None)]
    pub(super) window: Option<gfx_ui::layout::LayoutTreeScope>,
    #[default(false)]
    pub(crate) input_group: bool,
    #[default(None)]
    pub(crate) columns: Option<StateCell<NonZeroU32>>,
    // Composite inputs own their surrounding border/ring and use an unstyled native editor.
    #[default(false)]
    pub(crate) unstyled: bool,
    #[default(false)]
    pub(crate) command_input: bool,
    #[default(false)]
    pub(crate) sidebar_input: bool,
    #[default(None)]
    pub(crate) projection: Option<EditorProjection>,
    #[default(None)]
    availability: Option<crate::fieldset::Reading>,
    #[default(None)]
    part: Option<crate::input_group_context::Part>,
    #[default(None)]
    data: Option<crate::data::Provider>,
    #[default(None)]
    pending_viewport: Option<StateCell<bool>>,
    #[default(None)]
    input_direction: Option<LayoutDirectionReading>,
    #[default(Rc::new(std::cell::RefCell::new(std::rc::Weak::new())))]
    pub(super) current: Rc<std::cell::RefCell<std::rc::Weak<Editor>>>,
}
impl TextControl {
    /// Weak ownership prevents composite key handoff from retaining an unmounted editor.
    pub(crate) fn editor_ref(&self) -> std::rc::Weak<Editor> {
        self.current.borrow().clone()
    }
    pub(crate) fn set_group_item(&mut self, item: ButtonGroupItem) {
        self.group = Some(item);
    }
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.ring
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        self.search_clear.visible(false);
        self.search_clear.semantics_handle().set_excluded(true);
        // The input owns its value/selection; placeholders and caret paint are not DOM text.
        ctx.provide_text_selection_host(
            self.root.id(),
            Some(gfx_ui::elements::TextSelectionHost::Isolate),
        )?;
        self.window = Some(ctx.tree.scope().clone());
        self.availability = Some(crate::fieldset::Reading::new(ctx, self.root.as_ref())?);
        self.part = Some(crate::input_group_context::Part::new(
            ctx,
            self.root.as_ref(),
            crate::input_group_context::Kind::Control,
        )?);
        self.data = Some(crate::data::Provider::new(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        // Configure can precede the first viewport. Seed once before child text measurement,
        // rather than keeping the desktop fallback until a later real resize event.
        if let Some(size) = ctx.viewport_size()
            && let Some(narrow) = self.pending_viewport.take()
        {
            narrow.set_if_changed(size.0 < 768.0);
        }
        self.availability.as_ref().unwrap().prepare(ctx)?;
        if let Some(direction) = &self.input_direction {
            direction.prepare(ctx)?;
        }
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub(crate) fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &TextFieldState,
        props: TextFieldProps<'_>,
        events: TextFieldEvents,
        mode: Mode,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_editor(ctx, theme, state, props, events, (mode, None))
    }

    pub(crate) fn configure_editor(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &TextFieldState,
        props: TextFieldProps<'_>,
        events: TextFieldEvents,
        (mode, on_search): (Mode, Option<TextSubmitHandler>),
    ) -> gfx_ui::errors::Result<()> {
        // Root cause fix: reject a foreign window before retiring the existing editor/events.
        // Numeric element IDs alone cannot establish native control ownership.
        if self.window.as_ref() != Some(ctx.tree.scope()) {
            return Err(anyhow::anyhow!("Text field belongs to another window").into());
        }
        self.data.as_ref().unwrap().bind(
            ctx,
            &gfx_ui::var::State::new(crate::data::Attributes::default().with(
                "slot",
                if self.projection.is_some() {
                    "input-otp"
                } else if self.input_group {
                    "input-group-control"
                } else if mode.is_single_line() {
                    "input"
                } else {
                    "textarea"
                },
            )),
        )?;
        self.part.as_ref().unwrap().bindings.clear();
        self.drop_events(ctx)?;
        self.bindings.clear();
        self.drop_animations(ctx)?;
        let search = mode == Mode::Typed(InputType::Search);
        self.search_clear.visible(search);
        let input_flow = if search || self.input_group {
            if self.input_direction.is_none() {
                self.input_direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
            }
            let direction = self.input_direction.as_ref().unwrap();
            direction.prepare(ctx)?;
            Some(direction.flow(&self.bindings))
        } else {
            None
        };
        // A parent hit gate cannot model native :disabled: it left FormData, validation,
        // opacity and editing capabilities enabled. Share values but derive availability.
        let mut effective = state.clone();
        effective.disabled = self
            .availability
            .as_ref()
            .unwrap()
            .bind_control_disabled(&self.bindings, &state.disabled);
        let state = &effective;
        // A popup/factory can mount after the last resize. Seed from this frame's viewport;
        // the event below then handles actual future resizes without replaying old events.
        let narrow = StateCell::new(ctx.viewport_size().is_some_and(|size| size.0 < 768.0));
        self.pending_viewport = ctx.viewport_size().is_none().then(|| narrow.clone());
        let small = narrow.clone();
        self.root.on_viewport_resize_before_layout(ctx, move |e| {
            small.set_if_changed(e.event.width < 768.0);
            Ok(())
        });
        // Both source styles use text-base md:text-sm. Vega does not force a larger font.
        let projection = self.projection.clone();
        let projected = projection.is_some();
        let unstyled = self.unstyled || projected;
        let command_input = self.command_input;
        let font = if let Some(projection) = &projection {
            projection.height.clone()
        } else {
            self.bindings
                .cell([narrow.dependency()], move || {
                    if !unstyled && !command_input && narrow.get_val() {
                        16.0
                    } else {
                        14.0
                    }
                })
                .as_state()
                .clone()
        };
        let line = if projected {
            Some(font.clone())
        } else if unstyled || command_input {
            Some(StateCell::new(20.0))
        } else if mode == Mode::Multiline {
            let f = font.clone();
            Some(
                self.bindings
                    .cell([f.dependency()], move || {
                        if f.get_val() == 16.0 { 24.0 } else { 20.0 }
                    })
                    .as_state()
                    .clone(),
            )
        } else {
            None
        };
        let style = theme.style.clone();
        let height = self.bindings.cell([style.dependency()], move || {
            gfx_ui::lib::taffy::Dimension::length(if command_input {
                20.
            } else if style.get_val() == Style::Nova {
                32.0
            } else {
                36.0
            })
        });
        self.root
            .color(Color::TRANSPARENT)
            .default_width(pct(100.0))
            .flex_direction(flex_column());
        if mode.is_single_line() {
            self.root.height(&height);
        } else {
            self.root
                .height(gfx_ui::lib::taffy::Dimension::auto())
                .min_height(px(64.0));
        }
        super::resize::install(
            ctx,
            self.root.as_mut(),
            self.resize.as_mut(),
            &self.bindings,
            theme,
            state,
            mode == Mode::Multiline && !self.input_group,
        )?;
        self.surface
            .width(pct(100.0))
            .flex_grow(1.0)
            .min_width(px(0.0))
            .flex_direction(if search { flex_row() } else { flex_column() })
            .align_items(if search {
                align_center()
            } else {
                align_stretch()
            })
            .gap_width(px(if search { 1.0 } else { 0.0 }))
            // A textarea's first line stays at its top padding; only a single-line input centers.
            .justify_content(if mode.is_single_line() {
                justify_center()
            } else {
                justify_flex_start()
            })
            .pad_left(px(10.0))
            .pad_right(px(10.0))
            .pad_top(px(if mode.is_single_line() { 4.0 } else { 8.0 }))
            .pad_bottom(px(if mode.is_single_line() { 4.0 } else { 8.0 }))
            .border_widths(BorderWidths::all(if self.input_group || unstyled {
                0.0
            } else {
                1.0
            }));
        if let Some(flow) = &input_flow {
            self.surface.layout_direction(flow);
        } else {
            self.surface.layout_direction(LayoutDirection::Ltr);
        }
        if unstyled {
            self.surface.pad(px(0.0));
        } else {
            let facts = self.part.as_ref().unwrap().facts();
            let f = facts.clone();
            self.surface
                .pad_left(&self.bindings.cell([f.dependency()], move || {
                    gfx_ui::lib::taffy::LengthPercentage::length(if f.get_val().inline_start {
                        6.0
                    } else {
                        10.0
                    })
                }));
            let f = facts.clone();
            self.surface
                .pad_right(&self.bindings.cell([f.dependency()], move || {
                    gfx_ui::lib::taffy::LengthPercentage::length(if f.get_val().inline_end {
                        6.0
                    } else {
                        10.0
                    })
                }));
            let f = facts.clone();
            self.surface
                .pad_top(&self.bindings.cell([f.dependency()], move || {
                    gfx_ui::lib::taffy::LengthPercentage::length(if f.get_val().block_end {
                        12.0
                    } else if mode.is_single_line() {
                        4.0
                    } else {
                        8.0
                    })
                }));
            let f = facts.clone();
            self.surface
                .pad_bottom(&self.bindings.cell([f.dependency()], move || {
                    gfx_ui::lib::taffy::LengthPercentage::length(if f.get_val().block_start {
                        12.0
                    } else if mode.is_single_line() {
                        4.0
                    } else {
                        8.0
                    })
                }));
        }
        if command_input {
            self.surface.pad_top(px(0.)).pad_bottom(px(0.));
        }
        self.viewport
            .color(Color::TRANSPARENT)
            .width(pct(100.0))
            .min_width(px(0.0))
            .flex_direction(flex_column());
        self.content
            .color(Color::TRANSPARENT)
            .width(pct(100.0))
            .min_width(px(0.0))
            .flex_direction(flex_column());
        if mode.is_single_line()
            && let Some(flow) = &input_flow
        {
            let flow = flow.clone();
            self.content
                .align_items(&self.bindings.cell([flow.dependency()], move || {
                    if flow.get_val() == LayoutDirection::Rtl {
                        align_end()
                    } else {
                        align_start()
                    }
                }));
        } else {
            self.content.align_items(align_stretch());
        }
        if mode == Mode::Multiline {
            // The control's assigned height limits the viewport. Its text keeps the full
            // measured height so selection and scrolling use the wrapped content geometry.
            self.surface.min_height(px(0.0));
            self.viewport.min_height(px(0.0));
            self.content.flex_shrink(0.0).display(grid());
        }
        if mode.is_single_line() && !unstyled && !command_input {
            // The first track gives the scrolling editor its intrinsic contribution. The
            // content spans both tracks so actual space can shrink or expand independently.
            let size = font.clone();
            let columns = self.columns.clone();
            let dependencies = std::iter::once(size.dependency())
                .chain(columns.as_ref().map(StateCell::dependency));
            self.viewport
                .display(grid())
                .contain_inline_size(true)
                .grid_template_columns(self.bindings.value(dependencies, move || {
                    let columns = columns
                        .as_ref()
                        .map_or(DEFAULT_INPUT_COLUMNS, StateCell::get_val);
                    let intrinsic = super::intrinsic::inline_size(size.get_val(), columns);
                    vec![
                        taffy::GridTemplateComponent::Single(taffy::TrackSizingFunction {
                            min: taffy::MinTrackSizingFunction::length(0.0),
                            max: taffy::MaxTrackSizingFunction::length(intrinsic),
                        }),
                        taffy::style_helpers::fr(1.0),
                    ]
                }));
            self.content.grid_column(taffy::Line {
                start: taffy::style_helpers::line(1),
                end: taffy::style_helpers::line(-1),
            });
        } else {
            self.viewport
                .display(taffy::Display::Flex)
                .contain_inline_size(false)
                .grid_template_columns(vec![]);
            self.content.grid_column(taffy::Line::default());
        }
        self.text
            .text(mode.source(&state.value.get_ref()))
            .obscured(&state.obscured)
            .family(FONT_FAMILY)
            .font_size(&font)
            .weight(TextWeight::NORMAL);
        if let Some(projection) = &projection {
            self.text.family(projection.family).letter_spacing(-0.5);
        }
        // Root cause: a single-line editor highlights font content, even with loose leading.
        // Paragraphs and multiline controls retain full-line continuation paint.
        self.text.selection_paint_box(if mode.is_single_line() {
            TextSelectionBox::Font
        } else {
            TextSelectionBox::Line
        });
        self.text.wrap(if mode.is_single_line() {
            TextWrap::None
        } else {
            TextWrap::Word
        });
        self.text
            .width(if mode.is_single_line() {
                gfx_ui::lib::taffy::Dimension::max_content()
            } else {
                gfx_ui::lib::taffy::Dimension::percent(1.0)
            })
            .min_width(px(0.0))
            .flex_shrink(0.0);
        self.placeholder
            .text(props.placeholder.to_owned())
            .family(FONT_FAMILY)
            .font_size(&font)
            .weight(TextWeight::NORMAL)
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(pct(100.0));
        if let Some(line) = &line {
            self.text.line_height(line);
            self.placeholder.line_height(line);
        } else {
            // A single-line native input's default content box uses normal font extents,
            // unlike a paragraph/textarea. Reuse the primitive's resolved font policy rather
            // than adding a font-size ratio or a compensating grouped-control height.
            self.text.line_height_normal();
            self.placeholder.line_height_normal();
        }
        self.placeholder.wrap(if mode.is_single_line() {
            TextWrap::None
        } else {
            TextWrap::Word
        });
        if mode == Mode::Multiline {
            // Both layers occupy the same cell. Only an empty value contributes the
            // placeholder's wrapped text to field-sizing: content.
            self.placeholder.position(taffy::Position::Relative);
            let first = || taffy::Line {
                start: taffy::style_helpers::line(1),
                end: taffy::style_helpers::line(2),
            };
            self.text.grid_column(first()).grid_row(first());
            self.placeholder.grid_column(first()).grid_row(first());
        }
        let model = Editor::new(
            &self.bindings,
            state,
            self.text.editing_handle(),
            mode,
            events,
            projection.map(|projection| projection.policy),
        );
        self.current.replace(Rc::downgrade(&model));
        self.root.semantic_required(&state.required);
        if ctx.scene.is_focused(self.root.id()) {
            model.focus(gfx_ui::interaction::component_event::FocusOrigin::Programmatic);
        }
        let disabled = state.disabled.clone();
        let invalid = state.invalid.clone();
        let focused = model.focused.clone();
        let part = self.part.as_ref().unwrap();
        let scope = part.bindings.cell(
            [
                disabled.dependency(),
                invalid.dependency(),
                focused.dependency(),
            ],
            move || crate::input_group_context::Scope {
                disabled: disabled.get_val(),
                invalid: invalid.get_val(),
                focused: focused.get_val() && !disabled.get_val(),
                multiline: mode == Mode::Multiline,
                ..Default::default()
            },
        );
        part.bind_scope_source(scope.as_state());
        model
            .handle
            .selection()
            .set_visible(model.focused.get_val());
        let value = model.display.clone();
        let empty = self
            .bindings
            .cell([value.dependency()], move || value.get_ref().is_empty());
        self.placeholder.visible(&empty);
        if mode == Mode::Multiline {
            let empty = empty.as_state().clone();
            self.placeholder
                .display(&self.bindings.cell([empty.dependency()], move || {
                    if empty.get_val() {
                        taffy::Display::Flex
                    } else {
                        taffy::Display::None
                    }
                }));
        }
        let tokens = theme.tokens.clone();
        self.placeholder
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().muted_foreground)
            }));
        let tokens = theme.tokens.clone();
        let style = theme.style.clone();
        let disabled = state.disabled.clone();
        let invalid = state.invalid.clone();
        let focus = model.focused.clone();
        let grouped = self.input_group || unstyled;
        let sidebar = self.sidebar_input;
        let target = self.bindings.cell(
            [
                tokens.dependency(),
                style.dependency(),
                disabled.dependency(),
                invalid.dependency(),
                focus.dependency(),
            ],
            move || {
                let mut colors = input_frame_colors(
                    tokens.get_val(),
                    style.get_val(),
                    focus.get_val(),
                    disabled.get_val(),
                    invalid.get_val(),
                    sidebar,
                );
                if grouped {
                    colors.background = Color::TRANSPARENT;
                    colors.border = Color::TRANSPARENT;
                    colors.ring = Color::TRANSPARENT;
                }
                colors
            },
        );
        let input = target.clone();
        let animated_target = self.bindings.cell([input.dependency()], move || {
            let mut p = input.get_val();
            p.ring = Color::TRANSPARENT;
            p
        });
        let colors = motion::bind(
            ctx,
            self.id(),
            &self.bindings,
            animated_target.as_state(),
            &theme.motion,
        );
        let pick = |read: fn(ControlColors) -> Color| {
            let c = colors.clone();
            self.bindings
                .value([c.dependency()], move || Brush::Solid(read(c.get_val())))
        };
        self.surface
            .color(pick(|p| p.background))
            .border_color(pick(|p| p.border));
        self.text.color(pick(|p| p.foreground));
        self.caret.color(pick(|p| p.foreground));
        let t = theme.tokens.clone();
        let s = theme.style.clone();
        let radius = self
            .bindings
            .cell([t.dependency(), s.dependency()], move || {
                BorderRadius::all(if grouped {
                    0.0
                } else {
                    t.get_val().radius * if s.get_val() == Style::Nova { 1.0 } else { 0.8 }
                })
            });
        // Source flex-1 uses a percentage basis. A hand-written 0px basis changes intrinsic
        // sizing in auto-height column groups; keep this expansion shared with native layout.
        if grouped || self.group.is_some() && mode.is_single_line() {
            self.root.flex(1.0);
        }
        let radius = if let Some(group) = self.group.as_ref().filter(|_| !grouped) {
            let borders = group.border_widths(&self.bindings, 1.0);
            self.surface.border_widths(&borders);
            // CSS border-box sizing never shrinks below padding+border. The outer native opacity
            // envelope must preserve that floor as well, including when flex-basis is zero.
            let widths = borders.clone();
            self.root
                .min_width(&self.bindings.cell([widths.dependency()], move || {
                    let widths = widths.get_val();
                    gfx_ui::lib::taffy::LengthPercentageAuto::length(
                        20.0 + widths.left + widths.right,
                    )
                }));
            group.radius(&self.bindings, &radius, false)
        } else {
            self.root.min_width(px(if grouped { 20.0 } else { 22.0 }));
            radius
        };
        self.surface.border_radius(&radius);
        self.root.border_radius(&radius);
        let disabled = state.disabled.clone();
        self.surface
            .opacity(&self.bindings.cell([disabled.dependency()], move || {
                if projected {
                    0.0
                } else if disabled.get_val() && !unstyled {
                    0.5
                } else {
                    1.0
                }
            }));
        self.ring
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset_left(px(-3.0))
            .inset_top(px(-3.0))
            .inset_right(px(-3.0))
            .inset_bottom(px(-3.0))
            .border_widths(BorderWidths::all(3.0));
        let r = radius.clone();
        self.ring.border_radius(
            &self
                .bindings
                .cell([r.dependency()], move || ring_radius(r.get_val())),
        );
        let target = target.clone();
        let disabled = state.disabled.clone();
        self.ring.border_color(self.bindings.value(
            [target.dependency(), disabled.dependency()],
            move || {
                Brush::Solid(alpha(
                    target.get_val().ring,
                    if disabled.get_val() { 0.5 } else { 1.0 },
                ))
            },
        ));
        // The official controls allow omitted aria-label, including ordinary Label composition.
        // Clear a retired explicit declaration instead of rejecting or manufacturing a field name.
        let authored_name = !props.accessible_name.trim().is_empty();
        LabelLink::use_native_reference(ctx, self.root.as_mut(), true, authored_name)?;
        let semantics = self.root.semantics_handle();
        if authored_name {
            semantics.set_name(props.accessible_name);
        } else {
            semantics.clear_name();
        }
        // The placeholder is an independent editing hint, even when the painted editor is
        // transparent and another control provides the accessible name.
        if props.placeholder.is_empty() {
            semantics.clear_placeholder();
        } else {
            semantics.set_placeholder(props.placeholder);
        }
        let current_value = model.display.clone();
        self.root
            .semantic_role(SemanticRole::TextField)
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(mode.edited_value(&current_value.get_ref()).into_owned())
            }))
            .semantic_invalid(&state.invalid)
            .semantic_read_only(&state.read_only)
            .semantic_protected(&state.obscured)
            .semantic_multiline(mode == Mode::Multiline)
            .cursor_icon(CursorIcon::Text);
        self.root.interaction_handle().set_focus_target(true);
        self.root.interaction_handle().set_text_input(true);
        let available = self.root.interaction_handle();
        self.bindings.watch(&state.disabled, move |disabled| {
            available.set_enabled(!disabled)
        });
        let edit = model.clone();
        self.root.on_set_value_requested(ctx, move |e| {
            if let AutomationValue::Text(value) = &e.event.value {
                edit.set_value(value)?;
            }
            Ok(())
        });
        let semantics = self.root.semantics_handle();
        let ro = state.read_only.clone();
        let disabled = state.disabled.clone();
        let availability = self
            .bindings
            .cell([ro.dependency(), disabled.dependency()], move || {
                !ro.get_val() && !disabled.get_val()
            });
        self.bindings
            .watch(availability.as_state(), move |available| {
                semantics.set_value_settable(available)
            });
        let focus = model.focused.clone();
        let disabled = state.disabled.clone();
        let ro = state.read_only.clone();
        let selected = model.selection_available.clone();
        self.caret
            .visible(&self.bindings.cell(
                [
                    focus.dependency(),
                    disabled.dependency(),
                    ro.dependency(),
                    selected.dependency(),
                ],
                // Root cause: focus alone left the insertion caret over the selected highlight.
                // Reuse the editor's existing range subscription; no second observer or timer.
                move || {
                    !projected
                        && focus.get_val()
                        && !disabled.get_val()
                        && !ro.get_val()
                        && !selected.get_val()
                },
            ))
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(px(1.0));
        if !projected {
            let phase = animation_cycle::bind_restarting(
                ctx,
                self.caret.as_mut(),
                &self.bindings,
                &theme.motion,
                Duration::from_secs(1),
                Some(&model.revision),
            );
            self.caret
                .opacity(&self.bindings.cell([phase.dependency()], move || {
                    if phase.get_val() < 0.5 { 1.0 } else { 0.0 }
                }));
        }
        let geometry = Rc::new(Geometry {
            model: model.clone(),
            viewport: self.viewport.id(),
            content: self.content.id(),
            measure: if mode.is_single_line() {
                self.text.id()
            } else {
                self.content.id()
            },
            caret: StateCell::new(Affine::IDENTITY),
            height: StateCell::new(model.handle.line_height()),
            scroll: StateCell::new(0.0),
        });
        self.caret.translate(&geometry.caret);
        let h = geometry.height.clone();
        self.caret
            .height(&self.bindings.cell([h.dependency()], move || {
                gfx_ui::lib::taffy::Dimension::length(h.get_val())
            }));
        let scroll = geometry.scroll.clone();
        self.content
            .translate(&self.bindings.cell([scroll.dependency()], move || {
                let offset = -f64::from(scroll.get_val());
                Affine::translate(if mode.is_single_line() {
                    (offset, 0.0)
                } else {
                    (0.0, offset)
                })
            }));
        let layout = geometry.clone();
        self.viewport
            .on_layout_update(ctx, move |event| layout.layout(event));
        let layout = geometry.clone();
        self.content
            .on_layout_update(ctx, move |event| layout.layout(event));
        if let Some(group) = &self.group {
            let focus = model.focused.clone();
            let disabled = state.disabled.clone();
            let available = self
                .bindings
                .cell([focus.dependency(), disabled.dependency()], move || {
                    focus.get_val() && !disabled.get_val()
                });
            group.watch_focus(&self.bindings, available.as_state(), |focused| focused);
        }
        super::events::install(
            ctx,
            self.root.as_mut(),
            self.text.as_mut(),
            &self.bindings,
            &geometry,
            mode,
            on_search.clone(),
        )?;
        if search && let Some(flow) = input_flow {
            super::search::install(
                ctx,
                self.root.as_mut(),
                self.search_clear.as_mut(),
                &self.bindings,
                &geometry,
                (font.clone(), flow),
                on_search,
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod palette_tests {
    use super::*;

    #[test]
    fn sidebar_background_yields_to_dark_and_disabled_input_recipes() {
        let light = crate::theme::Tokens::neutral(crate::theme::Mode::Light);
        let dark = crate::theme::Tokens::neutral(crate::theme::Mode::Dark);
        assert_eq!(
            input_frame_colors(light, Style::Vega, false, false, false, true).background,
            light.background
        );
        assert_eq!(
            input_frame_colors(dark, Style::Vega, false, false, false, true).background,
            alpha(dark.input, 0.3)
        );
        assert_eq!(
            input_frame_colors(light, Style::Nova, false, true, false, true).background,
            alpha(light.input, 0.5)
        );
        assert_eq!(
            input_frame_colors(dark, Style::Nova, false, true, false, true).background,
            alpha(dark.input, 0.8)
        );
        assert_eq!(
            input_frame_colors(light, Style::Vega, false, false, false, false).background,
            Color::TRANSPARENT
        );
    }
}

#[cfg(test)]
mod tests;
