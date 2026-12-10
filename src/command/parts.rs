//! Composable command rows and decorations over ordinary native widgets.
use super::{
    CommandContext, CommandSelectHandler,
    model::{Item, Kind, Part},
    score,
};
use crate::{
    bindings::Bindings,
    layout_direction::{LayoutDirection, LayoutDirectionReading, use_layout_direction},
    owner::Owner,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, DynSlot, Rect, Svg, Text},
    interaction::{ActivationKeys, component_event::ActivationSource},
    layout::StyleExt,
    lib::taffy::Display,
    macros::component,
    prelude::*,
    props::BorderRadius,
    semantics::{SemanticRole, SemanticTarget},
    text::{TextStyle, TextWeight},
    var::StateCell,
};

const CHECK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m20 6-11 11-5-5"/></svg>"#;

fn display(bindings: &Bindings, widget: &mut impl StyleExt, part: &Part) {
    let visible = part.visible.clone();
    widget
        .visible(&visible)
        .display(&bindings.cell([visible.dependency()], move || {
            if visible.get_val() {
                flex()
            } else {
                Display::None
            }
        }))
        .layout_order(&part.order);
}

#[derive(Clone, Copy, Default)]
pub struct CommandGroupProps<'a> {
    pub heading: &'a str,
    pub force_mount: Option<&'a StateCell<bool>>,
}

#[component(hierarchy:root {heading {title} body},initialize:initialize,prepare:prepare)]
pub struct CommandGroup<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: Rect,
    #[child]
    pub heading: Rect,
    #[child]
    pub title: Text,
    #[child]
    pub body: W,
    #[default(None)]
    owner: Option<Owner>,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: Widget + StyleExt + 'static> CommandGroup<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Command Group")?);
        self.direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())
    }
    fn prepare(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)
    }
    pub fn body_mut(&mut self) -> &mut W {
        &mut self.body
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        command: &CommandContext,
        props: CommandGroupProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let m = command.model()?;
        m.validate(ctx)?;
        self.bindings.clear();
        let id = self.id();
        let part = m.register(
            ctx,
            self.root.as_mut(),
            Kind::Group {
                heading: (!props.heading.is_empty()).then(|| self.heading.id()),
                force_mount: props.force_mount.cloned().unwrap_or_default(),
            },
            &self.bindings,
        )?;
        self.root
            .flex_direction(flex_column())
            .pad(px(4.))
            .clip_children(true)
            .semantic_role(SemanticRole::Group)
            .accessible_name(props.heading.to_owned());
        self.root
            .semantics_handle()
            .set_logical_children(m.children(id));
        display(&self.bindings, self.root.as_mut(), &part);
        self.body.width(pct(100.)).flex_direction(flex_column());
        let flow = self.direction.as_ref().unwrap().flow(&self.bindings);
        self.heading
            .layout_direction(&flow)
            .pad_left(px(8.))
            .pad_right(px(8.))
            .pad_top(px(6.))
            .pad_bottom(px(6.))
            .display(if props.heading.is_empty() {
                Display::None
            } else {
                flex()
            });
        self.title.exclude_from_semantics();
        let tokens = theme.tokens.clone();
        self.title
            .text(props.heading.to_owned())
            .family(FONT_FAMILY)
            .font_size(12.)
            .line_height(16.)
            .weight(TextWeight::MEDIUM)
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().muted_foreground)
            }));
        let tokens = theme.tokens.clone();
        ctx.provide_default_text_style(
            id,
            self.bindings
                .value([tokens.dependency()], move || TextStyle {
                    color: Some(Brush::Solid(tokens.get_val().foreground)),
                    ..Default::default()
                }),
        )?;
        Ok(())
    }
}

#[derive(Clone, Default)]
pub struct CommandItemProps<'a> {
    pub label: &'a str,
    /// Defaults to the label. Value and keywords trim the same whitespace as cmdk.
    pub value: Option<&'a str>,
    pub keywords: &'a [&'a str],
    pub disabled: Option<&'a StateCell<bool>>,
    /// Overrides the inherited group's force-mount policy, including explicit false.
    pub force_mount: Option<&'a StateCell<bool>>,
    pub checked: Option<&'a StateCell<bool>>,
    pub icon: Option<&'a str>,
    pub on_select: Option<CommandSelectHandler>,
}
impl<'a> CommandItemProps<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            ..Default::default()
        }
    }
}

