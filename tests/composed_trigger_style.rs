//! Styles configure the actual render action, never a replacement popup input node.
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    button::{
        Button, ButtonContent, ButtonLayout, ButtonProps, ButtonRender, ButtonRenderProps,
        ButtonSize, ButtonStyle, ButtonStyleHandle, ButtonVariant, ButtonVisualState,
        ControlColors,
    },
    dialog::{
        Dialog, DialogAction, DialogActionEvents, DialogActionState, DialogClose, DialogEvents,
        DialogModal, DialogProps, DialogState, DialogTrigger,
    },
    gfx_ui::{
        Color,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        testing::with_build_context,
        var::{Dependency, StateCell},
    },
    popover::{
        Popover, PopoverEvents, PopoverProps, PopoverState, PopoverTrigger, PopoverTriggerProps,
    },
    theme::{FONT_INTER, Mode, Theme},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[component(hierarchy:root {dialog_trigger popover_trigger dialog popover})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    dialog_trigger: DialogTrigger<Button, u8>,
    #[child]
    popover_trigger: PopoverTrigger<Button, u8>,
    #[child]
    dialog: Dialog<u8>,
    #[child]
    popover: Popover<u8>,
}
impl Scene {
    fn setup(&mut self, ctx: &mut BuildContext, theme: &Theme) {
        self.root.width(px(640.)).height(px(480.));
        self.dialog_trigger
            .position(absolute())
            .inset_left(px(32.))
            .inset_top(px(32.));
        self.popover_trigger
            .position(absolute())
            .inset_left(px(240.))
            .inset_top(px(32.));
        let state = DialogState::new(false);
        state.modal.set(DialogModal::NonModal);
        self.dialog
            .configure::<Text, _>(
                ctx,
                theme,
                &state,
                DialogProps::default(),
                DialogEvents::default(),
                |body, _, _| {
                    body.text("Dialog body".to_owned());
                    Ok(())
                },
            )
            .unwrap();
        self.popover
            .configure::<Text, _>(
                ctx,
                theme,
                &PopoverState::new(false),
                PopoverProps::default(),
                PopoverEvents::default(),
                |content, _, _| {
                    content.inner.popup.automation_id("popover");
                    content.body_mut().text("Popover body".to_owned());
                    Ok(())
                },
            )
            .unwrap();
        self.dialog_trigger.automation_id("dialog-trigger");
        self.popover_trigger.automation_id("popover-trigger");
    }
}

#[derive(Clone)]
struct LiveStyle {
    shade: StateCell<Color>,
    height: StateCell<f32>,
    paints: Rc<RefCell<Vec<(ButtonVisualState, ControlColors)>>>,
    layouts: Rc<Cell<usize>>,
}
impl Default for LiveStyle {
    fn default() -> Self {
        Self {
            shade: StateCell::new(Color::BLACK),
            height: StateCell::new(40.),
            paints: Rc::default(),
            layouts: Rc::default(),
        }
    }
}
impl ButtonStyle for LiveStyle {
    fn color_dependencies(&self) -> Vec<Dependency> {
        vec![self.shade.dependency()]
    }
    fn metrics_dependencies(&self) -> Vec<Dependency> {
        vec![self.height.dependency()]
    }
    fn colors(&self, state: ButtonVisualState, mut base: ControlColors) -> ControlColors {
        self.paints.borrow_mut().push((state, base));
        base.background = self.shade.get_val();
        base
    }
    fn metrics(&self, _: ButtonSize, mut base: ButtonLayout) -> ButtonLayout {
        self.layouts.set(self.layouts.get() + 1);
        base.height = self.height.get_val();
        base
    }
}

