use super::model::{FileChangeHandler, FileInputState, Model, filename};
use crate::{
    bindings::Bindings,
    fieldset,
    form::{Control, FormControl},
    interaction,
    label::LabelLink,
    motion::{self, RingShadows},
    style::{Style, input_frame_colors},
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{Rect, Text},
    layout::StyleExt,
    macros::component,
    platform::file_dialog::OpenFileOptions,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::SemanticRole,
    text::{TextEllipsize, TextWeight, TextWrap},
    var::StateCell,
};
use std::{cell::RefCell, num::NonZeroUsize, rc::Rc};

/// A native equivalent of the official Input with `type="file"`.
#[derive(Clone, Copy, Default)]
pub struct FileInputProps<'a> {
    pub accessible_name: &'a str,
    pub dialog: OpenFileOptions<'a>,
}

type Binding = Rc<RefCell<Option<Rc<Model>>>>;

#[component(hierarchy:root {surface {caption selection}},initialize:initialize,prepare:prepare)]
pub struct FileInput {
    #[child]
    pub root: Rect,
    #[child]
    #[opacity]
    surface: Rect,
    #[child]
    caption: Text,
    #[child]
    selection: Text,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(Binding::default())]
    model: Binding,
    #[default(interaction::Control::default())]
    interaction: interaction::Control,
    #[default(None)]
    availability: Option<fieldset::Reading>,
    #[default(None)]
    pending_viewport: Option<StateCell<bool>>,
}

