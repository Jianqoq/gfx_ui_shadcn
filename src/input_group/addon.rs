//! An addon is a non-tabbable group, not a second editable or a button.
use super::InputGroupAlign;
use crate::input_group_context::{Kind, Part, Scope};
use crate::{
    data::{Attributes, Provider},
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    style::Style,
    theme::Theme,
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::DynChildren,
    input::{CursorIcon, MouseButton},
    interaction::component_event::Clicked,
    layout::StyleExt,
    lib::taffy,
    macros::component,
    prelude::*,
    props::BorderWidths,
    scene::event_ctx::EventCtx,
    semantics::SemanticRole,
    text::{TextStyle, TextWeight},
    var::StateCell,
};
use std::rc::Rc;
#[derive(Clone, Copy, Default)]
pub struct InputGroupAddonProps<'a> {
    pub align: InputGroupAlign,
    pub align_source: Option<&'a StateCell<InputGroupAlign>>,
    /// Source border-b/block-start or border-t/block-end class; controls the corresponding padding.
    pub border: bool,
}
pub type InputGroupAddonClickHandler = Rc<dyn Fn(&mut EventCtx<Clicked>) -> anyhow::Result<()>>;
#[derive(Clone, Default)]
pub struct InputGroupAddonEvents {
    /// Like the source's final props spread, a caller click handler replaces default input focusing.
    pub on_click: Option<InputGroupAddonClickHandler>,
}
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct InputGroupAddon {
    #[child]
    #[opacity]
    pub root: DynChildren,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    data: Option<Provider>,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
}
impl InputGroupAddon {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let mut part = Part::new(ctx, self.root.as_ref(), Kind::Addon)?;
        part.verify_layout_inputs(ctx)?;
        self.part = Some(part);
        self.data = Some(Provider::new(ctx, self.root.as_ref())?);
        self.direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)?;
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: InputGroupAddonProps<'_>,
        events: InputGroupAddonEvents,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        // Retire this part's hooks, not the handlers of caller-owned runtime children.
        // DynChildren::drop_events recursively clears those retained controls as well.
        ctx.remove_events(self.id())?;
        part.bindings.clear();
        let b = &part.bindings;
        let tokens = theme.tokens.clone();
        let scope = b.cell([tokens.dependency()], move || Scope {
            addon_key_radius: Some((tokens.get_val().radius - 5.0).max(0.0)),
            ..Default::default()
        });
        part.bind_scope_source(scope.as_state());
        let align = props
            .align_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.align));
        let a = align.clone();
        let attrs = b.value([a.dependency()], move || {
            Attributes::default()
                .with("slot", "input-group-addon")
                .with("align", a.get_val().wire())
        });
        self.data.as_ref().unwrap().bind(ctx, attrs.as_state())?;
        let direction = self.direction.as_ref().unwrap();
        direction.prepare(ctx)?;
        self.root
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.0))
            .layout_direction(&direction.flow(b))
            .semantic_role(SemanticRole::Group);
        self.root.cursor_icon(CursorIcon::Text);
        let a = align.clone();
        self.root
            .layout_order(&b.cell([a.dependency()], move || match a.get_val() {
                InputGroupAlign::InlineStart | InputGroupAlign::BlockStart => i32::MIN,
                InputGroupAlign::InlineEnd | InputGroupAlign::BlockEnd => i32::MAX,
            }));
        let a = align.clone();
        self.root.width(&b.cell([a.dependency()], move || {
            if matches!(
                a.get_val(),
                InputGroupAlign::BlockStart | InputGroupAlign::BlockEnd
            ) {
                taffy::Dimension::percent(1.0)
            } else {
                taffy::Dimension::auto()
            }
        }));
        let a = align.clone();
        self.root
            .justify_content(&b.cell([a.dependency()], move || {
                if matches!(
                    a.get_val(),
                    InputGroupAlign::BlockStart | InputGroupAlign::BlockEnd
                ) {
                    justify_flex_start()
                } else {
                    justify_center()
                }
            }));
        for side in 0..4 {
            let a = align.clone();
            let border = props.border;
            let pad = b.cell([a.dependency()], move || {
                taffy::LengthPercentage::length(padding(a.get_val(), border)[side])
            });
            match side {
                0 => {
                    self.root.pad_left(&pad);
                }
                1 => {
                    self.root.pad_right(&pad);
                }
                2 => {
                    self.root.pad_top(&pad);
                }
                _ => {
                    self.root.pad_bottom(&pad);
                }
            }
        }
        let facts = part.facts();
        for left in [true, false] {
            let a = align.clone();
            let f = facts.clone();
            let style = theme.style.clone();
            let margin = b.cell(
                [a.dependency(), f.dependency(), style.dependency()],
                move || {
                    let aligned = if left {
                        a.get_val() == InputGroupAlign::InlineStart
                    } else {
                        a.get_val() == InputGroupAlign::InlineEnd
                    };
                    let f = f.get_val();
                    taffy::LengthPercentageAuto::length(if !aligned {
                        0.0
                    } else if f.direct_kbd {
                        // The installed stylesheet emits the kbd selector after the button selector.
                        -2.4
                    } else if f.direct_button {
                        if style.get_val() == Style::Nova {
                            -4.8
                        } else {
                            -4.0
                        }
                    } else {
                        0.0
                    })
                },
            );
            if left {
                self.root.margin_left(&margin);
            } else {
                self.root.margin_right(&margin);
            }
        }
        let f = facts.clone();
        self.root
            .surface_mut()
            .opacity(&b.cell([f.dependency()], move || {
                if f.get_val().group_disabled { 0.5 } else { 1.0 }
            }));
        let a = align;
        let border = props.border;
        self.root.surface_mut().border_widths(&b.cell(
            [a.dependency()],
            move || match a.get_val() {
                InputGroupAlign::BlockStart if border => BorderWidths::bottom(1.0),
                InputGroupAlign::BlockEnd if border => BorderWidths::top(1.0),
                _ => BorderWidths::all(0.0),
            },
        ));
        let t = theme.tokens.clone();
        self.root
            .surface_mut()
            .border_color(b.value([t.dependency()], move || Brush::Solid(t.get_val().border)));
        let t = theme.tokens.clone();
        ctx.provide_default_text_style(
            self.id(),
            b.value([t.dependency()], move || TextStyle {
                font_size: Some(14.0),
                line_height: Some(20.0.into()),
                weight: Some(TextWeight::MEDIUM),
                color: Some(Brush::Solid(t.get_val().muted_foreground)),
                ..Default::default()
            }),
        )?;
        if let Some(handler) = events.on_click {
            self.root
                .on_clicked(ctx, MouseButton::Left, move |e| handler(e));
        } else {
            let reading = part.reading();
            let id = self.id();
            self.root.on_clicked(ctx, MouseButton::Left, move |e| {
                let target = {
                    let ctx = e.build_context()?;
                    match ctx.tree.node(id)?.parent() {
                        Some(parent) => reading.first_descendant(&ctx, parent.id(), |entry| {
                            entry.kind == Kind::Control
                                && entry.scope.get().is_some_and(|s| !s.multiline)
                        })?,
                        None => None,
                    }
                };
                if let Some(target) = target {
                    e.request_focus_with_visibility(target, true);
                }
                Ok(())
            });
        }
        Ok(())
    }
}

fn padding(align: InputGroupAlign, border: bool) -> [f32; 4] {
    match align {
        InputGroupAlign::InlineStart => [8.0, 0.0, 6.0, 6.0],
        InputGroupAlign::InlineEnd => [0.0, 8.0, 6.0, 6.0],
        InputGroupAlign::BlockStart => [10.0, 10.0, 8.0, if border { 8.0 } else { 6.0 }],
        InputGroupAlign::BlockEnd => [10.0, 10.0, if border { 8.0 } else { 6.0 }, 8.0],
    }
}