#[component(hierarchy:root {icon content {label body} check},initialize:initialize,prepare:prepare)]
pub struct CommandItem<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    #[opacity]
    pub root: Rect,
    #[child]
    pub icon: Svg,
    #[child]
    pub content: Rect,
    #[child]
    pub label: Text,
    #[child]
    pub body: W,
    #[child]
    pub check: Svg,
    #[default(None)]
    owner: Option<Owner>,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
    #[default(StateCell::new(true))]
    body_occupies_space: StateCell<bool>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: Widget + StyleExt + 'static> CommandItem<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Command Item")?);
        self.direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())
    }
    fn prepare(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        let direction = self.direction.as_ref().unwrap();
        direction.prepare(ctx)?;
        if (std::any::TypeId::of::<W>() == std::any::TypeId::of::<DynChildren>()
            || std::any::TypeId::of::<W>() == std::any::TypeId::of::<DynSlot>())
            && direction.source().get_val() == Some(LayoutDirection::Rtl)
        {
            // These hosts forward caller children. An empty host is native structure only;
            // a typed body is itself an authored box and keeps its place in the flex row.
            let occupied = ctx.tree.node(self.body.id())?.child_ids().any(|id| {
                ctx.tree.node(id).is_ok_and(|child| {
                    child.is_visible() && !child.style().position.is_out_of_flow()
                })
            });
            self.body_occupies_space.set_if_changed(occupied);
        }
        Ok(())
    }
    pub fn body_mut(&mut self) -> &mut W {
        &mut self.body
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        command: &CommandContext,
        props: CommandItemProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let m = command.model()?;
        m.validate(ctx)?;
        let id = self.id();
        ctx.remove_events(id)?;
        self.bindings.clear();
        let b = &self.bindings;
        let disabled = props.disabled.cloned().unwrap_or_default();
        let item = m.register(
            ctx,
            self.root.as_mut(),
            Kind::Item(Item {
                value: score::trim(props.value.unwrap_or(props.label)).to_owned(),
                keywords: props
                    .keywords
                    .iter()
                    .map(|kw| score::trim(kw).to_owned())
                    .collect(),
                disabled: disabled.clone(),
                force_mount: props.force_mount.cloned(),
                on_select: props.on_select,
            }),
            b,
        )?;
        let flow = self.direction.as_ref().unwrap().flow(b);
        self.root
            .layout_direction(&flow)
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.))
            .pad_left(px(8.))
            .pad_right(px(8.))
            .pad_top(px(6.))
            .pad_bottom(px(6.))
            .semantic_role(SemanticRole::ListBoxOption)
            .accessible_name(props.label.to_owned())
            .semantic_selected(&item.selected)
            .semantic_disabled(&disabled)
            .activation_keys(ActivationKeys::None);
        let interaction = self.root.interaction_handle();
        interaction.set_focus_target(false);
        interaction.set_tab_stop(false);
        let d = disabled.clone();
        self.root
            .opacity(&b.cell([d.dependency()], move || if d.get_val() { 0.5 } else { 1. }));
        b.watch(&disabled, move |disabled| {
            interaction.set_enabled(!disabled);
            interaction.set_pointer_events(if disabled {
                gfx_ui::interaction::PointerEvents::None
            } else {
                gfx_ui::interaction::PointerEvents::Auto
            });
        });
        display(b, self.root.as_mut(), &item);
        let tokens = theme.tokens.clone();
        let dialog = m.0.in_dialog.clone();
        self.root.border_radius(
            &b.cell([tokens.dependency(), dialog.dependency()], move || {
                BorderRadius::all(tokens.get_val().radius * if dialog.get_val() { 1. } else { 0.6 })
            }),
        );
        let tokens = theme.tokens.clone();
        let selected = item.selected.clone();
        self.root.color(
            b.value([tokens.dependency(), selected.dependency()], move || {
                Brush::Solid(if selected.get_val() {
                    tokens.get_val().muted
                } else {
                    Color::TRANSPARENT
                })
            }),
        );
        let tokens = theme.tokens.clone();
        let selected = item.selected.clone();
        let foreground = b.cell([tokens.dependency(), selected.dependency()], move || {
            if selected.get_val() {
                tokens.get_val().foreground
            } else {
                tokens.get_val().popover_foreground
            }
        });
        let color = foreground.clone();
        ctx.provide_default_text_style(
            id,
            b.value([color.dependency()], move || TextStyle {
                font_size: Some(14.),
                line_height: Some(20.0.into()),
                color: Some(Brush::Solid(color.get_val())),
                ..Default::default()
            }),
        )?;
        // The source uses physical margin-left:auto for the indicator and shortcut.
        // Growing our intermediary boxes on RTL would put that spare width between
        // the label and its decoration rather than to the left of the decoration.
        let inline = flow.clone();
        let grow = b.cell([inline.dependency()], move || match inline.get_val() {
            LayoutDirection::Ltr => 1.,
            LayoutDirection::Rtl => 0.,
        });
        let inline = flow.clone();
        let occupied = self.body_occupies_space.clone();
        self.content
            .layout_direction(&flow)
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(
                &b.cell([inline.dependency(), occupied.dependency()], move || {
                    // The native child host is always mounted. An empty host adds no
                    // separate gap between the text and trailing icon in the browser.
                    gfx_ui::lib::taffy::LengthPercentage::length(
                        if inline.get_val() == LayoutDirection::Rtl && !occupied.get_val() {
                            0.
                        } else {
                            8.
                        },
                    )
                }),
            )
            .flex_grow(&grow)
            .min_width(px(0.));
        self.body
            .layout_direction(&flow)
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.))
            .flex_grow(&grow)
            .min_width(px(0.));
        self.label
            .text(props.label.to_owned())
            .display(if props.label.is_empty() {
                Display::None
            } else {
                flex()
            });
        if let Some(icon) = props.icon {
            self.icon.data(icon)?;
        }
        self.icon
            .width(px(16.))
            .height(px(16.))
            .flex_shrink(0.)
            .current_color(&foreground)
            .display(if props.icon.is_some() {
                flex()
            } else {
                Display::None
            });
        self.icon.exclude_from_semantics();
        self.icon
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        self.check.data(CHECK)?;
        let shortcut = item.has_shortcut.clone();
        let checked = props.checked.cloned().unwrap_or_default();
        self.check
            .width(px(16.))
            .height(px(16.))
            .flex_shrink(0.)
            .current_color(&foreground)
            .visible(&checked)
            .display(&b.cell([shortcut.dependency()], move || {
                if shortcut.get_val() {
                    Display::None
                } else {
                    flex()
                }
            }));
        self.check.exclude_from_semantics();
        self.check
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        let c = command.clone();
        self.root.on_mouse_move(ctx, move |e| {
            if let Ok(m) = c.model() {
                let ctx = e.build_context()?;
                m.prepare(&ctx)?;
                m.pointer(id, false)?;
            }
            Ok(())
        });
        let c = command.clone();
        self.root.on_activated_preserving_focus(ctx, move |e| {
            let Ok(m) = c.model() else { return Ok(()) };
            let activated = {
                let ctx = e.build_context()?;
                m.prepare(&ctx)?;
                m.pointer(id, true)?
            };
            if activated
                && matches!(e.event.source, ActivationSource::Pointer { .. })
                && let Some(list) = m.0.list.get_val()
            {
                e.request_focus_with_visibility(list, false);
            }
            Ok(())
        });
        let c = command.clone();
        let target = SemanticTarget::computed(move || {
            let m = c.model().ok()?;
            m.0.input.get().or_else(|| m.0.list.get_val())
        });
        self.root
            .semantics_handle()
            .set_accessibility_activation_focus(target);
        Ok(())
    }
}