impl FileInput {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability = Some(fieldset::Reading::new(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if let Some(size) = ctx.viewport_size()
            && let Some(narrow) = self.pending_viewport.take()
        {
            narrow.set_if_changed(size.0 < 768.0);
        }
        self.availability.as_ref().unwrap().prepare(ctx)
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &FileInputState,
        props: FileInputProps<'_>,
        on_change: Option<FileChangeHandler>,
    ) -> gfx_ui::errors::Result<()> {
        self.availability.as_ref().unwrap().validate(ctx)?;
        self.root.drop_events(ctx)?;
        self.drop_animations(ctx)?;
        self.bindings.clear();
        let disabled = self
            .availability
            .as_ref()
            .unwrap()
            .bind_control_disabled(&self.bindings, &state.disabled);
        let model = Rc::new(Model {
            state: state.clone(),
            disabled: disabled.clone(),
            multiple: props.dialog.multiple,
            on_change,
        });
        self.model.replace(Some(model.clone()));
        let current = self.model.clone();
        self.bindings.on_retire(move || {
            current.borrow_mut().take();
        });
        let title = props.dialog.title.map(str::to_owned);
        let extensions = props
            .dialog
            .extensions
            .iter()
            .map(|s| (*s).to_owned())
            .collect::<Vec<_>>();
        self.root.interaction_handle().set_tab_stop(true);
        self.interaction
            .install(self.root.as_mut(), ctx, &self.bindings, &disabled);
        self.root.on_activated(ctx, move |event| {
            if model.disabled.get_val() {
                return Ok(());
            }
            let extensions = extensions.iter().map(String::as_str).collect::<Vec<_>>();
            let files = event.open_files(OpenFileOptions {
                title: title.as_deref(),
                multiple: model.multiple,
                extensions: &extensions,
            })?;
            model.picked(files)
        });
        let named = !props.accessible_name.trim().is_empty();
        LabelLink::use_native_reference(ctx, self.root.as_mut(), true, named)?;
        let semantics = self.root.semantics_handle();
        if named {
            semantics.set_name(props.accessible_name);
        } else {
            semantics.clear_name();
        }
        let files = state.files.clone();
        let caption = self.bindings.value([files.dependency()], move || {
            match files.get_ref().as_slice() {
                [] => "No file chosen".to_owned(),
                [path] => filename(path),
                files => format!("{} files", files.len()),
            }
        });
        self.root
            .semantic_role(SemanticRole::Button)
            .semantic_disabled(&disabled)
            .semantic_required(&state.required)
            .semantic_invalid(&state.invalid)
            .semantic_value(&caption);
        self.caption.text(String::from(if props.dialog.multiple {
            "Choose Files"
        } else {
            "Choose File"
        }));
        self.selection.text(caption);
        self.apply_skin(ctx, theme, disabled, &state.invalid);
        Ok(())
    }

    fn apply_skin(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        disabled: StateCell<bool>,
        invalid: &StateCell<bool>,
    ) {
        let narrow = StateCell::new(ctx.viewport_size().is_some_and(|size| size.0 < 768.0));
        self.pending_viewport = ctx.viewport_size().is_none().then(|| narrow.clone());
        let viewport = narrow.clone();
        self.root
            .on_viewport_resize_before_layout(ctx, move |event| {
                viewport.set_if_changed(event.event.width < 768.0);
                Ok(())
            });

        let b = &self.bindings;
        let style = theme.style.clone();
        let height = b.cell([style.dependency()], move || {
            gfx_ui::lib::taffy::Dimension::length(if style.get_val() == Style::Nova {
                32.0
            } else {
                36.0
            })
        });
        let style = theme.style.clone();
        let tokens = theme.tokens.clone();
        let radius = b.cell([style.dependency(), tokens.dependency()], move || {
            let scale = if style.get_val() == Style::Nova {
                1.0
            } else {
                0.8
            };
            BorderRadius::all(tokens.get_val().radius * scale)
        });
        let opacity = disabled.clone();
        self.root
            .default_width(pct(100.0))
            .min_width(px(0.0))
            .height(&height);
        self.surface
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(4.0))
            .pad_left(px(10.0))
            .pad_right(px(10.0))
            .border_widths(BorderWidths::all(1.0))
            .border_radius(&radius)
            .opacity(&b.cell([opacity.dependency()], move || {
                if opacity.get_val() { 0.5 } else { 1.0 }
            }));
        self.caption
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .weight(TextWeight::MEDIUM)
            .flex_shrink(0.0);
        self.caption.wrap(TextWrap::None);
        let font = b.cell([narrow.dependency()], move || {
            if narrow.get_val() { 16.0 } else { 14.0 }
        });
        self.selection
            .family(FONT_FAMILY)
            .font_size(&font)
            .min_width(px(0.0));
        self.selection.wrap(TextWrap::None);
        self.selection
            .ellipsize(TextEllipsize::End(NonZeroUsize::MIN));

        let tokens = theme.tokens.clone();
        let style = theme.style.clone();
        let interaction = self.interaction.state.clone();
        let invalid = invalid.clone();
        let target = b.cell(
            [
                tokens.dependency(),
                style.dependency(),
                interaction.dependency(),
                disabled.dependency(),
                invalid.dependency(),
            ],
            move || {
                input_frame_colors(
                    tokens.get_val(),
                    style.get_val(),
                    interaction.get_val().focused,
                    disabled.get_val(),
                    invalid.get_val(),
                    false,
                )
            },
        );
        let colors = motion::bind(ctx, self.id(), b, target.as_state(), &theme.motion);
        let fill = colors.clone();
        let border = colors.clone();
        self.surface
            .color(b.value([fill.dependency()], move || {
                Brush::Solid(fill.get_val().background)
            }))
            .border_color(b.value([border.dependency()], move || {
                Brush::Solid(border.get_val().border)
            }));
        let text = b.value([colors.dependency()], move || {
            Brush::Solid(colors.get_val().foreground)
        });
        self.caption.color(&text);
        self.selection.color(text);

        let style = theme.style.clone();
        let shadows = b.cell([target.dependency(), style.dependency()], move || {
            let ring = target.get_val().ring;
            RingShadows::target(
                ring,
                ring != Color::TRANSPARENT,
                style.get_val() == Style::Vega,
            )
        });
        let animated = motion::bind(ctx, self.id(), b, shadows.as_state(), &theme.motion);
        let style = theme.style.clone();
        self.surface.shadows(b.value(
            [
                style.dependency(),
                animated.dependency(),
                shadows.dependency(),
            ],
            move || {
                if style.get_val() == Style::Vega {
                    animated.get_val()
                } else {
                    shadows.get_val()
                }
                .layers()
            },
        ));
    }
}

impl FormControl for FileInput {
    fn form_control(&self, ctx: &BuildContext) -> anyhow::Result<Control> {
        self.availability.as_ref().unwrap().validate(ctx)?;
        anyhow::ensure!(
            self.model.borrow().is_some(),
            "File input is not configured"
        );
        let owner = self.id();
        let value = self.model.clone();
        let reset = self.model.clone();
        let model = self.model.clone();
        Ok(Control::new(ctx, move |name| {
            let current = model.borrow();
            let current = current
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("File input has retired"))?;
            Ok(current.snapshot(name, owner))
        })
        .with_validation(
            move |name| {
                let current = value.borrow();
                let current = current.as_ref().filter(|m| !m.disabled.get_val())?;
                Some((name.map(str::to_owned), Rc::new(current.state.files())))
            },
            |_, _| Ok(()),
            None,
        )
        .with_reset(move || {
            let state = reset.borrow().as_ref().map(|m| m.state.clone());
            if let Some(state) = state {
                state.clear();
            }
            Ok(())
        }))
    }
}
