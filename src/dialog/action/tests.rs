use super::*;
use crate::{
    style::Interaction,
    theme::{Mode, Tokens},
};
use gfx_ui::{props::RectShadow, testing::with_build_context};

#[test]
fn authored_content_keeps_dialog_state_on_the_button_across_reconfiguration() {
    use crate::dialog::{Dialog, DialogTrigger};
    use gfx_ui::testing::settled_semantic_snapshot;

    with_build_context(|ctx| {
        let dialog = Dialog::<()>::build(ctx).unwrap();
        let theme = Theme::default();
        let mut trigger = DialogTrigger::<ButtonContent<Rect>>::build(ctx).unwrap();
        let id = trigger.root.id();
        let retired = StateCell::new(true);
        let active = StateCell::new(false);
        let external_expanded = StateCell::new(true);
        trigger.automation_id("trigger");
        for disabled in [&retired, &active] {
            trigger
                .configure(
                    ctx,
                    &theme,
                    &dialog.context(),
                    ButtonProps {
                        accessible_name: Some("Archive"),
                        disabled: Some(disabled),
                        expanded: Some(&external_expanded),
                        ..Default::default()
                    },
                    None,
                    DialogActionEvents::default(),
                )
                .unwrap();
        }
        assert_eq!(trigger.id(), id);
        for disabled in [false, true, false] {
            active.set(disabled);
            retired.set(!disabled);
            let tree = settled_semantic_snapshot(trigger.as_mut(), ctx, (240., 80.)).unwrap();
            let node = tree.unique_node_by_automation_id("trigger").unwrap();
            assert_eq!(node.name.as_deref(), Some("Archive"));
            assert_eq!(node.role, SemanticRole::Button);
            assert_eq!(node.disabled, disabled);
            assert_eq!(node.expanded, Some(false));
            assert!(external_expanded.get_val());
        }
    });
}

fn configure(
    button: &mut Box<DialogButton>,
    ctx: &mut BuildContext,
    theme: &Theme,
    disabled: &StateCell<bool>,
) {
    button
        .configure_action(
            ctx,
            theme,
            DialogButtonProps {
                label: "Action",
                ..Default::default()
            },
            DialogActionState {
                disabled,
                expanded: None,
                has_popup: false,
            },
            ButtonEvents::default(),
        )
        .unwrap();
}
fn focus(button: &DialogButton, focused: bool) {
    button.control.state.set(Interaction {
        focused,
        ..button.control.state.get_val()
    });
}
#[test]
fn default_native_button_focus_paints_independent_layers_and_tracks_live_theme() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut button = DialogButton::build(ctx).unwrap();
        configure(&mut button, ctx, &theme, &StateCell::new(false));
        button
            .root
            .shadow(RectShadow::new(0., 2., 4.).outer(), Color::BLACK);
        button.root.ring(3., Color::BLACK);
        assert!(button.root.get_outlines().is_empty());
        focus(&button, true);
        let layers = button.root.get_outlines();
        assert_eq!(
            layers.len(),
            2,
            "native button has no independent keyboard-focus outline"
        );
        assert_eq!(
            layers[0].color,
            gfx_ui::Brush::Solid(crate::theme::alpha(theme.tokens.get_val().ring, 0.5))
        );
        assert_eq!(layers[0].width, 2.);
        assert_eq!(layers[0].offset, 0.);
        assert_eq!(layers[1].color, gfx_ui::Brush::Solid(Color::WHITE));
        assert_eq!(layers[1].offset, 1.);
        assert!(button.root.get_shadow().is_some());
        assert_eq!(button.root.get_ring_width(), Some(3.));
        theme.tokens.set(Tokens::neutral(Mode::Dark));
        assert_ne!(button.root.get_outlines()[0].color, layers[0].color);
        assert!(
            button
                .root
                .get_outlines()
                .iter()
                .all(|l| l.minimum_radius == 3. && l.radius.is_none())
        );
        focus(&button, false);
        assert!(button.root.get_outlines().is_empty());
        assert!(button.root.get_shadow().is_some());
    });
}
#[test]
fn reconfiguration_retires_old_palette_and_disabled_focus_cues() {
    with_build_context(|ctx| {
        let old = Theme::default();
        let current = Theme::new(Mode::Dark, crate::style::Style::Vega);
        let disabled = StateCell::new(false);
        let mut button = DialogButton::build(ctx).unwrap();
        configure(&mut button, ctx, &old, &disabled);
        focus(&button, true);
        configure(&mut button, ctx, &current, &disabled);
        focus(&button, true);
        let expected = button.root.get_outlines();
        assert_eq!(expected.len(), 2);
        old.tokens.set(Tokens::neutral(Mode::Dark));
        assert_eq!(button.root.get_outlines(), expected);
        disabled.set(true);
        assert!(button.root.get_outlines().is_empty());
        assert!(button.root.get_shadow().is_none());
    });
}
