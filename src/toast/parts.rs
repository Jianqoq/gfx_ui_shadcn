use super::{ToastHandle, store::Record};
use crate::{
    bindings::Bindings,
    button::{
        Button, ButtonEvents, ButtonProps, ButtonSize, ButtonStyle, ButtonVariant,
        ButtonVisualState, ControlColors,
    },
    native_alias::native_alias,
    owner::Owner,
    theme::{FONT_FAMILY, Theme, Tokens},
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text},
    hit_test::result::{BoxHitTestResult, HitTestEntry},
    ids::ElementId,
    interaction::spatial_index::ClipRegion,
    layout::StyleExt,
    lib::taffy::Display,
    macros::{WidgetTrace, component},
    prelude::*,
    semantics::SemanticRole,
    text::TextWeight,
    var::StateCell,
};
use std::rc::{Rc, Weak};

#[component(hierarchy:root {content})]
pub struct ToastContent<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: Rect,
    #[child]
    pub content: W,
}
impl<W: Widget + StyleExt + 'static> ToastContent<W> {
    pub fn configure(&mut self) {
        self.root
            .width(pct(100.0))
            .min_width(px(0.0))
            .pad(px(16.0))
            .flex_direction(flex_row())
            .align_items(align_center())
            .clip_children(true);
        self.content
            .width(pct(100.0))
            .min_width(px(0.0))
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(12.0));
    }
}

macro_rules! text_part {
    ($name:ident, $part:ident, $weight:ident, $color:ident, $role:ident) => {
        #[component(hierarchy:root,initialize:initialize)]
        pub struct $name {
            #[child]
            pub root: Text,
            #[default(Bindings::default())]
            bindings: Bindings,
            #[default(None)]
            owner: Option<Owner>,
        }
        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.owner = Some(Owner::new(ctx, self.root.as_ref(), stringify!($name))?);
                self.bindings.attach(ctx, self.id())
            }
            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
                toast: &ToastHandle,
            ) -> gfx_ui::errors::Result<()> {
                self.owner.as_ref().unwrap().validate(ctx)?;
                let (store, record) = toast.record()?;
                store.owner.validate(ctx)?;
                let id = self.id();
                let lease = CaptionLease {
                    record: Rc::downgrade(&record),
                    id,
                    slot: |record| &record.$part,
                };
                ctx.on_unmount(id, move |_| {
                    drop(lease);
                    Ok(())
                })?;
                record.$part.set(Some(id));
                self.bindings.clear();
                let entry = record.entry.clone();
                let text = self
                    .bindings
                    .value([entry.dependency()], move || entry.get_ref().$part.clone());
                let value = text.clone();
                let shown = self.bindings.cell([value.dependency()], move || {
                    !value.as_state().get_ref().is_empty()
                });
                let visible = shown.clone();
                let display = self.bindings.cell([visible.dependency()], move || {
                    if visible.get_val() {
                        Display::Flex
                    } else {
                        Display::None
                    }
                });
                let tokens = theme.tokens.clone();
                let color = self.bindings.value([tokens.dependency()], move || {
                    Brush::Solid(tokens.get_val().$color)
                });
                self.root
                    .text(text.clone())
                    .color(color)
                    .family(FONT_FAMILY)
                    .font_size(14.0)
                    .line_height(20.0)
                    .weight(TextWeight::$weight)
                    .min_width(px(0.0))
                    .visible(&shown)
                    .display(&display)
                    .semantic_role(SemanticRole::$role);
                Ok(())
            }
        }
    };
}
text_part!(ToastTitle, title, MEDIUM, popover_foreground, Heading);
text_part!(
    ToastDescription,
    description,
    NORMAL,
    muted_foreground,
    Paragraph
);