#[component(hierarchy:root {body},initialize:initialize)]
pub struct CommandEmpty<W: Widget + StyleExt + 'static = Text> {
    #[child]
    pub root: Rect,
    #[child]
    pub body: W,
    #[default(None)]
    owner: Option<Owner>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: Widget + StyleExt + 'static> CommandEmpty<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Command Empty")?);
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure_body(
        &mut self,
        ctx: &BuildContext,
        command: &CommandContext,
        label: &str,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let m = command.model()?;
        m.validate(ctx)?;
        self.bindings.clear();
        self.root
            .flex_direction(flex_column())
            .align_items(align_center())
            .pad_top(px(24.))
            .pad_bottom(px(24.))
            .semantic_role(SemanticRole::Label)
            .accessible_name(label.to_owned());
        let part = m.register(ctx, self.root.as_mut(), Kind::Empty, &self.bindings)?;
        display(&self.bindings, self.root.as_mut(), &part);
        Ok(())
    }
}

impl CommandEmpty<Text> {
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        command: &CommandContext,
        label: &str,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_body(ctx, command, label)?;
        self.body.text(label.to_owned());
        Ok(())
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct CommandSeparator {
    #[child]
    pub root: Rect,
    #[default(None)]
    owner: Option<Owner>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl CommandSeparator {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Command Separator")?);
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        command: &CommandContext,
        always_render: Option<&StateCell<bool>>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let m = command.model()?;
        m.validate(ctx)?;
        self.bindings.clear();
        let part = m.register(
            ctx,
            self.root.as_mut(),
            Kind::Separator(always_render.cloned().unwrap_or_default()),
            &self.bindings,
        )?;
        self.root
            .height(px(1.))
            .margin_left(px(-4.))
            .margin_right(px(-4.))
            .semantic_role(SemanticRole::Separator);
        let tokens = theme.tokens.clone();
        self.root
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().border)
            }));
        display(&self.bindings, self.root.as_mut(), &part);
        Ok(())
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct CommandShortcut {
    #[child]
    pub root: Text,
    #[default(None)]
    owner: Option<Owner>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl CommandShortcut {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Command Shortcut")?);
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        command: &CommandContext,
        text: &str,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let m = command.model()?;
        m.validate(ctx)?;
        self.bindings.clear();
        let part = m.register(ctx, self.root.as_mut(), Kind::Shortcut, &self.bindings)?;
        let tokens = theme.tokens.clone();
        let selected = part.selected.clone();
        self.root
            .text(text.to_owned())
            .family(FONT_FAMILY)
            .font_size(12.)
            .line_height(16.)
            .letter_spacing(0.1)
            .margin_left(auto())
            .color(
                self.bindings
                    .value([tokens.dependency(), selected.dependency()], move || {
                        Brush::Solid(if selected.get_val() {
                            tokens.get_val().foreground
                        } else {
                            tokens.get_val().muted_foreground
                        })
                    }),
            );
        Ok(())
    }
}
