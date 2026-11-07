use super::{
    QuestionnaireAnswerSnapshot, QuestionnaireChoiceHandler, QuestionnaireItemContext,
    answer::{Answer, Value},
    model::keyboard,
};
use crate::{
    bindings::Bindings,
    interaction::Control,
    motion,
    owner::Owner,
    style::{ControlColors, Style},
    theme::{FONT_FAMILY, Mode, Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Svg, SvgDocument, Text},
    ids::ElementId,
    input::CursorIcon,
    interaction::ActivationKeys,
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{Display, LengthPercentage},
    },
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths, RectShadow},
    semantics::{SemanticRole, SemanticTargets},
    text::{Family, TextWeight},
    var::StateCell,
};
use std::{
    cell::RefCell,
    collections::HashMap,
    rc::{Rc, Weak},
};

const CHECK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m20 6-11 11-5-5"/></svg>"#;

#[derive(Clone, Default)]
pub struct QuestionnaireChoiceProps<'a> {
    pub value: &'a str,
    pub label: &'a str,
    pub accessible_name: Option<&'a str>,
    pub checked: Option<&'a StateCell<bool>>,
    pub default_checked: bool,
    pub disabled: Option<&'a StateCell<bool>>,
    pub on_change: Option<QuestionnaireChoiceHandler>,
}

struct DescriptionScope {
    owner: Owner,
    members: RefCell<HashMap<ElementId, Weak<()>>>,
    present: StateCell<bool>,
}
struct DescriptionLease(Weak<DescriptionScope>, ElementId, Rc<()>);
impl Drop for DescriptionLease {
    fn drop(&mut self) {
        if let Some(scope) = self.0.upgrade() {
            let owns = scope
                .members
                .borrow()
                .get(&self.1)
                .is_some_and(|token| token.ptr_eq(&Rc::downgrade(&self.2)));
            if owns {
                scope.members.borrow_mut().remove(&self.1);
                scope
                    .present
                    .set_if_changed(!scope.members.borrow().is_empty());
            }
        }
    }
}
#[derive(Clone)]
pub struct QuestionnaireChoiceContext(Weak<DescriptionScope>);
impl QuestionnaireChoiceContext {
    pub(super) fn register(
        &self,
        ctx: &mut BuildContext,
        id: ElementId,
    ) -> gfx_ui::errors::Result<()> {
        let scope = self
            .0
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("QuestionnaireChoice has retired"))?;
        scope.owner.validate(ctx)?;
        let token = Rc::new(());
        let lease = DescriptionLease(self.0.clone(), id, token.clone());
        ctx.on_unmount(id, move |_| {
            drop(lease);
            Ok(())
        })?;
        scope.members.borrow_mut().insert(id, Rc::downgrade(&token));
        scope.present.set_if_changed(true);
        Ok(())
    }
}