#[test]
fn dialog_style_receives_managed_expanded_disabled_and_live_sources_on_the_same_button() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let mut scene = Scene::build(ctx).unwrap();
        scene.setup(ctx, &theme);
        let context = scene.dialog.context();
        let disabled = StateCell::new(false);
        let variant = StateCell::new(ButtonVariant::Ghost);
        let style = LiveStyle::default();
        scene
            .dialog_trigger
            .configure_with_style(
                ctx,
                &theme,
                &context,
                ButtonProps {
                    label: "Dialog",
                    disabled: Some(&disabled),
                    variant_source: Some(&variant),
                    ..Default::default()
                },
                Some(7),
                DialogActionEvents::default(),
                style.clone(),
            )
            .unwrap();
        let id = scene.dialog_trigger.id();
        let root = scene.dialog_trigger.root.id();
        let label = scene.dialog_trigger.root.label.id();
        let snapshot = frames::idle(scene.as_mut(), ctx, (640., 480.)).unwrap();
        assert_eq!(id, root);
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("dialog-trigger")
                .unwrap()
                .expanded,
            Some(false)
        );
        assert_eq!(
            style.paints.borrow().last().unwrap().1.background,
            Color::TRANSPARENT
        );
        context.open(Some(id)).unwrap();
        frames::idle(scene.as_mut(), ctx, (640., 480.)).unwrap();
        assert!(style.paints.borrow().last().unwrap().0.expanded);
        assert_eq!(
            style.paints.borrow().last().unwrap().1.background,
            theme.tokens.get_val().muted
        );
        assert_eq!(*context.state().unwrap().payload.get_ref(), Some(7));
        context.close().unwrap();
        frames::idle(scene.as_mut(), ctx, (640., 480.)).unwrap();
        assert!(!style.paints.borrow().last().unwrap().0.expanded);
        let layouts = style.layouts.get();
        style.shade.set(Color::WHITE);
        variant.set(ButtonVariant::Secondary);
        disabled.set(true);
        theme.set_mode(Mode::Dark);
        let snapshot = frames::idle(scene.as_mut(), ctx, (640., 480.)).unwrap();
        let state = style.paints.borrow().last().unwrap().0;
        assert!(state.disabled);
        assert_eq!(state.variant, ButtonVariant::Secondary);
        assert_eq!(state.mode, Mode::Dark);
        assert_eq!(
            style.layouts.get(),
            layouts + 1,
            "only the theme change resolves geometry"
        );
        let node = snapshot
            .unique_node_by_automation_id("dialog-trigger")
            .unwrap();
        assert!(node.disabled && !node.focusable);
        style.height.set(48.);
        frames::idle(scene.as_mut(), ctx, (640., 480.)).unwrap();
        assert_eq!(ctx.tree.size(id).unwrap().1, 48.);
        assert_eq!(scene.dialog_trigger.root.label.id(), label);
        assert_eq!(scene.dialog_trigger.id(), id);
        scene
            .dialog_trigger
            .configure(
                ctx,
                &theme,
                &context,
                ButtonProps {
                    label: "Default",
                    ..Default::default()
                },
                None,
                DialogActionEvents::default(),
            )
            .unwrap();
        frames::idle(scene.as_mut(), ctx, (640., 480.)).unwrap();
        let paints = style.paints.borrow().len();
        let layouts = style.layouts.get();
        style.shade.set(Color::BLACK);
        style.height.set(60.);
        frames::idle(scene.as_mut(), ctx, (640., 480.)).unwrap();
        assert_eq!(style.paints.borrow().len(), paints);
        assert_eq!(style.layouts.get(), layouts);
        assert_eq!(ctx.tree.size(id).unwrap().1, 32.);
    });
}