struct CaptionLease {
    record: Weak<Record>,
    id: ElementId,
    slot: fn(&Record) -> &std::cell::Cell<Option<ElementId>>,
}
impl Drop for CaptionLease {
    fn drop(&mut self) {
        if let Some(record) = self.record.upgrade() {
            let slot = (self.slot)(&record);
            if slot.get() == Some(self.id) {
                slot.set(None);
            }
        }
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct ToastAction {
    #[child]
    pub root: Button,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl ToastAction {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        toast: &ToastHandle,
    ) -> gfx_ui::errors::Result<()> {
        let (_, record) = toast.record()?;
        toast.ignore_swipe(ctx, self)?;
        self.bindings.clear();
        let entry = record.entry.clone();
        let label = self.bindings.value([entry.dependency()], move || {
            entry.get_ref().action_label.clone().unwrap_or_default()
        });
        let entry = record.entry.clone();
        let visible = self.bindings.cell([entry.dependency()], move || {
            entry.get_ref().action_label.is_some()
        });
        let entry = record.entry.clone();
        let disabled = self.bindings.cell([entry.dependency()], move || {
            entry.get_ref().action_disabled
        });
        let shown = visible.clone();
        let display = self.bindings.cell([shown.dependency()], move || {
            if shown.get_val() {
                Display::Flex
            } else {
                Display::None
            }
        });
        let target = toast.clone();
        self.root.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Action",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                disabled: Some(disabled.as_state()),
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                if let Ok((_, record)) = target.record()
                    && record.interactive()
                    && let Some(action) = record.action().filter(|action| !action.disabled)
                {
                    (action.on_activate)()?;
                }
                Ok(())
            }),
        )?;
        self.root
            .root
            .display(&display)
            .visible(&visible)
            .flex_shrink(0.0)
            .accessible_name(gfx_ui::semantics::SemanticText::computed({
                let label = label.clone();
                move || label.as_state().get_ref().clone()
            }));
        self.root.label.text(label);
        Ok(())
    }
}

const CLOSE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="m18 6-12 12M6 6l12 12"/></svg>"#;

struct CloseStyle(StateCell<Tokens>);
impl ButtonStyle for CloseStyle {
    fn colors(&self, state: ButtonVisualState, mut colors: ControlColors) -> ControlColors {
        let tokens = self.0.get_val();
        colors.foreground = if state.hovered {
            tokens.foreground
        } else {
            tokens.muted_foreground
        };
        colors
    }
}

#[derive(WidgetTrace)]
pub struct ToastClose {
    #[widget_trace]
    inner: Box<Button>,
}
fn build_close(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<ToastClose>> {
    Ok(Box::new(ToastClose {
        inner: Button::build(ctx)?,
    }))
}
fn prepare_close(
    this: &mut ToastClose,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    this.inner.before_compute_layout(ctx, visible)
}
fn hit_close(
    this: &ToastClose,
    out: &mut BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    if this.inner.hit_test(out, point, clip)? {
        return Ok(true);
    }
    let button = this.inner.root.as_ref();
    let base = button.get_base();
    if !button.can_target_pointer_at(out, point)
        || clip.is_some_and(|clip| !clip.region.contains_point(point.0, point.1))
    {
        return Ok(false);
    }
    let Some(inverse) = base.inverse_world_transform() else {
        return Ok(false);
    };
    let local =
        inverse * gfx_ui::lib::peniko::kurbo::Point::new(f64::from(point.0), f64::from(point.1));
    let (width, height) = base.get_size();
    if local.x < -8.0
        || local.x > f64::from(width) + 8.0
        || local.y < -8.0
        || local.y > f64::from(height) + 8.0
    {
        return Ok(false);
    }
    // CSS extends the button's own hit area. Keeping one native target preserves hover,
    // focus and semantic activation instead of putting another control over its center.
    out.add_for_input(
        HitTestEntry {
            target: button.id(),
            position: point,
            cursor: base.get_cursor(),
        },
        base.is_enabled(),
    );
    Ok(true)
}
native_alias!([] ToastClose => Button, build:build_close, before:prepare_close, hit:hit_close);

impl ToastClose {
    pub fn button_mut(&mut self) -> &mut Button {
        self.inner.as_mut()
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        toast: &ToastHandle,
    ) -> gfx_ui::errors::Result<()> {
        toast.ignore_swipe(ctx, self)?;
        let target = toast.clone();
        self.inner.configure_with_style(
            ctx,
            theme,
            ButtonProps {
                accessible_name: Some("Close toast"),
                leading_icon: Some(CLOSE),
                size: ButtonSize::IconSm,
                variant: ButtonVariant::Ghost,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                if let Ok((store, record)) = target.record() {
                    store.close(&record, None);
                }
                Ok(())
            }),
            CloseStyle(theme.tokens.clone()),
        )?;
        self.inner.root.flex_shrink(0.0);
        Ok(())
    }
}