#[component(hierarchy:root {surface {indicator {dot check} content {label details} keycap {shortcut}} ring},initialize:initialize,prepare:prepare)]
pub struct QuestionnaireChoice {
    #[child]
    pub root: Rect,
    #[child]
    #[opacity]
    pub surface: Rect,
    #[child]
    pub indicator: Rect,
    #[child]
    dot: Rect,
    #[child]
    check: Svg,
    #[child]
    content: Rect,
    #[child]
    pub label: Text,
    #[child]
    pub details: DynChildren,
    #[child]
    keycap: Rect,
    #[child]
    shortcut: Text,
    #[child]
    #[overlay]
    ring: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(Control::default())]
    control: Control,
    #[default(None)]
    descriptions: Option<Rc<DescriptionScope>>,
    #[default(None)]
    details_generation: Option<u64>,
    #[default(StateCell::new(false))]
    has_details: StateCell<bool>,
    #[default(None)]
    answer: Option<Rc<Answer>>,
}
impl QuestionnaireChoice {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.ring
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        self.descriptions = Some(Rc::new(DescriptionScope {
            owner: Owner::new(ctx, self.root.as_ref(), "QuestionnaireChoice")?,
            members: RefCell::default(),
            present: StateCell::new(false),
        }));
        for decoration in [
            self.indicator.semantics_handle(),
            self.dot.semantics_handle(),
            self.check.semantics_handle(),
            self.ring.semantics_handle(),
            self.keycap.semantics_handle(),
            self.shortcut.semantics_handle(),
            self.label.semantics_handle(),
        ] {
            decoration.set_excluded(true);
        }
        self.bindings.attach(ctx, self.id())
    }
    fn prepare(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        let generation = ctx.tree.structure_generation();
        if self.details_generation != Some(generation) {
            self.has_details
                .set_if_changed(!ctx.tree.children(self.details.id())?.is_empty());
            self.details_generation = Some(generation);
        }
        Ok(())
    }
    pub fn context(&self) -> QuestionnaireChoiceContext {
        QuestionnaireChoiceContext(Rc::downgrade(self.descriptions.as_ref().unwrap()))
    }
    pub fn snapshot(&self) -> Option<QuestionnaireAnswerSnapshot> {
        self.answer.as_ref().map(|answer| answer.view.get_val())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        question: &QuestionnaireItemContext,
        props: QuestionnaireChoiceProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let name = props.accessible_name.unwrap_or(props.label);
        if name.trim().is_empty() {
            return Err(anyhow::anyhow!("QuestionnaireChoice requires an accessible name").into());
        }
        let item = question.item()?;
        item.owner.validate(ctx)?;
        self.descriptions.as_ref().unwrap().owner.validate(ctx)?;
        let model = item
            .model
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Questionnaire has retired"))?;
        let icon = SvgDocument::parse(CHECK, theme.tokens.get_val().primary_foreground)?;
        let answer = Answer::new(
            &item,
            self.id(),
            props.disabled.cloned().unwrap_or_default(),
            Value::Choice {
                value: props.value.to_owned(),
                checked: props.checked.cloned(),
                default_checked: props.default_checked,
                on_change: props.on_change,
            },
        );
        item.register(ctx, &answer)?;
        if let Some(previous) = self.answer.replace(answer.clone()) {
            previous.retire();
        }
        self.root.drop_events(ctx)?;
        self.root.drop_animations(ctx)?;
        self.bindings.clear();
        let view = &answer.view;
        let fact = |get: fn(QuestionnaireAnswerSnapshot) -> bool| {
            let view = view.clone();
            self.bindings
                .cell([view.dependency()], move || get(view.get_val()))
        };
        let disabled = fact(|view| view.disabled);
        let selected = fact(|view| view.selected);
        let invalid = fact(|view| view.invalid);
        let multiple = fact(|view| view.multiple);
        let dot = fact(|view| view.selected && !view.multiple);
        let check = fact(|view| view.selected && view.multiple);
        let description = item.descriptions.clone();
        self.root
            .color(Color::TRANSPARENT)
            .width(pct(100.0))
            .min_width(px(0.0))
            .min_height(px(44.0))
            .accessible_name(name)
            .semantic_checked(&selected)
            .semantic_required(&answer.required)
            .semantic_invalid(&invalid)
            .semantic_disabled(&disabled)
            .semantic_described_by(SemanticTargets::computed(move || {
                description.get_ref().clone()
            }));
        self.root.cursor_icon(CursorIcon::Pointer);
        let semantics = self.root.semantics_handle();
        self.bindings.watch(multiple.as_state(), move |multiple| {
            semantics.set_role(if multiple {
                SemanticRole::Checkbox
            } else {
                SemanticRole::RadioButton
            });
        });
        self.control.install_with_keys(
            self.root.as_mut(),
            ctx,
            &self.bindings,
            disabled.as_state(),
            ActivationKeys::Space,
        );
        let focus = self.root.interaction_handle();
        focus.set_focus_target(true);
        self.bindings
            .watch(&answer.tab_stop, move |stop| focus.set_tab_stop(stop));
        let action = Rc::downgrade(&answer);
        self.root.on_activated(ctx, move |_| {
            if let Some(answer) = action.upgrade() {
                answer.activate()?;
            }
            Ok(())
        });
        keyboard::install(self.root.as_mut(), ctx, &model, false);

        let tokens = theme.tokens.clone();
        let style = theme.style.clone();
        let radius = self
            .bindings
            .cell([tokens.dependency(), style.dependency()], move || {
                if style.get_val() == Style::Nova {
                    tokens.get_val().radius
                } else {
                    (tokens.get_val().radius - 2.0).max(0.0)
                }
            });
        let r = radius.clone();
        let border_radius = self
            .bindings
            .cell([r.dependency()], move || BorderRadius::all(r.get_val()));
        let r = radius.clone();
        let ring_radius = self.bindings.cell([r.dependency()], move || {
            BorderRadius::all(r.get_val() + 3.0)
        });
        let s = theme.style.clone();
        let spacing = |nova, vega| {
            let s = s.clone();
            self.bindings.cell([s.dependency()], move || {
                LengthPercentage::length(if s.get_val() == Style::Nova {
                    nova
                } else {
                    vega
                })
            })
        };
        let horizontal = spacing(12.0, 16.0);
        let vertical = spacing(10.0, 14.0);
        let row_gap = spacing(10.0, 12.0);
        let content_gap = spacing(2.0, 4.0);
        let flag = disabled.clone();
        let opacity =
            self.bindings.cell(
                [flag.dependency()],
                move || if flag.get_val() { 0.5 } else { 1.0 },
            );
        let tokens = theme.tokens.clone();
        let interaction = self.control.state.clone();
        let answer_view = view.clone();
        let palette = self.bindings.cell(
            [
                tokens.dependency(),
                interaction.dependency(),
                answer_view.dependency(),
            ],
            move || {
                let t = tokens.get_val();
                let state = interaction.get_val();
                let view = answer_view.get_val();
                ControlColors {
                    background: if view.selected {
                        t.muted
                    } else if state.hovered && !view.disabled {
                        alpha(t.muted, 0.5)
                    } else if t.mode == Mode::Dark {
                        alpha(t.input, 0.2)
                    } else {
                        Color::TRANSPARENT
                    },
                    foreground: t.foreground,
                    border: if state.focused {
                        t.ring
                    } else if view.invalid {
                        t.destructive
                    } else if view.selected {
                        alpha(t.primary, 0.4)
                    } else {
                        t.input
                    },
                    ring: if state.focused {
                        alpha(t.ring, 0.5)
                    } else {
                        Color::TRANSPARENT
                    },
                }
            },
        );
        let colors = motion::bind(
            ctx,
            self.id(),
            &self.bindings,
            palette.as_state(),
            &theme.motion,
        );
        let color = |get: fn(ControlColors) -> Color| {
            let colors = colors.clone();
            self.bindings.value([colors.dependency()], move || {
                Brush::Solid(get(colors.get_val()))
            })
        };
        let tokens = theme.tokens.clone();
        let token = |get: fn(crate::theme::Tokens) -> Color| {
            let tokens = tokens.clone();
            self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(get(tokens.get_val()))
            })
        };
        self.surface
            .width(pct(100.0))
            .min_height(px(44.0))
            .flex_direction(flex_row())
            .align_items(align_start())
            .gap(&row_gap)
            .pad_left(&horizontal)
            .pad_right(&horizontal)
            .pad_top(&vertical)
            .pad_bottom(&vertical)
            .border_widths(BorderWidths::all(1.0))
            .border_radius(&border_radius)
            .opacity(&opacity)
            .color(color(|c| c.background))
            .border_color(color(|c| c.border));
        let style = theme.style.clone();
        let shadow = self.bindings.cell([style.dependency()], move || {
            RectShadow::new(0.0, 1.0, 1.0)
                .outer()
                .strength(if style.get_val() == Style::Vega {
                    1.0
                } else {
                    0.0
                })
        });
        self.surface.shadow(&shadow, alpha(Color::BLACK, 0.05));
        let p = palette.clone();
        self.ring
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset_left(px(-3.0))
            .inset_top(px(-3.0))
            .inset_right(px(-3.0))
            .inset_bottom(px(-3.0))
            .border_widths(BorderWidths::all(3.0))
            .border_radius(&ring_radius)
            .border_color(
                self.bindings
                    .value([p.dependency()], move || Brush::Solid(p.get_val().ring)),
            );
        self.content
            .flex_direction(flex_column())
            .gap(&content_gap)
            .min_width(px(0.0))
            .flex_grow(1.0);
        self.label
            .display(if props.label.is_empty() {
                Display::None
            } else {
                Display::Flex
            })
            .text(props.label.to_owned())
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(19.25)
            .color(color(|c| c.foreground));
        let present = self.has_details.clone();
        self.details
            .flex_direction(flex_column())
            .gap(&content_gap)
            .display(&self.bindings.cell([present.dependency()], move || {
                if present.get_val() {
                    Display::Flex
                } else {
                    Display::None
                }
            }));
        let present = self.descriptions.as_ref().unwrap().present.clone();
        let shift = self.bindings.cell([present.dependency()], move || {
            Affine::translate((0.0, if present.get_val() { 2.0 } else { 1.8 }))
        });
        let multi = multiple.clone();
        let r = self.bindings.cell([multi.dependency()], move || {
            BorderRadius::all(if multi.get_val() { 4.0 } else { 8.0 })
        });
        let t = theme.tokens.clone();
        let sel = selected.clone();
        let fill = self
            .bindings
            .value([t.dependency(), sel.dependency()], move || {
                let t = t.get_val();
                Brush::Solid(if sel.get_val() {
                    t.primary
                } else if t.mode == Mode::Dark {
                    alpha(t.input, 0.3)
                } else {
                    Color::TRANSPARENT
                })
            });
        let t = theme.tokens.clone();
        let sel = selected.clone();
        let border = self
            .bindings
            .value([t.dependency(), sel.dependency()], move || {
                let t = t.get_val();
                Brush::Solid(if sel.get_val() { t.primary } else { t.input })
            });
        self.indicator
            .width(px(16.0))
            .height(px(16.0))
            .flex_shrink(0.0)
            .align_items(align_center())
            .justify_content(justify_center())
            .translate(&shift)
            .border_widths(BorderWidths::all(1.0))
            .border_radius(&r)
            .border_color(border)
            .color(fill);
        self.dot
            .width(px(8.0))
            .height(px(8.0))
            .border_radius(BorderRadius::all(4.0))
            .color(token(|t| t.primary_foreground))
            .visible(&dot);
        self.check
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(px(14.0))
            .height(px(14.0))
            .document(icon)
            .visible(&check);
        let t = theme.tokens.clone();
        self.check.current_color(
            &self
                .bindings
                .cell([t.dependency()], move || t.get_val().primary_foreground),
        );
        let keys = view.clone();
        let key_display = self.bindings.cell([keys.dependency()], move || {
            if keys.get_val().shortcut.is_some() {
                Display::Flex
            } else {
                Display::None
            }
        });
        let keys = view.clone();
        let key_text = self.bindings.value([keys.dependency()], move || {
            keys.get_val()
                .shortcut
                .map(|key| key.to_string())
                .unwrap_or_default()
        });
        self.keycap
            .width(px(20.0))
            .height(px(20.0))
            .flex_shrink(0.0)
            .min_width(px(20.0))
            .display(&key_display)
            .translate(&shift)
            .align_items(align_center())
            .justify_content(justify_center())
            .border_widths(BorderWidths::all(1.0))
            .border_radius(BorderRadius::all(8.0))
            .border_color(token(|t| t.input))
            .color(token(|t| t.background))
            .shadow(&shadow, alpha(Color::BLACK, 0.05));
        self.shortcut
            .text(key_text)
            .family(Family::Monospace)
            .font_size(10.0)
            .line_height(10.0)
            .weight(TextWeight::MEDIUM)
            .color(token(|t| t.muted_foreground));
        Ok(())
    }
}