#[test]
fn popover_style_keeps_the_live_anchor_and_reconfiguration_retires_old_sources() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let mut scene = Scene::build(ctx).unwrap();
        scene.setup(ctx, &theme);
        let context = scene.popover.context();
        let style = LiveStyle::default();
        let props = ButtonProps {
            label: "Popover",
            variant: ButtonVariant::Outline,
            ..Default::default()
        };
        scene
            .popover_trigger
            .configure_with_style(
                ctx,
                &theme,
                &context,
                PopoverTriggerProps {
                    payload: Some(9),
                    ..PopoverTriggerProps::new(props)
                },
                DialogActionEvents::default(),
                style.clone(),
            )
            .unwrap();
        let id = scene.popover_trigger.id();
        assert_eq!(id, scene.popover_trigger.inner.root.id());
        frames::idle(scene.as_mut(), ctx, (640., 480.)).unwrap();
        context.open(Some(id)).unwrap();
        let before = frames::idle(scene.as_mut(), ctx, (640., 480.)).unwrap();
        let popup = before.unique_node_by_automation_id("popover").unwrap();
        assert!(style.paints.borrow().last().unwrap().0.expanded);
        assert_eq!(*context.state().unwrap().payload.get_ref(), Some(9));
        style.height.set(60.);
        let after = frames::idle(scene.as_mut(), ctx, (640., 480.)).unwrap();
        let moved = after.unique_node_by_automation_id("popover").unwrap();
        assert_eq!(popup.id, moved.id);
        assert!(
            (moved.bounds.y - popup.bounds.y - 20.).abs() < 0.01,
            "the anchor must observe the styled root's new height"
        );
        context.close().unwrap();
        frames::idle(scene.as_mut(), ctx, (640., 480.)).unwrap();
        assert!(!style.paints.borrow().last().unwrap().0.expanded);
        let replacement = LiveStyle::default();
        scene
            .popover_trigger
            .configure_with_style(
                ctx,
                &theme,
                &context,
                PopoverTriggerProps::new(props),
                DialogActionEvents::default(),
                replacement.clone(),
            )
            .unwrap();
        frames::idle(scene.as_mut(), ctx, (640., 480.)).unwrap();
        let paints = style.paints.borrow().len();
        let layouts = style.layouts.get();
        style.shade.set(Color::WHITE);
        style.height.set(80.);
        frames::idle(scene.as_mut(), ctx, (640., 480.)).unwrap();
        assert_eq!(
            (style.paints.borrow().len(), style.layouts.get()),
            (paints, layouts)
        );
        assert_eq!(scene.popover_trigger.id(), id);
        assert_eq!(ctx.tree.size(id).unwrap().1, 40.);
        ctx.remove(id).unwrap();
        let calls = replacement.paints.borrow().len();
        replacement.shade.set(Color::WHITE);
        assert_eq!(replacement.paints.borrow().len(), calls);
    });
}

#[test]
fn shared_style_follows_authored_actions_and_retires_independently() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let dialog = Dialog::<()>::build(ctx).unwrap();
        let context = dialog.context();
        let mut trigger = DialogTrigger::<ButtonContent<Rect>>::build(ctx).unwrap();
        let mut close = DialogClose::<ButtonRender<Rect>>::build(ctx).unwrap();
        let trigger_id = trigger.root.id();
        let close_id = close.root.root.id();
        let live = LiveStyle::default();
        let disabled = StateCell::new(false);
        let handle = ButtonStyleHandle::new(live.clone());
        let props = ButtonProps {
            style: Some(&handle),
            accessible_name: Some("Open details"),
            ..Default::default()
        };
        trigger
            .configure(
                ctx,
                &theme,
                &context,
                props,
                None,
                DialogActionEvents::default(),
            )
            .unwrap();
        close
            .configure(
                ctx,
                &theme,
                &context,
                ButtonRenderProps {
                    button: ButtonProps {
                        disabled: Some(&disabled),
                        accessible_name: Some("Close details"),
                        ..props
                    },
                    ..Default::default()
                },
                DialogActionEvents::default(),
            )
            .unwrap();
        drop(handle);

        let size = (640., 480.);
        live.height.set(46.);
        disabled.set(true);
        let open = frames::idle(trigger.as_mut(), ctx, size).unwrap();
        let dismiss = frames::idle(close.as_mut(), ctx, size).unwrap();
        let opener = open
            .nodes
            .iter()
            .find(|n| n.name.as_deref() == Some("Open details"))
            .unwrap();
        let closer = dismiss
            .nodes
            .iter()
            .find(|n| n.name.as_deref() == Some("Close details"))
            .unwrap();
        assert_eq!(opener.expanded, Some(false));
        assert_eq!(closer.expanded, None);
        assert!(!opener.disabled && closer.disabled);
        assert_eq!(ctx.tree.size(trigger_id).unwrap().1, 46.);
        assert_eq!(ctx.tree.size(close_id).unwrap().1, 46.);

        trigger
            .configure(
                ctx,
                &theme,
                &context,
                ButtonProps::default(),
                None,
                DialogActionEvents::default(),
            )
            .unwrap();
        live.height.set(51.);
        frames::idle(trigger.as_mut(), ctx, size).unwrap();
        frames::idle(close.as_mut(), ctx, size).unwrap();
        assert_eq!(trigger.id(), trigger_id);
        assert_eq!(close.id(), close_id);
        assert_ne!(ctx.tree.size(trigger_id).unwrap().1, 51.);
        assert_eq!(ctx.tree.size(close_id).unwrap().1, 51.);
    });
}

