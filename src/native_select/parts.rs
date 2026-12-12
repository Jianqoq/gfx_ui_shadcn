//! The option and optgroup are real retained native parts, with native system Canvas colors.
use super::{
    CONTROL_PADDING_LEFT, CONTROL_PADDING_RIGHT, GROUP_LABEL_PADDING, GROUPED_INLINE_INDENT,
    NativeSelectContext, OPTION_INLINE_PADDING,
    model::{Group, Node},
};
use crate::{bindings::Bindings, owner::Owner};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text},
    layout::StyleExt,
    lib::taffy::{LengthPercentage, LengthPercentageAuto},
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    text::{TextStyle, TextWeight, TextWrap},
    var::StateCell,
};
#[derive(Clone, Copy, Default)]
pub struct NativeSelectOptionProps<'a> {
    pub text: &'a str,
    pub value: Option<&'a str>,
    pub label: Option<&'a str>,
    pub disabled: Option<&'a StateCell<bool>>,
    pub hidden: Option<&'a StateCell<bool>>,
    pub selected: Option<bool>,
    pub default_selected: Option<bool>,
}
impl<'a> NativeSelectOptionProps<'a> {
    pub fn new(value: &'a str, text: &'a str) -> Self {
        Self {
            text,
            value: Some(value),
            ..Default::default()
        }
    }
}
#[derive(Clone, Copy, Default)]
pub struct NativeSelectOptGroupProps<'a> {
    pub label: &'a str,
    pub disabled: Option<&'a StateCell<bool>>,
}
#[component(hierarchy:root {text},initialize:initialize,prepare:prepare_font_minimum)]
pub struct NativeSelectOption {
    #[child]
    pub root: Rect,
    #[child]
    pub text: Text,
    #[default(StateCell::new(LengthPercentageAuto::length(0.)))]
    font_minimum: StateCell<LengthPercentageAuto>,
    #[default(None)]
    owner: Option<Owner>,
    #[default(None)]
    node: Option<Node>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl NativeSelectOption {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Native Select Option")?);
        self.bindings.attach(ctx, self.id())?;
        self.root.min_height(&self.font_minimum);
        Ok(())
    }
    fn prepare_font_minimum(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.text.resolve_inherited_style(ctx)?;
        // Inline options use 1.2em; the separate popup overrides it with a 24px target.
        self.font_minimum
            .set_if_changed(LengthPercentageAuto::length(
                if self
                    .node
                    .as_ref()
                    .map(|n| n.model().map(|m| m.view().multiple.get_val()))
                    .transpose()?
                    .unwrap_or(true)
                {
                    self.text.get_font_size() * 1.2
                } else {
                    super::POPUP_OPTION_MIN_HEIGHT
                },
            ));
        Ok(())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        context: &NativeSelectContext,
        props: NativeSelectOptionProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let model = context.model()?;
        model.validate(ctx)?;
        self.root.drop_events(ctx)?;
        self.bindings.clear();
        let node = if let Some(old) = self.node.take() {
            if old.reconfigure(&model, props)? {
                old
            } else {
                old.retire();
                Node::new(ctx, self.root.as_mut(), &model, props)?
            }
        } else {
            Node::new(ctx, self.root.as_mut(), &model, props)?
        };
        let text = super::selection::normalize(
            props
                .label
                .filter(|s| !super::selection::normalize(s).is_empty())
                .unwrap_or(props.text),
        );
        let direction = model.view().direction;
        self.root
            .width(pct(100.))
            .min_width(px(0.))
            .flex_shrink(0.)
            .layout_direction(&direction)
            .accessible_name(text.clone())
            .activation_keys(gfx_ui::interaction::ActivationKeys::None);
        // The browser popup is a separate native list with accessible target padding, not
        // the owner's compact inline listbox. Switching modes keeps the same option parts.
        let role = self.root.semantics_handle();
        self.bindings
            .watch(&model.view().multiple, move |multiple| {
                role.set_role(if multiple {
                    SemanticRole::ListBoxOption
                } else {
                    SemanticRole::MenuListOption
                });
            });
        let multiple = model.view().multiple;
        let block = self.bindings.cell([multiple.dependency()], {
            let multiple = multiple.clone();
            move || {
                gfx_ui::lib::taffy::LengthPercentage::length(if multiple.get_val() {
                    0.
                } else {
                    super::POPUP_OPTION_BLOCK_PADDING
                })
            }
        });
        self.root.pad_top(&block).pad_bottom(&block);
        // Inline options occupy the full listbox width. Only the text of a grouped row
        // is indented. Padding the group itself cut both selection and cursor paint short.
        let group = node.group_id();
        let inset = |right: bool| {
            let multiple = multiple.clone();
            let direction = direction.clone();
            let group = group.clone();
            self.bindings.cell(
                [
                    multiple.dependency(),
                    direction.dependency(),
                    group.dependency(),
                ],
                move || {
                    let start = direction.get_val().is_rtl() == right;
                    let padding = if multiple.get_val() {
                        if start && group.get_val().is_some() {
                            GROUPED_INLINE_INDENT
                        } else {
                            0.
                        }
                    } else if !start {
                        OPTION_INLINE_PADDING
                    } else if right {
                        CONTROL_PADDING_RIGHT
                    } else {
                        CONTROL_PADDING_LEFT
                    };
                    LengthPercentage::length(padding)
                },
            )
        };
        self.root.pad_left(&inset(false)).pad_right(&inset(true));
        self.text.visible(!text.is_empty());
        self.text
            .text(text)
            .line_height_normal()
            .wrap(TextWrap::None);
        self.text.min_width(px(0.));
        let selected = node.selected();
        let disabled = node.disabled();
        self.root.semantic_selected(&selected);
        self.root.semantic_disabled(&disabled);
        let highlighted = node.highlighted();
        let view = model.view();
        let colors = self.bindings.cell(
            [
                selected.dependency(),
                highlighted.dependency(),
                view.multiple.dependency(),
                view.focused.dependency(),
                disabled.dependency(),
            ],
            move || {
                // Inline Canvas/CanvasText overrides the popup's inactive and disabled
                // palette. Only focused selected rows take the Windows selection colors.
                let focused = view.focused.get_val();
                let disabled = disabled.get_val();
                let highlight = Color::rgb(25, 103, 210);
                if view.multiple.get_val() {
                    if focused && selected.get_val() {
                        (
                            if disabled {
                                Color::rgb(200, 200, 200)
                            } else {
                                highlight
                            },
                            Color::WHITE,
                        )
                    } else {
                        (Color::WHITE, Color::BLACK)
                    }
                } else {
                    let active = highlighted.get_val();
                    let background = if !active {
                        Color::WHITE
                    } else if focused {
                        highlight
                    } else {
                        Color::rgb(206, 206, 206)
                    };
                    let text = if disabled {
                        Color::rgb(128, 128, 128)
                    } else if active && focused {
                        Color::WHITE
                    } else {
                        Color::BLACK
                    };
                    (background, text)
                }
            },
        );
        let background = colors.clone();
        self.root
            .color(self.bindings.value([background.dependency()], move || {
                Brush::Solid(background.get_val().0)
            }));
        ctx.provide_default_text_style(
            self.id(),
            self.bindings
                .value([colors.dependency()], move || TextStyle {
                    color: Some(Brush::Solid(colors.get_val().1)),
                    ..Default::default()
                }),
        )?;
        self.root
            .visible(&self.bindings.cell([node.hidden().dependency()], {
                let hidden = node.hidden();
                move || !hidden.get_val()
            }));
        let n = node.clone();
        let version = node.version();
        self.root.on_hovered(ctx, move |_| {
            if let Some(model) = n.activation_model(version) {
                model.hover_option(n.id());
            }
            Ok(())
        });
        let n = node.clone();
        self.root.on_mouse_move(ctx, move |_| {
            if let Some(model) = n.activation_model(version) {
                model.hover_option(n.id());
            }
            Ok(())
        });
        let n = node.clone();
        self.root.on_activated_preserving_focus(ctx, move |e| {
            let Some(m) = n.activation_model(version) else {
                return Ok(());
            };
            if e.event.source
                == gfx_ui::interaction::component_event::ActivationSource::Accessibility
            {
                return m.choose_accessibility(n.id());
            }
            e.request_focus_with_visibility(m.owner(), false);
            let modifiers = match e.event.source {
                gfx_ui::interaction::component_event::ActivationSource::Pointer {
                    modifiers,
                    ..
                } => modifiers,
                _ => gfx_ui::input::ModifiersState::empty(),
            };
            m.choose(n.id(), modifiers.control_key(), modifiers.shift_key())
        });
        // HTML option SetFocus accepts the system request without changing DOM/input focus
        // or the popup's keyboard preview. Selection is its separate accessibility action.
        self.root.on_accessibility_focus_requested(ctx, |_| Ok(()));
        self.root
            .semantics_handle()
            .set_accessibility_activation_focus(model.owner());
        self.node = Some(node);
        Ok(())
    }
    pub fn set_selected(&self, value: bool) -> anyhow::Result<()> {
        self.node
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Native option is not configured"))?
            .set_selected(value)
    }
    pub fn set_default_selected(&self, value: bool) -> anyhow::Result<()> {
        self.node
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Native option is not configured"))?
            .set_default(value)
    }
}
impl Drop for NativeSelectOption {
    fn drop(&mut self) {
        self.bindings.clear();
        if let Some(node) = &self.node {
            node.retire();
        }
    }
}
#[component(hierarchy:root {label {heading} body},initialize:initialize,prepare:prepare_font_minimum)]
pub struct NativeSelectOptGroup<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: Rect,
    #[child]
    pub label: Rect,
    #[child]
    pub heading: Text,
    #[default(StateCell::new(LengthPercentageAuto::length(0.)))]
    font_minimum: StateCell<LengthPercentageAuto>,
    #[child]
    pub body: W,
    #[default(None)]
    owner: Option<Owner>,
    #[default(None)]
    group: Option<Group>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: Widget + StyleExt + 'static> NativeSelectOptGroup<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(
            ctx,
            self.root.as_ref(),
            "Native Select OptGroup",
        )?);
        self.bindings.attach(ctx, self.id())?;
        self.label.min_height(&self.font_minimum);
        Ok(())
    }
    fn prepare_font_minimum(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.heading.resolve_inherited_style(ctx)?;
        // The native anonymous label uses the same 1.2em content minimum plus 1px padding.
        self.font_minimum
            .set_if_changed(LengthPercentageAuto::length(
                self.heading.get_font_size() * 1.2 + 1.,
            ));
        Ok(())
    }
    pub fn body_mut(&mut self) -> &mut Box<W> {
        &mut self.body
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        context: &NativeSelectContext,
        props: NativeSelectOptGroupProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let model = context.model()?;
        model.validate(ctx)?;
        self.bindings.clear();
        if let Some(group) = self.group.take() {
            group.retire();
        }
        let group = Group::new(ctx, self.root.as_mut(), &model, props)?;
        let label = super::selection::normalize(props.label);
        let direction = model.view().direction;
        self.root
            .width(pct(100.))
            .flex_shrink(0.)
            .flex_direction(flex_column())
            .color(Color::WHITE)
            .semantic_role(SemanticRole::Group)
            .accessible_name(label.clone());
        self.root
            .semantics_handle()
            .set_logical_children(model.logical_children(Some(self.id())));
        self.heading.visible(!label.is_empty());
        self.heading
            .text(label)
            .weight(TextWeight::BOLD)
            .line_height_normal()
            .wrap(TextWrap::None);
        // Empty labels keep the native anonymous box minimum/padding, with no glyph line box.
        self.label
            .width(pct(100.))
            .flex_shrink(0.)
            .layout_direction(&direction)
            .pad_left(px(GROUP_LABEL_PADDING))
            .pad_right(px(GROUP_LABEL_PADDING))
            .pad_bottom(px(1.));
        self.body
            .width(pct(100.))
            .flex_direction(flex_column())
            .gap(px(0.));
        let multiple = model.view().multiple;
        let inset = |right: bool| {
            let multiple = multiple.clone();
            let direction = direction.clone();
            self.bindings
                .cell([multiple.dependency(), direction.dependency()], move || {
                    LengthPercentage::length(
                        if !multiple.get_val() && direction.get_val().is_rtl() == right {
                            16.
                        } else {
                            0.
                        },
                    )
                })
        };
        self.body.pad_left(&inset(false)).pad_right(&inset(true));
        ctx.provide_default_text_style(
            self.id(),
            self.bindings.value(
                [
                    group.disabled().dependency(),
                    model.view().multiple.dependency(),
                ],
                {
                    let disabled = group.disabled();
                    let multiple = model.view().multiple;
                    move || TextStyle {
                        color: Some(Brush::Solid(if disabled.get_val() && !multiple.get_val() {
                            Color::rgb(128, 128, 128)
                        } else {
                            Color::BLACK
                        })),
                        ..Default::default()
                    }
                },
            ),
        )?;
        self.group = Some(group);
        Ok(())
    }
}
impl<W: Widget + StyleExt + 'static> Drop for NativeSelectOptGroup<W> {
    fn drop(&mut self) {
        self.bindings.clear();
        if let Some(group) = &self.group {
            group.retire();
        }
    }
}
