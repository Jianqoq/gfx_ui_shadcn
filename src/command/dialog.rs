//! CommandDialog changes the Base Dialog recipe and keeps its native focus scope and dismissal.
use super::{Command, model::CommandContext};
use crate::{
    bindings::Bindings,
    dialog::{
        Dialog, DialogContent, DialogContext, DialogDescription, DialogEvents, DialogFocus,
        DialogModal, DialogProps, DialogState, DialogTitle, PopupKind, Presentation,
        SurfaceConfiguration,
    },
    theme::Theme,
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynChildren, Rect, Text},
    ids::ElementId,
    interaction::component_event::FocusOrigin,
    layout::StyleExt,
    macros::component,
    prelude::*,
    scene::event_ctx::EventCtx,
    var::StateCell,
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone)]
pub struct CommandDialogProps<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub dialog: DialogProps,
}
impl Default for CommandDialogProps<'_> {
    fn default() -> Self {
        Self {
            title: "Command Palette",
            description: "Search for a command to run...",
            dialog: DialogProps {
                show_close_button: false,
                ..Default::default()
            },
        }
    }
}

#[component(hierarchy:root {title description palette},initialize:initialize)]
struct CommandDialogBody<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    root: Rect,
    #[child]
    title: DialogTitle,
    #[child]
    description: DialogDescription,
    #[child]
    palette: Command<W>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: Widget + StyleExt + 'static> CommandDialogBody<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
}

#[component(hierarchy:root)]
pub struct CommandDialog<P: Clone + 'static = ()> {
    #[child]
    pub root: Dialog<P>,
}
impl<P: Clone + 'static> CommandDialog<P> {
    pub fn context(&self) -> DialogContext<P> {
        self.root.context()
    }

    pub fn configure<W, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &DialogState<P>,
        props: CommandDialogProps<'_>,
        events: DialogEvents<P>,
        palette: F,
    ) -> gfx_ui::errors::Result<()>
    where
        W: Widget + WidgetTraceNode + StyleExt + 'static,
        F: for<'a> Fn(
                &mut Box<Command<W>>,
                &mut BuildContext<'a>,
                &DialogContext<P>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        let title = props.title.to_owned();
        let description = props.description.to_owned();
        let t = theme.clone();
        let auto_focus = matches!(props.dialog.initial_focus, DialogFocus::Auto);
        self.root
            .configure_surface::<DialogContent<CommandDialogBody<W>>, _>(
                ctx,
                theme,
                state,
                SurfaceConfiguration {
                    props: props.dialog,
                    presentation: Presentation::Command,
                    behavior: PopupKind::Dialog,
                    passive: None,
                    host: Default::default(),
                },
                events,
                move |content, ctx, dialog| {
                    let surface = &mut content.root.content;
                    let body = &mut surface.body;
                    body.title.configure_in(ctx, &t, &title, dialog)?;
                    body.description
                        .configure_in(ctx, &t, &description, dialog)?;
                    // Keep real label/description targets while removing their ink from the popup.
                    for hidden in [body.title.root.as_mut(), body.description.root.as_mut()] {
                        hide_ink(hidden);
                    }
                    let model = body.palette.model.as_ref().unwrap();
                    model.0.in_dialog.set(true);
                    let state = dialog.state()?;
                    let modal = surface.popup.semantics_handle();
                    body.bindings.watch(&state.modal, move |mode| {
                        modal.set_modal(mode != DialogModal::NonModal)
                    });
                    if auto_focus {
                        let focus = Rc::new(AutoFocus {
                            popup: surface.popup.id(),
                            open: state.open,
                            fallback: Cell::default(),
                        });
                        model.0.dialog_focus.replace(Some(focus.clone()));
                        focus.observe_entry(ctx, surface.popup.as_mut(), model.context());
                        focus.observe_entry(ctx, surface.close.as_mut(), model.context());
                    }
                    palette(&mut body.palette, ctx, dialog)
                },
            )
    }
}

fn hide_ink(text: &mut Text) {
    text.position(absolute())
        .width(px(1.))
        .height(px(1.))
        .color(Color::TRANSPARENT);
}

pub(super) struct AutoFocus {
    popup: ElementId,
    open: StateCell<bool>,
    fallback: Cell<Option<ElementId>>,
}
impl AutoFocus {
    fn observe_entry(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        widget: &mut impl Widget,
        command: CommandContext,
    ) {
        let focus = self.clone();
        let fallback = widget.id();
        widget.on_focused(ctx, move |e| {
            // Entry may precede the editor's queued factory. Preserve Base's fallback
            // when there is no editor, and transfer only while that same target owns focus.
            if e.event.id == fallback && e.event.origin == FocusOrigin::ScopeEntry {
                focus.fallback.set(Some(fallback));
                if let Ok(m) = command.model() {
                    let input = m.0.input.get().or_else(|| {
                        m.0.parts.borrow().values().find_map(|p| {
                            (matches!(p.kind, super::model::Kind::Input)
                                && e.is_layout_descendant(p.id, focus.popup))
                            .then_some(p.id)
                        })
                    });
                    if let Some(id) = input {
                        focus.transfer(e, id);
                    }
                }
            }
            Ok(())
        });
    }
    fn transfer<E>(&self, e: &mut EventCtx<E>, id: ElementId) {
        if self.open.get_val()
            && self
                .fallback
                .get()
                .is_some_and(|fallback| e.is_focused(fallback))
            && e.is_layout_descendant(id, self.popup)
            && e.request_focus(id)
        {
            self.fallback.set(None);
        }
    }
    pub(super) fn input_mounted<E>(command: &CommandContext, e: &mut EventCtx<E>, id: ElementId) {
        if let Ok(m) = command.model() {
            let focus = m.0.dialog_focus.borrow().clone();
            if let Some(focus) = focus {
                focus.transfer(e, id);
            }
        }
    }
}
