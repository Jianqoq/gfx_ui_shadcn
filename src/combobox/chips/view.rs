use super::context::{ComboboxChipsContext, Inner};
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider},
    input_group_context::{Kind, Part, Scope},
    style::{ControlColors, Style},
    theme::{FONT_FAMILY, Mode, Theme, Tokens, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    macros::WidgetTrace,
    prelude::*,
    props::{BorderRadius, BorderWidths, RectShadow},
    scene::scene_ctx::SceneCtx,
    semantics::SemanticRole,
    var::State,
};
use std::rc::Rc;
#[derive(WidgetTrace)]
pub struct ComboboxChips<T: Clone + PartialEq + 'static = String> {
    #[widget_trace]
    inner: Box<DynChildren>,
    state: Rc<Inner<T>>,
    part: Part,
    data: Provider,
    bindings: Bindings,
}
impl<T: Clone + PartialEq + 'static> ComboboxChips<T> {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let inner = DynChildren::build(ctx)?;
        let state = Inner::new(ctx, inner.as_ref())?;
        let part = Part::new(ctx, inner.as_ref(), Kind::Group)?;
        let data = Provider::new(ctx, inner.as_ref())?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        Ok(Box::new(Self {
            inner,
            state,
            part,
            data,
            bindings,
        }))
    }
    pub fn context(&self) -> ComboboxChipsContext<T> {
        self.state.context()
    }
    pub fn body_mut(&mut self) -> &mut DynChildren {
        &mut self.inner
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        root: &crate::combobox::ComboboxContext<T>,
    ) -> gfx_ui::errors::Result<()> {
        self.state.owner.validate(ctx)?;
        root.model()?.validate_part(ctx, self.inner.as_ref())?;
        self.state.bind(ctx, root)?;
        self.bindings.clear();
        self.part.bindings.clear();
        self.inner.drop_events(ctx)?;
        self.part
            .bind_scope_source(&gfx_ui::var::StateCell::new(Scope::default()));
        self.data.bind(
            ctx,
            &State::new(Attributes::default().with("slot", "combobox-chips")),
        )?;
        let model = root.model()?;
        let open = model.config()?.state.open;
        let context = self.context();
        self.bindings.watch(&open, move |open| {
            if open && let Ok(inner) = context.inner() {
                inner.highlighted.set(None);
            }
        });
        let selected = model.0.view.has_value.clone();
        let multiple = model.0.view.multiple.clone();
        let semantics = self.inner.semantics_handle();
        self.bindings.watch(&selected, {
            let multiple = multiple.clone();
            move |selected| {
                semantics.set_role(if selected && multiple.get_val() {
                    SemanticRole::Toolbar
                } else {
                    SemanticRole::Generic
                });
            }
        });
        let semantics = self.inner.semantics_handle();
        self.bindings.watch(&multiple, {
            let selected = selected.clone();
            move |multiple| {
                semantics.set_role(if multiple && selected.get_val() {
                    SemanticRole::Toolbar
                } else {
                    SemanticRole::Generic
                });
            }
        });
        self.inner
            .width(pct(100.))
            .min_width(px(0.))
            .height(gfx_ui::lib::taffy::Dimension::auto())
            .flex_direction(flex_row())
            .flex_wrap(gfx_ui::lib::taffy::FlexWrap::Wrap)
            .align_items(align_center());
        let style = theme.style.clone();
        self.inner
            .min_height(&self.bindings.cell([style.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentageAuto::length(
                    if style.get_val() == Style::Nova {
                        32.
                    } else {
                        36.
                    },
                )
            }));
        let style = theme.style.clone();
        let gap = self.bindings.cell([style.dependency()], move || {
            gfx_ui::lib::taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                4.
            } else {
                6.
            })
        });
        self.inner.gap(&gap).pad_top(&gap).pad_bottom(&gap);
        let style = theme.style.clone();
        let has = self.state.has_slot.clone();
        let horizontal = self
            .bindings
            .cell([style.dependency(), has.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(if has.get_val() {
                    if style.get_val() == Style::Nova {
                        4.
                    } else {
                        6.
                    }
                } else {
                    10.
                })
            });
        self.inner.pad_left(&horizontal).pad_right(&horizontal);
        let facts = self.part.facts();
        let tokens = theme.tokens.clone();
        let colors = self
            .bindings
            .cell([facts.dependency(), tokens.dependency()], move || {
                palette(
                    tokens.get_val(),
                    facts.get_val().focus_within,
                    facts.get_val().invalid,
                )
            });
        let color = colors.clone();
        self.inner
            .surface_mut()
            .color(self.bindings.value([color.dependency()], move || {
                Brush::Solid(color.get_val().background)
            }));
        let color = colors.clone();
        self.inner
            .surface_mut()
            .border_widths(BorderWidths::all(1.))
            .border_color(self.bindings.value([color.dependency()], move || {
                Brush::Solid(color.get_val().border)
            }));
        let color = colors.clone();
        self.inner.surface_mut().ring(
            3.,
            self.bindings.value([color.dependency()], move || {
                Brush::Solid(color.get_val().ring)
            }),
        );
        let tokens = theme.tokens.clone();
        let style = theme.style.clone();
        self.inner.surface_mut().border_radius(&self.bindings.cell(
            [tokens.dependency(), style.dependency()],
            move || {
                BorderRadius::all(
                    (tokens.get_val().radius
                        - if style.get_val() == Style::Nova {
                            0.
                        } else {
                            2.
                        })
                    .max(0.),
                )
            },
        ));
        let style = theme.style.clone();
        self.inner.surface_mut().shadow(
            &self.bindings.cell([style.dependency()], move || {
                RectShadow::new(0., 1., 2.)
                    .outer()
                    .strength(if style.get_val() == Style::Vega {
                        1.
                    } else {
                        0.
                    })
            }),
            Color::rgba(0, 0, 0, 0.05),
        );
        let tokens = theme.tokens.clone();
        ctx.provide_default_text_style(
            self.id(),
            self.bindings
                .value([tokens.dependency()], move || gfx_ui::text::TextStyle {
                    family: Some(FONT_FAMILY),
                    font_size: Some(14.),
                    line_height: Some(20.0.into()),
                    color: Some(Brush::Solid(tokens.get_val().foreground)),
                    ..Default::default()
                }),
        )?;
        let context = self.context();
        self.inner
            .on_mouse_down(ctx, gfx_ui::input::MouseButton::Left, move |event| {
                let model = context.root()?.model()?;
                let state = model.config()?.state;
                if state.available() {
                    if let Some(id) = model.0.input.get() {
                        event.request_focus_with_visibility(id, false);
                    }
                    if state.open_on_input_click.get_val() {
                        model.request_open(
                            true,
                            crate::combobox::ComboboxChangeReason::InputPress,
                            None,
                        )?;
                    }
                }
                Ok(())
            });
        Ok(())
    }
    fn before(&mut self, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
        if self.state.root().is_ok() {
            self.state.prepare(ctx)?;
        }
        self.part.prepare(ctx)?;
        self.inner.before_compute_layout(ctx, visible)
    }
    fn after(&mut self, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
        if self.state.root().is_ok()
            && let Some(Some(target)) = self.context().resolve_focus(ctx.focused_element())?
        {
            ctx.request_focus(target, true);
        }
        Ok(false)
    }
    fn hit(
        &self,
        out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        p: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.hit_test(out, p, clip)
    }
}
fn palette(tokens: Tokens, focused: bool, invalid: bool) -> ControlColors {
    let dark = tokens.mode == Mode::Dark;
    ControlColors {
        background: if dark {
            alpha(tokens.input, 0.3)
        } else {
            Color::TRANSPARENT
        },
        foreground: tokens.foreground,
        border: if invalid {
            alpha(tokens.destructive, if dark { 0.5 } else { 1. })
        } else if focused {
            tokens.ring
        } else {
            tokens.input
        },
        ring: if invalid {
            alpha(tokens.destructive, if dark { 0.4 } else { 0.2 })
        } else if focused {
            alpha(tokens.ring, 0.5)
        } else {
            Color::TRANSPARENT
        },
    }
}
crate::native_alias::native_alias!([<T:Clone+PartialEq+'static>]ComboboxChips<T> => DynChildren,build:Self::construct,before:Self::before,hit:Self::hit,after:Self::after);