#[test]
fn explicit_style_replaces_the_shared_style_for_one_configuration() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let dialog = Dialog::<()>::build(ctx).unwrap();
        let mut trigger = DialogTrigger::<Button>::build(ctx).unwrap();
        let shared = LiveStyle::default();
        let handle = ButtonStyleHandle::new(shared.clone());
        let props = ButtonProps {
            label: "Shared",
            style: Some(&handle),
            ..Default::default()
        };
        let local = LiveStyle::default();
        local.height.set(49.);
        trigger
            .configure_with_style(
                ctx,
                &theme,
                &dialog.context(),
                props,
                None,
                DialogActionEvents::default(),
                local.clone(),
            )
            .unwrap();
        frames::idle(trigger.as_mut(), ctx, (640., 480.)).unwrap();
        assert_eq!(ctx.tree.size(trigger.id()).unwrap().1, 49.);
        assert_eq!(shared.layouts.get(), 0);
        assert!(shared.paints.borrow().is_empty());
        trigger
            .configure(
                ctx,
                &theme,
                &dialog.context(),
                props,
                None,
                DialogActionEvents::default(),
            )
            .unwrap();
        local.height.set(70.);
        frames::idle(trigger.as_mut(), ctx, (640., 480.)).unwrap();
        assert_eq!(ctx.tree.size(trigger.id()).unwrap().1, 40.);
    });
}

#[test]
fn rejected_style_configuration_preserves_the_previous_action_and_style() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let dialog = Dialog::<u8>::build(ctx).unwrap();
        let mut trigger = DialogTrigger::<Button, u8>::build(ctx).unwrap();
        let style = LiveStyle::default();
        trigger
            .configure_with_style(
                ctx,
                &theme,
                &dialog.context(),
                ButtonProps {
                    label: "Original",
                    ..Default::default()
                },
                None,
                DialogActionEvents::default(),
                style.clone(),
            )
            .unwrap();
        let invalid = LiveStyle::default();
        invalid.height.set(f32::NAN);
        assert!(
            trigger
                .configure_with_style(
                    ctx,
                    &theme,
                    &dialog.context(),
                    ButtonProps {
                        label: "Rejected",
                        ..Default::default()
                    },
                    None,
                    DialogActionEvents::default(),
                    invalid
                )
                .is_err()
        );
        style.height.set(52.);
        let snapshot = frames::idle(trigger.as_mut(), ctx, (640., 480.)).unwrap();
        assert!(
            snapshot
                .nodes
                .iter()
                .any(|node| node.name.as_deref() == Some("Original"))
        );
        assert_eq!(ctx.tree.size(trigger.id()).unwrap().1, 52.);
    });
}

#[component(hierarchy:root)]
struct ProbeAction {
    #[child]
    root: Rect,
}
impl DialogAction for ProbeAction {
    type Props<'a> = &'a Cell<usize>;
    fn disabled(props: &Self::Props<'_>) -> StateCell<bool> {
        props.set(props.get() + 1);
        StateCell::new(false)
    }
    fn configure_action(
        self: &mut Box<Self>,
        _: &mut BuildContext,
        _: &Theme,
        _: Self::Props<'_>,
        _: DialogActionState<'_>,
        _: gfx_ui_shadcn::button::ButtonEvents,
    ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        panic!("a foreign context must reject before configuring the render action")
    }
}

#[test]
fn a_foreign_context_is_rejected_before_evaluating_render_action_props() {
    with_build_context(|ctx| {
        let dialog = Dialog::<()>::build(ctx).unwrap();
        with_build_context(|foreign| {
            let mut trigger = DialogTrigger::<ProbeAction>::build(foreign).unwrap();
            let calls = Cell::new(0);
            assert!(
                trigger
                    .configure(
                        foreign,
                        &Theme::default(),
                        &dialog.context(),
                        &calls,
                        None,
                        DialogActionEvents::default()
                    )
                    .is_err()
            );
            assert_eq!(
                calls.get(),
                0,
                "window validation must precede all render-action work"
            );
        });
    });
}
